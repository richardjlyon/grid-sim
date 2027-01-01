//! Joint clearing of surplus across every border at once
//! (`joint-flow-clearing`; `dispatch.flow_signal = "joint_surplus"`).
//!
//! The scarcity rule ([`crate::flow`]) clears one border at a time and lets
//! two zones in surplus trade until their surpluses are equally deep. That
//! fills a wire without reaching anyone who needs the energy, so curtailment
//! behind a reinforced boundary was overstated. This rule asks instead how
//! much surplus the wires can carry, taken together.
//!
//! Each half-hour, in order:
//!
//! 1. **Surplus to demand.** Move as much surplus as the wires allow to
//!    zones that are short: a maximum-flow problem, solved exactly by
//!    shortest augmenting paths.
//! 2. **Surplus to storage.** Move what is left towards zones whose stores
//!    can still charge, after each zone's stores have had its own surplus.
//!    This can re-route step 1 but never undoes it.
//! 3. **Thermal plant.** The scarcity rule trades between zones that are
//!    still short, on whatever each wire has left, border after border and
//!    round again until nothing moves more than a kilowatt. Two zones in
//!    surplus do not trade.
//!
//! The order in which links and zones are declared has no effect on the
//! surplus shared here: ties go by zone name. The names themselves still
//! matter to the FLOWS of the run, though not to its curtailment: the
//! shortage step that follows this one (`multizone.rs`) settles the wires
//! one at a time in zone-name order, so renaming zones moves energy
//! between borders (`tests/joint_clearing.rs`,
//! `renaming_zones_does_not_move_a_flow`, a labelled miss). What this
//! module does not do: stores never discharge across a
//! border, and links must be lossless (a lossy network is a different
//! problem, for the full border optimiser).

/// One border's remaining room, GW. `flow` is positive from `a` to `b`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Wire {
    pub(crate) a: usize,
    pub(crate) b: usize,
    pub(crate) forward: f64,
    pub(crate) reverse: f64,
    pub(crate) flow: f64,
}

impl Wire {
    /// Room left for more flow out of `zone` over this wire, GW.
    pub(crate) fn room_from(&self, zone: usize) -> f64 {
        if zone == self.a {
            self.forward - self.flow
        } else {
            self.reverse + self.flow
        }
    }

    pub(crate) fn add_from(&mut self, zone: usize, amount: f64) {
        self.flow += if zone == self.a { amount } else { -amount };
    }
}

/// Step 3 stops when a whole round moves less than this, GW.
pub(crate) const SETTLED_GW: f64 = 1e-6;

/// The most rounds of step 3 in one half-hour.
pub(crate) const SWEEPS: usize = 500;

/// Below this, GW, a quantity is rounding.
const DUST: f64 = 1e-12;

/// Steps 1 and 2. `residuals` (demand less must-take, GW) and the wires'
/// flows are updated in place. Zones and wires must already be in name
/// order.
pub(crate) fn clear_surplus(residuals: &mut [f64], store_room: &[f64], wires: &mut [Wire]) {
    let mut supply: Vec<f64> = residuals.iter().map(|r| (-r).max(0.0)).collect();
    let mut need: Vec<f64> = residuals.iter().map(|r| r.max(0.0)).collect();
    push(&mut supply, &mut need, residuals, wires);

    // Each zone's own stores take its own surplus first.
    let mut spare: Vec<f64> = supply
        .iter()
        .zip(store_room)
        .map(|(s, room)| (s - room).max(0.0))
        .collect();
    let mut room: Vec<f64> = supply
        .iter()
        .zip(store_room)
        .map(|(s, room)| (room - s).max(0.0))
        .collect();
    push(&mut spare, &mut room, residuals, wires);
}

/// Send as much as possible from `supply` to `need`, shortest routes first.
fn push(supply: &mut [f64], need: &mut [f64], residuals: &mut [f64], wires: &mut [Wire]) {
    while let Some((route, amount)) = shortest_route(supply, need, wires) {
        let (Some(&(source, _)), Some(&(_, sink))) = (route.first(), route.last()) else {
            return;
        };
        for &(from, to) in &route {
            if let Some(wire) = wires.iter_mut().find(|w| joins(w, from, to)) {
                wire.add_from(from, amount);
            }
        }
        supply[source] -= amount;
        need[sink] -= amount;
        residuals[source] += amount;
        residuals[sink] -= amount;
    }
}

fn joins(wire: &Wire, from: usize, to: usize) -> bool {
    (wire.a, wire.b) == (from, to) || (wire.b, wire.a) == (from, to)
}

/// The shortest open route from any zone with supply to any zone in need,
/// as `(from, to)` steps, and how much it can carry.
fn shortest_route(
    supply: &[f64],
    need: &[f64],
    wires: &[Wire],
) -> Option<(Vec<(usize, usize)>, f64)> {
    let mut reached_from: Vec<Option<usize>> = vec![None; supply.len()];
    let mut queue: Vec<usize> = (0..supply.len()).filter(|&z| supply[z] > DUST).collect();
    let sources = queue.clone();
    let mut next = 0;
    while let Some(&zone) = queue.get(next) {
        next += 1;
        for wire in wires {
            let to = if wire.a == zone {
                wire.b
            } else if wire.b == zone {
                wire.a
            } else {
                continue;
            };
            if reached_from[to].is_some() || sources.contains(&to) || wire.room_from(zone) <= DUST {
                continue;
            }
            reached_from[to] = Some(zone);
            if need[to] > DUST {
                let mut route = Vec::new();
                let mut amount = need[to];
                let mut at = to;
                while let Some(from) = reached_from[at] {
                    let room = wires
                        .iter()
                        .find(|w| joins(w, from, at))
                        .map_or(0.0, |w| w.room_from(from));
                    amount = amount.min(room);
                    route.push((from, at));
                    at = from;
                }
                route.reverse();
                return Some((route, amount.min(supply[at])));
            }
            queue.push(to);
        }
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn wire(a: usize, b: usize, room: f64) -> Wire {
        Wire {
            a,
            b,
            forward: room,
            reverse: room,
            flow: 0.0,
        }
    }

    /// Two zones in surplus behind each other: the far one's surplus passes
    /// through the near one to reach demand.
    #[test]
    fn surplus_passes_through_a_zone_that_has_its_own() {
        let mut residuals = [-5.0, -2.0, 10.0];
        let mut wires = [wire(0, 1, 3.0), wire(1, 2, 9.0)];
        clear_surplus(&mut residuals, &[0.0; 3], &mut wires);
        assert_eq!(residuals, [-2.0, 0.0, 5.0]);
        assert_eq!((wires[0].flow, wires[1].flow), (3.0, 5.0));
    }

    #[test]
    fn two_surplus_zones_with_nobody_short_do_not_trade() {
        let mut residuals = [-5.0, -1.0];
        let mut wires = [wire(0, 1, 3.0)];
        clear_surplus(&mut residuals, &[0.0; 2], &mut wires);
        assert_eq!((residuals, wires[0].flow), ([-5.0, -1.0], 0.0));
    }

    #[test]
    fn what_demand_does_not_take_goes_to_stores_elsewhere() {
        let mut residuals = [-5.0, 1.0];
        let mut wires = [wire(0, 1, 4.0)];
        clear_surplus(&mut residuals, &[0.5, 2.0], &mut wires);
        assert_eq!((residuals, wires[0].flow), ([-2.0, -2.0], 3.0));
    }
}
