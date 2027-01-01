# Data provenance and licensing

The engine's data packs are **fetched and built, never committed** — this
repository carries only `data/packs/*.sha256` checksum manifests and the small
cited reference files under `data/reference/`. Anyone can rebuild the packs
from the primary sources with the committed fetch scripts (`scripts/`,
`grid-cli fetch-data`); the manifests pin what a correct build produces. The reference files have
a manifest too, `data/packs/reference.sha256`: a run that reads one checks it
and refuses it if it has changed. To change one on purpose, edit it, run
`scripts/update-reference-manifest.sh`, and commit both with the reason.
Authoritative source-by-source detail lives in `docs/05-validation.md`.

## Licence

The **derived data packs published by this project** (and the committed
reference files in `data/reference/`, except where a row below says
otherwise) are licensed under **Creative Commons Attribution 4.0
International (CC-BY-4.0)** — see `data/LICENSE`. The engine code is
licensed separately (MIT OR Apache-2.0; see the repository root).

Redistribution of a derived pack is only offered where every upstream source
permits it. Sources are kept physically separable (one pack per source
family, one manifest per pack) so no pack inherits a restriction from an
input it does not use.

## Sources, attribution strings, redistribution status

| Pack(s) | Source | Upstream licence | Redistributable in our packs? | Required attribution |
|---|---|---|---|---|
| `cf`, `cf-gb2`, `cf-gb3`, `era5`, `weather-gb-t2m-pop` (weather-derived capacity factors and temperature traces, 1985–2024) | ERA5, Copernicus Climate Change Service (C3S) | CC-BY 4.0 | Yes | "Contains modified Copernicus Climate Change Service information [year]. Neither the European Commission nor ECMWF is responsible for any use that may be made of the Copernicus information or data it contains." |
| `wind-speed-sites`, `cf-pathway` (hourly wind speed at 100 m at each of the eighteen wind sites, 1985–2024, kept from the raw cutout by `scripts/pathway-wind/extract_speeds.py`; and the named pathways' wind traces made from it by `scripts/pathway-wind/lift.py`, added 20 December 2026) | ERA5, Copernicus Climate Change Service (C3S) | CC-BY 4.0 | Yes | "Contains modified Copernicus Climate Change Service information [year]. Neither the European Commission nor ECMWF is responsible for any use that may be made of the Copernicus information or data it contains." |
| `2024` (demand, generation by fuel, interconnector flows), `demand-tiled`, `response-holdings`, inertia outturn | NESO Data Portal | NESO Open Data Licence (OGL-compatible) | Yes | "Supported by National Energy SO Open Data" |
| `planned-2030-limits` (Clean Power 2030 planned wires with 2024's outages: NESO's day-ahead limits on boundaries B4 and B6 in 2024, as tiled in `tiled-2024`, times the ratio of the 2030 and 2024 planning capabilities; `scripts/cp2030-planned-limits/build.py`, added 20 December 2026) | NESO Data Portal | NESO Open Data Licence (OGL-compatible) | Yes | "Supported by National Energy SO Open Data" |
| `2024` price traces, FUELHH | Elexon BMRS / Insights | Elexon open terms, attribution | Yes | "Contains BMRS data © Elexon Limited copyright and database right [year]" |
| `fes2025`, `cb7`, `etys`, `costs-evidence` | NESO FES 2025 / CCC CB7 / NESO ETYS / cited public reports | Open (per-file citations in the pack build scripts and `data/reference/`) | Yes | Per-source citation as recorded in the manifest/build script |
| `entsoe-2024`, `cf-eu`, `era5-eu` (continental zones) | ENTSO-E Transparency Platform (load/generation/capacity); ERA5 for `era5-eu` | ENTSO-E TP terms: **use permitted, raw redistribution not permitted** | **No — fetch yourself** with a free ENTSO-E API token and the committed `scripts/fetch-entsoe` pipeline | n/a (not redistributed) |
| `cp2030-trade` (Clean Power 2030 imports and exports, 1985–2024 weather) | **A rule, not data** (`scripts/pathway-supply/build.py`), sized to the 2030 trade totals and interconnector capacity in NESO's Clean Power 2030 data workbook, sheet ES1 | Workbook: NESO website terms; **it is not on the Open Data Portal, so reuse is not clearly licensed** | Totals quoted with citation; the workbook is not redistributed | "Supported by National Energy SO Open Data" |
| `tyndp2024-gb-cables` (hourly flows on every cable to Britain, and Britain's marginal cost and energy not served, in the publisher's own 2050 results: Distributed Energy and Global Ambition, weather years 1995, 2008, 2009) | ENTSO-E and ENTSOG, TYNDP 2024 Scenarios, market-model output files, `https://2024-data.entsos-tyndp-scenarios.eu/files/scenarios-outputs/<SET>.zip` (fetched 20 December 2026); copied out by `scripts/tyndp-2050-cables/extract.py`, which adds flows and changes nothing | **CC BY 4.0** (the publisher's download page, "Use of Data") | Redistributable with attribution | "TYNDP 2024 Scenarios" (ENTSO-E and ENTSOG) |

## Inputs added in December 2026

Retrieved 19 December 2026. Checksums are SHA-256 of the publisher's file unless stated.

| Input | Source | URL | Licence | Checksum |
|---|---|---|---|---|
| `data/reference/ev-charging-profile.toml` | Department for Transport, Electric Chargepoint Analysis 2017: Domestics, tables DC1 and DC2 | https://assets.publishing.service.gov.uk/media/5c114a23ed915d0c1bc0d585/electric-chargepoint-analysis-2017-domestics-tables.ods | Open Government Licence v3.0 | `d83f13f79d8dfb73a1fdfc5b949755950a70d8126e5bf9fcbad92022124ead4f` |
| `demand-weather` pack: fitted to `neso-demand/raw/` (half-hourly demand, 2015–2019 and 2022–2024; one checksum per file in `data/packs/neso-demand.sha256`) | NESO, Historic Demand Data | https://www.neso.energy/data-portal/historic-demand-data | NESO Open Data Licence. Attribution: "Supported by National Energy SO Open Data" | per file, in the manifest |
| Nuclear `minimum_output` = 0.96 in the scenarios | Elexon half-hourly generation by fuel, 2024 (`data/packs/2024`, already listed above). Lowest ratio of nuclear output to its own seven-day median, in the 1% of half-hours with least gas and coal output, gaps in the record left out | as the 2024 pack | Elexon open licence, as the 2024 pack | the 2024 pack's manifest |
| `data/reference/plant-availability.toml` | NESO, Capacity Market De-Rating Factors, 2030-31 T-4 auction. URL and checksum of the download are in the file | 2026-12-19 | NESO Open Data Licence. Supported by National Energy SO Open Data | in the file |
| `data/reference/heat-daily-profile.toml` | Watson, Lomas and Buswell, data for "How will heat pumps alter national half-hourly heat demands?", Loughborough University. https://doi.org/10.6084/m9.figshare.13547447.v1 ; built by `scripts/heat-profile/build.py` | 2026-12-19 | CC BY 4.0 | in the file |
| `data/reference/inertia-constants.toml`, `[running_units]`: size and loading of GB units | Elexon, actual generation per unit (B1610), every eighth day of 2024, and the unit register. https://data.elexon.co.uk/bmrs/api/v1/datasets/B1610/stream ; built by `scripts/running-units/build.py` | 2026-12-19 | Elexon open licence, attribution as above | rebuilt twice, same values |
| `data/reference/neso-frequency-2026-05-24-event-window.csv` and `scenarios/events/gb-2026-05-24.toml` (the IFA2 trip of 24 May 2026) | NESO, Historic Frequency Data (May 2026) and System Inertia 2026-27; Elexon FUELINST and initial demand outturn. URL and checksum of the frequency file are in the CSV | 2026-12-19 | NESO Open Data Licence. Supported by National Energy SO Open Data; Elexon open licence | in the file; inertia file `a35f3073323c08de131343d0865c82d0992cf8905ab01afd0dc24a8af5d2ed57` |
| `data/reference/inertia-constants.toml`, `[demand]`: 1.75 s | Bian, Wyman-Pain, Li and others, IEEE Transactions on Power Systems 33 (2018), https://doi.org/10.1109/TPWRS.2017.2773531 | 2026-12-19 | One published figure, cited; nothing else is reproduced | n/a |
| `held-out` pack (demand, generation by fuel and inertia for 2022 and 2023) and `data/reference/held-out-years.toml` | Elexon FUELHH; NESO System Inertia and Historic Demand Data; DESNZ Energy Trends 6.1 (December 2026), https://assets.publishing.service.gov.uk/media/6b21779a1be320b21c290e79/ET_6.1_DEC_26.xlsx ; built by `scripts/held-out-years/build.py` | 2026-12-19 | Elexon open licence; NESO Open Data Licence; Open Government Licence v3.0 | `data/packs/held-out.sha256` |
| `data/reference/interconnector-derating.toml` (how much of each cable counts in a shortage) | Department for Energy Security and Net Zero, Capacity Market auction parameters: letter from DESNZ to NESO, July 2026, Table 2 (T-4 auction for 2030/31), published 21 July 2026. https://www.gov.uk/government/publications/capacity-market-auction-parameters-letter-from-desnz-to-neso-july-2026/full-details-of-auction-parameters-and-interconnector-de-rating-factors | 2026-12-20 | Open Government Licence v3.0 | a web page, transcribed whole; no file to checksum |

Notes:

- GB↔FR / GB↔BE interconnector flows are sourced from Elexon/NESO, never
  ENTSO-E (ENTSO-E excludes IFA and Nemo Link even from its open
  physical-flows list).
- renewables.ninja is CC BY-NC and was used only as an internal
  cross-check during validation; nothing derived from it is committed or
  shipped (see `docs/notes/d1-renewables-ninja-licence.md`).
- Scenarios under `scenarios/` embed small *derived aggregates* (zone
  capacities, cost recipes) with per-value citations in the file; the two
  continental scenarios cite ENTSO-E-derived aggregates, which the ENTSO-E
  terms permit for any purpose with attribution — reproduction of their
  underlying traces is bring-your-own-token.
