//! Every border settled at once (`border-optimiser`;
//! `dispatch.flow_signal = "joint"`).
//!
//! The older rules settle one border at a time ([`crate::flow`]) or share
//! surplus jointly and then fall back to one border at a time
//! ([`crate::joint`]). Either way a flow can depend on the order in which
//! zones are declared or on what they are called. This rule settles every
//! border of a half-hour as one problem, and nothing in it reads a name or
//! an order.
//!
//! # The rule
//!
//! Every zone has a **level**: one number that says how hard pressed it is.
//! Power flows from the lower level to the higher until the two levels are
//! equal or the wire between them is full. The levels, from least pressed
//! to most:
//!
//! | Level | The zone is | Position within the band |
//! |---|---|---|
//! | −3 to −2 | throwing surplus away | fraction of its weather-driven output thrown away |
//! | −2 to −1 | charging its stores from surplus | fraction of its charging room in use |
//! | 0 to 6 | running its stack | ladder index of the marginal rung + fraction of that rung in use ([`crate::flow::FLOW_MERIT_ORDER`]) |
//! | 6 to 7 | short | fraction of its demand unserved |
//!
//! The bands give the priorities: unserved energy outbids everything, a
//! zone running plant outbids one with surplus, and surplus goes to stores
//! with room before any is thrown away. Within a band the fraction shares a
//! tie in equal proportions: two zones with spare wind behind the same full
//! wire throw away the same fraction of it, two zones short at the same
//! time lose the same fraction of demand, and plant on the same rung runs
//! at the same fraction of what is available.
//!
//! A zone's level rises with its residual demand and never falls, so there
//! is exactly one set of zone positions at which every wire is either full
//! or has the same level at both ends. On a network without loops that
//! fixes every flow.
//!
//! # How it is solved
//!
//! The network is a tree (a network with a loop is refused). Seen from its
//! parent at level λ, a subtree offers an export that only rises with λ:
//! what its own zone gives up to sit at λ, plus what its children send,
//! each held to its wire's limits. The root's export must be zero, which
//! fixes the root's level by bisection. Each child then either sits at its
//! parent's level, or its wire is full and its own level follows from the
//! flow on that wire, again by bisection. Sixty-four halvings take a level
//! to the last bit of a double, so there is no tolerance to tune.
//!
//! Losses: a wire with loss delivers less than it is sent. The levels at
//! its two ends are still made equal; the loss is in the energy only, as in
//! the one-border rule.
//!
//! # What this is not
//!
//! Not a price model: the ladder ranks plant, it does not cost it. Stores
//! act for their own zone: a store never discharges to serve another zone
//! ahead of that zone's own plant. Not a model of the network inside a
//! zone.

use grid_core::GridError;

use crate::flow::LADDER_LEN;

/// The level at which a zone begins to throw surplus away.
const CURTAILING: f64 = -2.0;
/// The level at which a zone begins to charge its stores from surplus.
const CHARGING: f64 = -1.0;
/// The level at which a zone begins to leave demand unserved.
const SHORT: f64 = LADDER_LEN as f64;
/// Below the lowest and above the highest level any zone can reach.
const LEVELS: (f64, f64) = (CURTAILING - 1.5, SHORT + 1.5);
/// Halvings of the level bracket: enough to reach the last bit of a double.
const HALVINGS: usize = 64;

/// One zone's position in one period, before any flow.
#[derive(Debug, Clone, Default)]
pub(crate) struct Position {
    /// Demand less must-take supply, GW.
    pub(crate) residual: f64,
    /// Demand, GW: the base of the unserved fraction.
    pub(crate) demand: f64,
    /// Weather-driven output available, GW: the base of the curtailed
    /// fraction.
    pub(crate) weather_driven: f64,
    /// Power the zone's stores can still take this period, GW.
    pub(crate) store_room: f64,
    /// The stack: `(ladder index, ceiling GW)` in ascending ladder order,
    /// ceilings above zero.
    pub(crate) rungs: Vec<(usize, f64)>,
}

impl Position {
    /// Total stack ceiling, GW.
    fn stack(&self) -> f64 {
        self.rungs.iter().map(|&(_, ceiling)| ceiling).sum()
    }

    /// The most surplus the zone can throw away, GW. At least its own
    /// excess, so a zone whose surplus comes from plant that is not
    /// weather-driven still has somewhere to stand.
    fn curtailable(&self) -> f64 {
        self.weather_driven
            .max(-self.residual - self.store_room)
            .max(0.0)
    }

    /// The most demand the zone can leave unserved, GW.
    fn sheddable(&self) -> f64 {
        self.demand.max(self.residual - self.stack()).max(0.0)
    }

    /// The residual demand, GW, at which the zone sits at `level`. Rises
    /// with the level, without a break.
    fn residual_at(&self, level: f64) -> f64 {
        if level <= CURTAILING {
            let fraction = (CURTAILING - level).min(1.0);
            return -self.store_room.max(0.0) - fraction * self.curtailable();
        }
        if level <= CHARGING {
            return (level - CHARGING) * self.store_room.max(0.0);
        }
        let mut below = 0.0;
        for &(index, ceiling) in &self.rungs {
            let start = index as f64;
            if level <= start {
                return below;
            }
            if level < start + 1.0 {
                return below + (level - start) * ceiling;
            }
            below += ceiling;
        }
        if level <= SHORT {
            return below;
        }
        below + (level - SHORT).min(1.0) * self.sheddable()
    }
}

/// One border: every link between one pair of zones, taken together.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Border {
    pub(crate) a: usize,
    pub(crate) b: usize,
    /// The most `a` can send to `b`, at the sending end, GW.
    pub(crate) a_to_b: f64,
    /// The most `b` can send to `a`, at the sending end, GW.
    pub(crate) b_to_a: f64,
    /// Fraction of the power sent that does not arrive.
    pub(crate) loss: f64,
}

/// Whether the borders of a scenario's links form a loop: two zones joined by
/// more than one route. It uses the same test as the joint rule
/// ([`Network::new`]), so the two cannot disagree. Links between the same two
/// zones are one border, not a loop.
///
/// A link whose end is not a declared zone is left out; the scenario's own
/// checks refuse it.
#[must_use]
pub fn links_form_a_loop(scenario: &grid_core::scenario::Scenario) -> bool {
    let index = |id: &grid_core::scenario::ZoneId| scenario.zones.iter().position(|z| &z.id == id);
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for link in &scenario.links {
        if let (Some(a), Some(b)) = (index(&link.from), index(&link.to)) {
            let pair = (a.min(b), a.max(b));
            if !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
    }
    Network::new(scenario.zones.len(), &pairs).is_err()
}

/// A child's wire to its parent.
#[derive(Debug, Clone, Copy)]
struct Up {
    child: usize,
    border: usize,
    /// Whether the child is the border's `a` end.
    child_is_a: bool,
}

/// The borders of a run as a tree (or several), fixed for the run.
#[derive(Debug, Clone)]
pub(crate) struct Network {
    roots: Vec<usize>,
    children: Vec<Vec<Up>>,
}

impl Network {
    /// Build the tree from the zone pairs of the borders. A loop is
    /// refused: on a loop the levels do not fix the flows.
    pub(crate) fn new(zones: usize, pairs: &[(usize, usize)]) -> Result<Self, GridError> {
        let mut children: Vec<Vec<Up>> = vec![Vec::new(); zones];
        let mut reached = vec![false; zones];
        let mut used = vec![false; pairs.len()];
        let mut roots = Vec::new();
        for start in 0..zones {
            if reached[start] {
                continue;
            }
            roots.push(start);
            reached[start] = true;
            let mut frontier = vec![start];
            while let Some(parent) = frontier.pop() {
                for (border, &(a, b)) in pairs.iter().enumerate() {
                    if used[border] || (a != parent && b != parent) {
                        continue;
                    }
                    used[border] = true;
                    let child = if a == parent { b } else { a };
                    if reached[child] {
                        return Err(GridError::UnsupportedFeature {
                            feature: "flow_signal = \"joint\" on a network with a loop of \
                                      links: the rule fixes every flow only where there is \
                                      one route between any two zones"
                                .to_owned(),
                        });
                    }
                    reached[child] = true;
                    children[parent].push(Up {
                        child,
                        border,
                        child_is_a: child == a,
                    });
                    frontier.push(child);
                }
            }
        }
        Ok(Self { roots, children })
    }

    /// Settle every border. `sent[i]` is the power on border `i` at its
    /// sending end, GW: positive from `a` to `b`.
    pub(crate) fn settle(&self, positions: &[Position], borders: &[Border], sent: &mut [f64]) {
        let problem = Problem {
            network: self,
            positions,
            borders,
        };
        for &root in &self.roots {
            let level = problem.level_for(root, 0.0);
            problem.descend(root, level, sent);
        }
    }
}

/// One period's problem.
struct Problem<'a> {
    network: &'a Network,
    positions: &'a [Position],
    borders: &'a [Border],
}

impl Problem<'_> {
    /// The limits on the power leaving `up.child` for its parent, measured
    /// at the child's end, GW: `(most it can receive, as a negative
    /// number; most it can send)`.
    fn limits(&self, up: Up) -> (f64, f64) {
        let border = &self.borders[up.border];
        let (child_sends, parent_sends) = if up.child_is_a {
            (border.a_to_b, border.b_to_a)
        } else {
            (border.b_to_a, border.a_to_b)
        };
        (
            -parent_sends.max(0.0) * (1.0 - border.loss),
            child_sends.max(0.0),
        )
    }

    /// What the parent sees of power `leaving` its child (measured at the
    /// child's end), GW: less than was sent, by the loss.
    fn at_parent(&self, up: Up, leaving: f64) -> f64 {
        let kept = 1.0 - self.borders[up.border].loss;
        if leaving >= 0.0 {
            leaving * kept
        } else {
            leaving / kept
        }
    }

    /// The power the subtree under `zone` offers its parent when `zone`
    /// sits at `level`, GW. Rises with the level, without a break.
    fn export(&self, zone: usize, level: f64) -> f64 {
        let position = &self.positions[zone];
        let mut offered = position.residual_at(level) - position.residual;
        for &up in &self.network.children[zone] {
            let (low, high) = self.limits(up);
            offered += self.at_parent(up, self.export(up.child, level).clamp(low, high));
        }
        offered
    }

    /// The level at which the subtree under `zone` exports `target` GW.
    fn level_for(&self, zone: usize, target: f64) -> f64 {
        let (mut low, mut high) = LEVELS;
        for _ in 0..HALVINGS {
            let middle = 0.5 * (low + high);
            if self.export(zone, middle) < target {
                low = middle;
            } else {
                high = middle;
            }
        }
        0.5 * (low + high)
    }

    /// With `zone` at `level`, fix the flow on each of its children's
    /// wires and then each child's own level.
    fn descend(&self, zone: usize, level: f64, sent: &mut [f64]) {
        for &up in &self.network.children[zone] {
            let (low, high) = self.limits(up);
            let offered = self.export(up.child, level);
            let leaving = offered.clamp(low, high);
            let kept = 1.0 - self.borders[up.border].loss;
            // At the sending end: the child's when it exports, the
            // parent's when it imports.
            let toward_parent = if leaving >= 0.0 {
                leaving
            } else {
                leaving / kept
            };
            sent[up.border] = if up.child_is_a {
                toward_parent
            } else {
                -toward_parent
            };
            // A wire with room leaves the child at its parent's level. A
            // full wire leaves it at the level that exports what the wire
            // carries.
            let child_level = if offered < low || offered > high {
                self.level_for(up.child, leaving)
            } else {
                level
            };
            self.descend(up.child, child_level, sent);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn wire(a: usize, b: usize, cap: f64) -> Border {
        Border {
            a,
            b,
            a_to_b: cap,
            b_to_a: cap,
            loss: 0.0,
        }
    }

    fn settle(positions: &[Position], borders: &[Border]) -> Vec<f64> {
        let pairs: Vec<_> = borders.iter().map(|b| (b.a, b.b)).collect();
        let network = Network::new(positions.len(), &pairs).unwrap();
        let mut sent = vec![0.0; borders.len()];
        network.settle(positions, borders, &mut sent);
        sent
    }

    fn windy(surplus: f64, wind: f64) -> Position {
        Position {
            residual: -surplus,
            demand: 1.0,
            weather_driven: wind,
            ..Position::default()
        }
    }

    fn gas(deficit: f64, ccgt: f64) -> Position {
        Position {
            residual: deficit,
            demand: deficit,
            rungs: vec![(4, ccgt)],
            ..Position::default()
        }
    }

    /// Two zones with spare wind behind one full wire to a third: each
    /// throws away the same fraction of its wind.
    #[test]
    fn surplus_behind_a_full_wire_is_curtailed_in_equal_fractions() {
        // 0 (4 GW spare of 10) -- 1 (2 GW spare of 10) -- 2 (short, 3 GW wire)
        let positions = [windy(4.0, 10.0), windy(2.0, 10.0), gas(20.0, 30.0)];
        let sent = settle(&positions, &[wire(0, 1, 100.0), wire(1, 2, 3.0)]);
        assert!((sent[1] - 3.0).abs() < 1e-12, "{sent:?}");
        // 3 GW of spare is left between them: 1.5 GW each, 15% of each.
        assert!((sent[0] - 2.5).abs() < 1e-12, "{sent:?}");
    }

    /// The answer is the same whichever way the zones and borders are
    /// numbered.
    #[test]
    fn numbering_does_not_matter() {
        let positions = [windy(4.0, 10.0), windy(2.0, 7.0), gas(20.0, 30.0)];
        let first = settle(&positions, &[wire(0, 1, 1.0), wire(1, 2, 3.0)]);
        // Zones 2, 1, 0 and the borders the other way round.
        let turned = [
            positions[2].clone(),
            positions[1].clone(),
            positions[0].clone(),
        ];
        let second = settle(&turned, &[wire(0, 1, 3.0), wire(2, 1, 1.0)]);
        assert!((first[0] - second[1]).abs() < 1e-12, "{first:?} {second:?}");
        assert!((first[1] + second[0]).abs() < 1e-12, "{first:?} {second:?}");
    }

    /// A zone that is short is served across two wires by plant two zones
    /// away, through a zone with no plant of its own to spare.
    #[test]
    fn spare_plant_reaches_a_shortage_two_zones_away() {
        let positions = [gas(5.0, 30.0), gas(1.0, 1.0), gas(10.0, 4.0)];
        let sent = settle(&positions, &[wire(0, 1, 100.0), wire(1, 2, 100.0)]);
        // All three end at the same fraction of their gas: 16 of 35.
        let level = 16.0 / 35.0;
        assert!((sent[0] - (30.0 * level - 5.0)).abs() < 1e-9, "{sent:?}");
        assert!((sent[1] - (10.0 - 4.0 * level)).abs() < 1e-9, "{sent:?}");
    }

    /// Surplus fills a neighbour's stores before any is thrown away.
    #[test]
    fn surplus_reaches_a_neighbours_stores() {
        let mut neighbour = windy(0.0, 0.0);
        neighbour.store_room = 3.0;
        let sent = settle(&[windy(2.0, 10.0), neighbour], &[wire(0, 1, 100.0)]);
        assert!((sent[0] - 2.0).abs() < 1e-12, "{sent:?}");
    }

    /// With loss, more is sent than arrives, and the cap is on what is
    /// sent.
    #[test]
    fn a_lossy_wire_is_capped_at_its_sending_end() {
        let mut lossy = wire(0, 1, 2.0);
        lossy.loss = 0.1;
        let sent = settle(&[windy(5.0, 10.0), gas(20.0, 30.0)], &[lossy]);
        assert!((sent[0] - 2.0).abs() < 1e-12, "{sent:?}");
        let mut back = wire(1, 0, 2.0);
        back.loss = 0.1;
        let sent = settle(&[windy(5.0, 10.0), gas(20.0, 30.0)], &[back]);
        assert!((sent[0] + 2.0).abs() < 1e-12, "{sent:?}");
    }

    #[test]
    fn a_loop_is_refused() {
        let error = Network::new(3, &[(0, 1), (1, 2), (2, 0)]).unwrap_err();
        assert!(error.to_string().contains("loop"), "{error}");
    }
}
