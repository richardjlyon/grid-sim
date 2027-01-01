"""Tier 2 driver, PyPSA side (openspec `pypsa-audit-programme` 4.2-4.3):
bisect a named generator's p_nom to the minimum that yields zero
unserved energy, on a `grid-cli export pypsa` directory. The mirror of
`grid-adequacy/examples/bisect_backup_lp.rs`: same candidate-capacity ->
feasibility -> bisect discipline, same bracket and tolerances, so the
two requirement figures are like-for-like.

Feasibility: shedder energy <= FEASIBLE_GWH. Our LP applies 1e-9 GWh
exactly; here the threshold is 1e-6 GWh to sit above HiGHS's default
primal tolerance on a 17k-52k period problem — recorded in the output
so the asymmetry is visible, not hidden. (Design D5: feasibility is
penalty-invariant with the shedder far above every SRMC.)

Usage:
    uv run bisect_capacity.py --export export/xval-ccc-2050-2010 \
        --tech low_carbon_dispatchable --out output/bisect-2010.csv
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from compare import SOLVER, SOLVER_OPTIONS, ExportDir, build_network

FEASIBLE_GWH = 1e-6
ABS_TOL_GW = 0.1
REL_TOL = 1e-3
CAPACITY_CEILING_GW = 1000.0


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--export", required=True, type=Path)
    ap.add_argument("--tech", required=True)
    ap.add_argument("--out", required=True, type=Path)
    args = ap.parse_args()

    exp = ExportDir(args.export)
    n = build_network(exp)

    gens = [g for g in n.generators.index if args.tech in g and n.generators.carrier[g] != "unserved"]
    if len(gens) != 1:
        sys.exit(f"expected exactly one generator matching {args.tech!r}, found {gens}")
    gen = gens[0]
    declared = float(n.generators.p_nom[gen])
    shedders = [g for g in n.generators.index if n.generators.carrier[g] == "unserved"]
    w = n.snapshot_weightings["generators"]

    rows = ["column,capacity_gw,unserved_gwh"]

    def probe(capacity_gw: float) -> float:
        n.generators.loc[gen, "p_nom"] = capacity_gw
        status, condition = n.optimize(solver_name=SOLVER, solver_options=SOLVER_OPTIONS)
        if condition != "optimal":
            sys.exit(f"solve not optimal at {capacity_gw} GW: {status}, {condition}")
        unserved = float(n.generators_t.p[shedders].mul(w, axis=0).sum().sum())
        rows.append(f"probe,{capacity_gw},{unserved}")
        print(f"probe {capacity_gw:.4f} GW -> unserved {unserved:.6g} GWh", flush=True)
        return unserved

    if probe(declared) <= FEASIBLE_GWH:
        hi, lo = declared, declared / 2.0
        while lo > ABS_TOL_GW and probe(lo) <= FEASIBLE_GWH:
            hi, lo = lo, lo / 2.0
        if lo <= ABS_TOL_GW:
            lo = 0.0
    else:
        lo, hi = declared, declared * 2.0
        while probe(hi) > FEASIBLE_GWH:
            lo, hi = hi, hi * 2.0
            if hi > CAPACITY_CEILING_GW:
                sys.exit(f"no feasible capacity below {CAPACITY_CEILING_GW} GW")
    while (hi - lo) > max(ABS_TOL_GW, REL_TOL * hi):
        mid = 0.5 * (lo + hi)
        if probe(mid) <= FEASIBLE_GWH:
            hi = mid
        else:
            lo = mid

    rows.append(f"requirement,{hi},")
    rows.append(f"declared,{declared},")
    rows.append(f"feasible_threshold_gwh,{FEASIBLE_GWH},")
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text("\n".join(rows) + "\n")
    print(f"requirement {hi:.4f} GW (declared {declared:.4f})")


if __name__ == "__main__":
    main()
