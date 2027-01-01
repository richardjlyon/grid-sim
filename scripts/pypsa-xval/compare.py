"""Tier 1 PyPSA leg of the cross-validation harness.

openspec `pypsa-benchmark` group 3 (design D1, D2): builds a PyPSA
network EXCLUSIVELY from a `grid-cli export pypsa` directory, solves it
with HiGHS under fixed options, and dumps the compared quantities to
CSV. Refuses to read any input outside the export directory — the
"reads the export and nothing else" requirement is enforced, not
promised.

Harness conventions (recorded in every report header):

- One load-shedding generator is ADDED per load-carrying bus
  (marginal cost 10,000 GBP/MWh, capacity 2x peak load). PyPSA has no
  native unserved-energy variable; without a shedder an inadequate
  period is an infeasibility, not a measurement. This is a harness
  addition, not export data.
- Units are the export's engine-native GW / GWh / GBP-per-MWh
  (export-meta.toml `units`): PyPSA's LP is unit-agnostic under a
  consistent scaling, so `p_nom` etc. are fed in GW unchanged.
- Generators with no exported marginal-cost series cost zero, exactly
  as the export declares them.

Usage:
    uv run compare.py --export export/gb-2024-reference --out output/pypsa-2024
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

import pandas as pd


def parse_snapshots(values: pd.Series) -> pd.DatetimeIndex:
    """Export timestamps are ISO-8601 UTC (`Z`); PyPSA snapshots are
    naive, so parse as UTC and drop the marker — no instant changes."""
    return pd.DatetimeIndex(pd.to_datetime(values, utc=True).dt.tz_localize(None))


SHED_COST = 10_000.0  # GBP/MWh, above every exported SRMC
SOLVER = "highs"
SOLVER_OPTIONS = {"threads": 1}


class ExportDir:
    """The only place input files may come from (design D1)."""

    def __init__(self, root: Path) -> None:
        self.root = root.resolve()
        if not self.root.is_dir():
            sys.exit(f"export directory {self.root} does not exist")

    def path(self, name: str) -> Path:
        p = (self.root / name).resolve()
        if not p.is_relative_to(self.root):
            sys.exit(f"refusing input outside the export directory: {name}")
        return p

    def csv(self, name: str) -> pd.DataFrame:
        # round_trip: the export's floats are shortest-round-trip; keep
        # every bit.
        return pd.read_csv(self.path(name), float_precision="round_trip")

    def series_csv(self, name: str) -> pd.DataFrame | None:
        p = self.path(name)
        if not p.exists():
            return None
        df = pd.read_csv(p, float_precision="round_trip")
        df["snapshot"] = parse_snapshots(df["snapshot"])
        return df.set_index("snapshot")

    def meta(self) -> dict[str, str]:
        """The identity lines of export-meta.toml (flat keys only)."""
        out: dict[str, str] = {}
        for line in self.path("export-meta.toml").read_text().splitlines():
            if line.startswith("["):
                break
            if "=" in line and not line.lstrip().startswith("#"):
                key, _, value = line.partition("=")
                out[key.strip()] = value.strip().strip('"')
        return out


def build_network(exp: ExportDir):
    import pypsa

    n = pypsa.Network()

    snapshots = exp.csv("snapshots.csv")
    n.set_snapshots(parse_snapshots(snapshots["snapshot"]))
    for col in ("objective", "generators", "stores"):
        n.snapshot_weightings[col] = snapshots[col].to_numpy()

    for name in exp.csv("carriers.csv")["name"]:
        n.add("Carrier", name)
    for name in exp.csv("buses.csv")["name"]:
        n.add("Bus", name)

    loads = exp.csv("loads.csv")
    p_set = exp.series_csv("loads-p_set.csv")
    for _, row in loads.iterrows():
        n.add("Load", row["name"], bus=row["bus"], p_set=p_set[row["name"]])

    p_max_pu = exp.series_csv("generators-p_max_pu.csv")
    p_min_pu = exp.series_csv("generators-p_min_pu.csv")
    marginal = exp.series_csv("generators-marginal_cost.csv")
    for _, row in exp.csv("generators.csv").iterrows():
        name = row["name"]
        kwargs = {}
        if p_max_pu is not None and name in p_max_pu.columns:
            kwargs["p_max_pu"] = p_max_pu[name]
        if p_min_pu is not None and name in p_min_pu.columns:
            kwargs["p_min_pu"] = p_min_pu[name]
        if marginal is not None and name in marginal.columns:
            kwargs["marginal_cost"] = marginal[name]
        n.add(
            "Generator",
            name,
            bus=row["bus"],
            carrier=row["carrier"],
            p_nom=row["p_nom"],
            **kwargs,
        )

    for _, row in exp.csv("storage_units.csv").iterrows():
        n.add(
            "StorageUnit",
            row["name"],
            bus=row["bus"],
            carrier=row["carrier"],
            p_nom=row["p_nom"],
            max_hours=row["max_hours"],
            efficiency_store=row["efficiency_store"],
            efficiency_dispatch=row["efficiency_dispatch"],
            state_of_charge_initial=row["state_of_charge_initial"],
            cyclic_state_of_charge=bool(row["cyclic_state_of_charge"]),
        )

    for _, row in exp.csv("links.csv").iterrows():
        n.add(
            "Link",
            row["name"],
            bus0=row["bus0"],
            bus1=row["bus1"],
            p_nom=row["p_nom"],
            p_max_pu=row["p_max_pu"],
            p_min_pu=row["p_min_pu"],
            efficiency=row["efficiency"],
        )

    # Harness addition (module docs): the load-shedding generator.
    n.add("Carrier", "unserved")
    for _, row in loads.iterrows():
        n.add(
            "Generator",
            f"{row['bus']}-unserved",
            bus=row["bus"],
            carrier="unserved",
            p_nom=2.0 * float(p_set[row["name"]].max()),
            marginal_cost=SHED_COST,
        )

    return n


def dump(n, exp: ExportDir, out: Path) -> None:
    from importlib.metadata import version as pkg_version

    import pypsa

    out.mkdir(parents=True, exist_ok=True)
    w = n.snapshot_weightings["generators"]  # 0.5 h per snapshot

    gen = n.generators_t.p  # GW
    carriers = n.generators.carrier
    energy = gen.mul(w, axis=0)  # GWh per snapshot
    by_carrier = energy.T.groupby(carriers).sum().T  # snapshots x carrier

    # Available energy under the exported ceiling (static p_max_pu = 1
    # for generators with no series), for the spill/curtailment read.
    ceiling = pd.DataFrame(1.0, index=gen.index, columns=gen.columns)
    for name in gen.columns:
        if name in n.generators_t.p_max_pu.columns:
            ceiling[name] = n.generators_t.p_max_pu[name]
    available = ceiling.mul(n.generators.p_nom, axis=1).mul(w, axis=0)
    avail_by_carrier = available.T.groupby(carriers).sum().T

    annual = pd.DataFrame(
        {
            "generated_gwh": by_carrier.sum(),
            "available_gwh": avail_by_carrier.sum(),
        }
    )
    annual["headroom_gwh"] = annual["available_gwh"] - annual["generated_gwh"]
    annual.rename_axis("carrier").to_csv(out / "annual_generation_by_carrier.csv")

    monthly = by_carrier.groupby(by_carrier.index.month).sum()
    monthly.rename_axis("month").to_csv(out / "monthly_generation_by_carrier.csv")

    st = pd.DataFrame(
        {
            "charge_gwh": (-n.storage_units_t.p.clip(upper=0)).mul(w, axis=0).sum(),
            "discharge_gwh": n.storage_units_t.p.clip(lower=0).mul(w, axis=0).sum(),
            "soc_min_gwh": n.storage_units_t.state_of_charge.min(),
            "soc_max_gwh": n.storage_units_t.state_of_charge.max(),
        }
    )
    st["energy_capacity_gwh"] = n.storage_units.p_nom * n.storage_units.max_hours
    st["cycles"] = st["discharge_gwh"] / st["energy_capacity_gwh"]
    st.rename_axis("storage_unit").to_csv(out / "storage.csv")

    load_buses = n.loads.bus.unique()
    dispatch = pd.concat(
        {
            "gen": gen,
            "storage_p": n.storage_units_t.p,
            "soc": n.storage_units_t.state_of_charge,
            "link_p0": n.links_t.p0,
            "load": n.loads_t.p_set,
            "price": n.buses_t.marginal_price[load_buses],
        },
        axis=1,
    )
    dispatch.columns = ["-".join(c) for c in dispatch.columns]
    dispatch.rename_axis("snapshot").to_csv(out / "dispatch.csv")

    meta = exp.meta()
    shed = [c for c in gen.columns if n.generators.carrier[c] == "unserved"]
    unserved_gwh = energy[shed].sum().sum()
    header = "\n".join(
        [
            "# PyPSA Tier 1 leg — run report",
            "",
            f"- pypsa release: {pypsa.__version__}",
            f"- highspy release: {pkg_version('highspy')}",
            f"- solver: {SOLVER}, options {SOLVER_OPTIONS}",
            f"- export digest: {meta.get('export_digest_sha256', 'MISSING')}",
            f"- export scenario: {meta.get('scenario_name')} "
            f"(sha256 {meta.get('scenario_sha256')})",
            f"- export engine git hash: {meta.get('engine_git_hash')}",
            f"- objective value: {n.objective}",
            f"- unserved energy (shedder output): {unserved_gwh} GWh",
            "- harness additions: per-load-bus shedding generator "
            f"(marginal cost {SHED_COST} GBP/MWh, p_nom 2x peak load); "
            "everything else is the export verbatim, engine-native units",
            "",
        ]
    )
    (out / "report-header.md").write_text(header)
    print(header)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--export", required=True, type=Path)
    ap.add_argument("--out", required=True, type=Path)
    args = ap.parse_args()

    exp = ExportDir(args.export)
    n = build_network(exp)
    status, condition = n.optimize(solver_name=SOLVER, solver_options=SOLVER_OPTIONS)
    if condition != "optimal":
        sys.exit(f"solve did not reach optimality: {status}, {condition}")
    dump(n, exp, args.out)


if __name__ == "__main__":
    main()
