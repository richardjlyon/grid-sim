"""Tier 3 driver (openspec `pypsa-audit-programme` 4.6): the same
exported year run in PyPSA with unit commitment OFF and ON; the delta
in unserved energy, curtailment and storage duty is the measured
per-year bound on what the engine's no-UC boundary is worth.

Parameters are the PROVISIONAL set of
`docs/notes/pypsa-xval-uc-params.md` — explicit constants below so a
revision is a one-line change. Both runs use identical horizon
treatment (weekly rolling windows, storage carried, non-cyclic,
initial store full — audit design D4 year-run convention), so the
delta isolates UC from foresight.

Usage:
    uv run uc_runs.py --export export/xval-ccc-2050-2010 \
        --out output/uc-2010 [--uc on|off|both]
"""

from __future__ import annotations

import argparse
import time
from pathlib import Path

import pandas as pd

from compare import SOLVER, ExportDir, build_network

# Provisional UC parameter set (docs/notes/pypsa-xval-uc-params.md).
# {tech: (units, min stable per-unit, min up h, min down h)}
UC_PARAMS = {
    "low_carbon_dispatchable": (20, 0.20, 1.0, 1.0),
    "nuclear": (7, 0.50, 24.0, 24.0),
    "beccs": (2, 0.50, 8.0, 8.0),
}
MILP_OPTIONS = {"threads": 1, "mip_rel_gap": 0.005}
LP_OPTIONS = {"threads": 1}
WINDOW = 8 * 48  # 8-day rolling window, half-hourly
OVERLAP = 48  # 1-day overlap


def prepare(exp: ExportDir, uc: bool):
    n = build_network(exp)

    # D4 year-run convention: non-cyclic, initial store full.
    for s in n.storage_units.index:
        n.storage_units.loc[s, "cyclic_state_of_charge"] = False
        n.storage_units.loc[s, "state_of_charge_initial"] = float(
            n.storage_units.p_nom[s] * n.storage_units.max_hours[s]
        )

    if not uc:
        return n

    # Split each committable technology into identical integral units.
    for gen in list(n.generators.index):
        carrier = n.generators.carrier[gen]
        if carrier not in UC_PARAMS:
            continue
        units, min_pu, up_h, down_h = UC_PARAMS[carrier]
        p_nom = float(n.generators.p_nom[gen])
        p_max = (
            n.generators_t.p_max_pu[gen].copy()
            if gen in n.generators_t.p_max_pu.columns
            else None
        )
        marginal = (
            n.generators_t.marginal_cost[gen].copy()
            if gen in n.generators_t.marginal_cost.columns
            else float(n.generators.marginal_cost[gen])
        )
        n.remove("Generator", gen)
        for u in range(units):
            kwargs = {}
            if p_max is not None:
                kwargs["p_max_pu"] = p_max
            n.add(
                "Generator",
                f"{gen}-u{u}",
                bus="GB",
                carrier=carrier,
                p_nom=p_nom / units,
                committable=True,
                p_min_pu=min_pu,
                min_up_time=int(up_h * 2),
                min_down_time=int(down_h * 2),
                marginal_cost=marginal,
                **kwargs,
            )
    return n


def summarise(n, label: str, out: Path, wall_s: float) -> None:
    w = n.snapshot_weightings["generators"]
    carriers = n.generators.carrier
    energy = n.generators_t.p.mul(w, axis=0)
    by_carrier = energy.T.groupby(carriers).sum().T.sum()

    ceiling = pd.DataFrame(1.0, index=n.generators_t.p.index, columns=n.generators_t.p.columns)
    for name in ceiling.columns:
        if name in n.generators_t.p_max_pu.columns:
            ceiling[name] = n.generators_t.p_max_pu[name]
    available = ceiling.mul(n.generators.p_nom, axis=1).mul(w, axis=0)
    headroom = available.T.groupby(carriers).sum().T.sum() - by_carrier
    renewables = [c for c in by_carrier.index if "wind" in c or "solar" in c]

    rows = {
        "unserved_gwh": by_carrier.get("unserved", 0.0),
        "renewable_curtailment_gwh": float(headroom[renewables].sum()),
        "storage_charge_gwh": float((-n.storage_units_t.p.clip(upper=0)).mul(w, axis=0).sum().sum()),
        "storage_discharge_gwh": float(n.storage_units_t.p.clip(lower=0).mul(w, axis=0).sum().sum()),
        "wall_clock_s": wall_s,
    }
    for carrier, gwh in by_carrier.items():
        rows[f"gen_{carrier}_gwh"] = float(gwh)
    out.mkdir(parents=True, exist_ok=True)
    pd.Series(rows, name=label).to_csv(out / f"summary-{label}.csv")
    print(f"[{label}] " + ", ".join(f"{k}={v:.3f}" for k, v in list(rows.items())[:5]), flush=True)


def run(exp: ExportDir, uc: bool, out: Path) -> None:
    label = "uc-on" if uc else "uc-off"
    n = prepare(exp, uc)
    options = MILP_OPTIONS if uc else LP_OPTIONS
    t0 = time.monotonic()
    n.optimize.optimize_with_rolling_horizon(
        horizon=WINDOW,
        overlap=OVERLAP,
        solver_name=SOLVER,
        solver_options=options,
        linearized_unit_commitment=False,
    )
    summarise(n, label, out, time.monotonic() - t0)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--export", required=True, type=Path)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--uc", choices=["on", "off", "both"], default="both")
    args = ap.parse_args()

    exp = ExportDir(args.export)
    if args.uc in ("off", "both"):
        run(exp, False, args.out)
    if args.uc in ("on", "both"):
        run(exp, True, args.out)


if __name__ == "__main__":
    main()
