#!/usr/bin/env python3
"""Write the central-case file of each publisher's pathway.

`pathway-imports-and-flexibility` (approved 20 December 2026). A central
file is its publisher's file with two changes and no others: the aggregate
cable delivers in a shortage at the government's weighted de-rating factor,
and the publisher's electrolysers run on surplus only. Where the publisher
counts electrolysis as firm demand (NESO), that energy is taken out of firm
demand. `grid-adequacy/tests/central_case.rs` checks that nothing else
differs.

Run from the repository root: python3 scripts/central-case/build.py
Standard library only. Deterministic: the same inputs give the same bytes.
"""

import pathlib
import re
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
FACTOR = tomllib.loads(
    (ROOT / "data/reference/interconnector-derating.toml").read_text()
)["weighted_mean"]

# base file: electrolyser GW, their yearly ceiling in TWh, firm demand to
# take out as a share of the file's total (0 where the publisher already
# leaves electrolysis out), and one line on where the figures come from.
CASES = {
    "ccc-cb7-bp-2050-40y-heated": (
        20.0,
        98.7492,
        0.0,
        "The Committee: 20 GW (Table 7.7.1) and 89 TWh from surplus (p. 208), "
        "plus that energy's share of losses, 85.555 - 75.8058 = 9.7492 TWh "
        "(this file's own loss split)",
    ),
    "ccc-cb7-bp-2050": (
        20.0,
        89.0,
        0.0,
        "The Committee: 20 GW (Table 7.7.1) and 89 TWh from surplus (p. 208); "
        "this file carries no losses",
    ),
    "ccc-cb7-bp-2035": (
        8.0,
        29.0,
        0.0,
        "The Committee: 8 GW (Table 7.7.1) and 29 TWh from surplus (p. 208); "
        "this file carries no losses",
    ),
    "fes2025-ee-2050": (
        14.71,
        81.910 * 784.736 / (784.736 - 14.959 - 41.469),
        81.910 / (784.736 - 14.959 - 41.469),
        "NESO: 14.71 GW grid-connected (FLX1 v006) and 81.910 TWh (ED1 v006), "
        "grossed up for losses by NESO's own yearly factor, 784.736 over "
        "728.308. NESO counts it as firm demand, so it is taken out of "
        "annual_scale",
    ),
    "fes2025-ee-2035": (
        1.51,
        7.360 * 450.076 / (450.076 - 9.004 - 25.923),
        7.360 / (450.076 - 9.004 - 25.923),
        "NESO: 1.51 GW grid-connected (FLX1 v006) and 7.360 TWh (ED1 v006), "
        "grossed up for losses by NESO's own yearly factor, 450.076 over "
        "415.149. NESO counts it as firm demand, so it is taken out of "
        "annual_scale",
    ),
}


def one(pattern: str, replacement, text: str) -> str:
    """Replace exactly one match, or stop."""
    out, count = re.subn(pattern, replacement, text, flags=re.M)
    if count != 1:
        raise SystemExit(f"{pattern!r}: {count} matches, expected 1")
    return out


def central(base: str) -> str:
    capacity, ceiling, firm_share, source = CASES[base]
    text = (ROOT / "scenarios" / f"{base}.toml").read_text()
    text = one(rf'^name = "{re.escape(base)}"$', f'name = "{base}-central"', text)
    text = one(
        r'^description = "(.*)"$',
        lambda m: 'description = "CENTRAL CASE (cables in a shortage, '
        f'electrolysers on surplus) of: {m.group(1)}"',
        text,
    )
    text = one(
        r'^name = "aggregate-interconnection-inert"$',
        'name = "aggregate-interconnection-stress"',
        text,
    )
    text = one(
        r"^availability = 0\.0\b.*$",
        "availability = 1.0\n"
        f"stress_factor = {FACTOR}             "
        "# data/reference/interconnector-derating.toml, weighted_mean",
        text,
    )
    if firm_share:
        text = one(
            r"^annual_scale = ([0-9.]+)$",
            lambda m: f"annual_scale = {float(m.group(1)) * (1.0 - firm_share)!r}"
            f"   # the publisher's file has {m.group(1)}; electrolysis taken out",
            text,
        )
    block = (
        "# Electrolysers on surplus only (central case).\n"
        f"# {source}.\n"
        "[zones.demand.electrolysis]\n"
        f"capacity_gw = {capacity}\n"
        f"annual_energy_twh = {round(ceiling, 4)}\n\n"
    )
    first_fleet = text.index("[[zones.fleet]]")
    # Keep any comment lines that sit directly above the first fleet entry
    # with that entry.
    at = first_fleet
    while True:
        previous = text.rfind("\n", 0, at - 1) + 1
        if text[previous:at].startswith("#"):
            at = previous
        else:
            break
    text = text[:at] + block + text[at:]
    header = (
        f"# CENTRAL CASE of scenarios/{base}.toml\n"
        "# (`pathway-imports-and-flexibility`, approved 20 December 2026).\n"
        "# Written by scripts/central-case/build.py: do not edit by hand.\n"
        "#\n"
        "# It is that file with these changes and no others. Where the header\n"
        "# below says autarky, no imports or inert cables, THIS REPLACES it:\n"
        f"#  1. The aggregate cable delivers its rating times {FACTOR} when\n"
        "#     Britain is short (demand above its own must-take supply plus all\n"
        "#     of its plant), ahead of the stores, and nothing at any other\n"
        "#     time. No exports. The factor is the government's Capacity Market\n"
        "#     de-rating factors for 2030/31, weighted by cable capacity: flat,\n"
        "#     and blind to a cold, still week across Europe in 2050.\n"
        "#  2. The publisher's electrolysers run on surplus only.\n"
        "# The publisher's flexible demand is NOT in this file: the central-case\n"
        "# figures apply it to the demand series (grid_adequacy::shift_load,\n"
        "# grid-adequacy/tests/central_case.rs). A plain run of this file is\n"
        "# therefore harder on the pathway than the central case.\n"
        "#\n"
    )
    return header + text


def main() -> None:
    for base in CASES:
        path = ROOT / "scenarios" / f"{base}-central.toml"
        path.write_text(central(base))
        print(path.relative_to(ROOT))


if __name__ == "__main__":
    main()
