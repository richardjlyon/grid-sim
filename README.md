<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.png">
    <img alt="GridSim — Deterministic GB electricity system simulator" src="docs/assets/hero-light.png" width="900">
  </picture>
</h1>

**An open, deterministic Rust simulator of the Great Britain electricity system.<br>40 years of real weather (1985–2024). Half-hourly dispatch + swing-equation stability. Every figure pinned by checksum.**

[![CI](https://img.shields.io/github/actions/workflow/status/richardjlyon/grid-sim/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/richardjlyon/grid-sim/actions)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-141413?style=flat-square&logo=rust&logoColor=white)](rust-toolchain.toml)
[![Code Licence](https://img.shields.io/badge/code-MIT%20%2F%20Apache--2.0-1C3554?style=flat-square)](LICENSE-MIT)
[![Data Licence](https://img.shields.io/badge/data-CC--BY--4.0-1C3554?style=flat-square)](data/LICENSE)

**[Website (gridsim.co.uk)](https://gridsim.co.uk) · [Published Claims](docs/11-claims.md) · [Limits](docs/10-limits.md) · [Validation](docs/05-validation.md)**

[Questions it answers](#questions-it-answers) · [Validation](#validation-at-a-glance) · [Published outputs](#published-outputs) · [Quickstart](#quickstart) · [How it compares](#how-it-compares) · [What it does not do](#what-gridsim-does-not-do) · [About](#about)

<code>cargo build --workspace && cargo test --workspace --lib</code>

<br><br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/gridsim-architecture-dark.png">
  <img src="docs/assets/gridsim-architecture-light.png" alt="GridSim architecture: NESO, Elexon and ERA5 data packs verified by SHA-256 feeding grid-core, grid-adequacy (40-year dispatch and HiGHS LP), grid-stability (swing equation), grid-cli, offline Run Viewer, and gridsim.co.uk" width="900">
</picture>

</div>

<br>

## Questions it answers

Every claim in [`docs/11-claims.md`](docs/11-claims.md) is generated automatically from a committed scenario file, a SHA-256 data-pack manifest, and a pinned regression test — never typed by hand:

- *"With the 38 GW of backup published by the Committee on Climate Change, does the 2050 fleet keep the lights on across 40 weather years?"* → `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- *"How much wind is curtailed in Clean Power 2030 on 2024 transmission wires versus planned reinforcements?"* → `scenarios/cp2030-3zone-2024wire.toml` vs `cp2030-3zone-plannedwire.toml`
- *"How much long-duration storage does a wind-and-solar GB grid require across 37 weather years?"* → `scenarios/royal-society-37y-heated.toml`
- *"When synchronous generation is low, how deep is the frequency nadir after a largest-infeed loss?"* → `grid-cli stability event`

---

## Validation at a glance

| Check | What it tests | Result | Reference |
|---|---|---|---|
| **2024 yearly closure** | 2024 fleet run against 2024 outturn gas burn | **73.45 TWh** modelled vs **72.79 TWh** observed (**+0.91%**, pinned to ±0.01 TWh) | [`docs/05-validation.md`](docs/05-validation.md) |
| **Out-of-sample weather skill** | Half-hourly dispatch on 2022, 2023, and 2024 with nothing fitted to the tested year | Passes half-hourly gates; misses yearly gas total by up to **10%** | [`docs/05-validation.md`](docs/05-validation.md) |
| **Price-output guard** | Prevents unvalidated price or cost figures leaking out of pathway runs | Compiled-in SHA-256 allowlist (`GB-2024-reference` only); CLI refuses any unlisted file | [`docs/10-limits.md`](docs/10-limits.md) |

> *A regression pin proves a figure has not drifted — not that the assumption behind it is right. Gates against observed outturn are separate tests; gates the model fails stay visible as `#[ignore]`d tests naming the finding.*

---

## Published outputs

<table>
<tr>
  <td align="center" width="33%"><a href="figures/ccc-2050-capacity-bridge.png"><img src="figures/ccc-2050-capacity-bridge.png" alt="CCC 2050 capacity bridge"></a><br><b>CCC 2050 Capacity Bridge</b><br><sub>Backup required vs published 38 GW</sub></td>
  <td align="center" width="33%"><a href="figures/ccc-2050-cop-collapse.png"><img src="figures/ccc-2050-cop-collapse.png" alt="Heat-pump COP collapse in cold spells"></a><br><b>Cold-Spell Heat Demand</b><br><sub>Heat-pump COP drop vs peak load</sub></td>
  <td align="center" width="33%"><a href="figures/rs-37y-storage-trace.png"><img src="figures/rs-37y-storage-trace.png" alt="37-year storage trace"></a><br><b>37-Year Storage Trace</b><br><sub>Multi-year wind-drought drawdown</sub></td>
</tr>
</table>

---

## Quickstart

```bash
# 1. Build the workspace (toolchain pinned in rust-toolchain.toml; HiGHS LP vendored)
cargo build --workspace --release

# 2. Run the hermetic unit suite (no data pack needed)
cargo test --workspace --lib

# 3. Rebuild the local GB data pack from official NESO, Elexon, and ONS sources
cargo run --release -p grid-cli -- fetch-data

# 4. Validate and run the 2024 reference scenario
cargo run --release -p grid-cli -- validate scenarios/gb-2024-reference.toml --summary
cargo run --release -p grid-cli -- run scenarios/gb-2024-reference.toml
```

Data packs are **fetched and built locally, never committed** — the repository carries only their checksum manifests (`data/packs/*.sha256`). GB packs rebuild from open NESO, Elexon, ONS, and Copernicus sources; the continental scenarios also require a free ENTSO-E Transparency Platform token. See [`data/PROVENANCE.md`](data/PROVENANCE.md).

<details>
<summary><b>CLI subcommands</b> (<code>run</code>, <code>sweep</code>, <code>solve</code>, <code>stability</code>, <code>plot</code>, <code>validate</code>, <code>fetch-data</code>)</summary>

- `grid-cli run <scenario.toml>` — half-hourly chronological dispatch writing CSV, Parquet, monthly mix, and a deterministic digest summary.
- `grid-cli sweep <grid|heating-mix|per-year|wind-capacity>` — order-preserving parallel parameter sweeps (`rayon`).
- `grid-cli solve` — bisection solver for minimum storage energy capacity with zero unserved demand.
- `grid-cli stability <event|inertia|pathway>` — swing-equation frequency nadir and minimum-inertia hour finder.
- `grid-cli plot` — renders PNG charts with embedded provenance footers.
- `grid-cli validate` — parses and checks scenario schemas without needing data packs.
- `grid-cli fetch-data` — fetches and checksum-verifies upstream NESO, Elexon, and ONS inputs.

</details>

---

## How it compares

| | Official pathways (NESO FES / CCC) | Commercial models (Aurora / Baringa) | PyPSA / academic frameworks | GridSim |
|---|---|---|---|---|
| **Auditability** | Summary spreadsheets; model closed | Proprietary black box | Open code; scenarios often custom | Every figure = `f(scenario, pack SHA-256, git hash)` |
| **Speed (40-year half-hourly)** | Not publicly runnable | Cloud / licence gated | Minutes to hours (Python) | Seconds (compiled Rust + vendored HiGHS) |
| **Coupled stability** | Separate studies | Rarely coupled | Dispatch-focused | Coupled adequacy + swing-equation inertia and nadir |
| **Unvalidated outputs** | Often presented as forecasts | Client-configured | Caller's responsibility | Hard-blocked by compiled SHA-256 price guard |
| **Limits** | Buried in annexes | NDA | Paper-specific | One first-class page ([`docs/10-limits.md`](docs/10-limits.md)) |

The trade-offs are real. GridSim is a **GB-focused single-to-multi-zone research instrument**, not a full AC power-flow transmission model or a European market price forecaster. If you need nodal AC contingency analysis or commercial forward-curve pricing, use a dedicated power-flow or market-dispatch tool.

---

## What GridSim does not do

Read [`docs/10-limits.md`](docs/10-limits.md) before quoting any figure. Key boundaries enforced in code:

- **No unvalidated future prices or cost stacks** — `grid-cli` refuses to emit prices, capture prices, or £/MWh stacks for any scenario whose parsed SHA-256 is not on the validated allowlist (`GB-2024-reference`).
- **No hidden sensitivity ranges** — [`docs/11-claims.md`](docs/11-claims.md) publishes central figures beside explicit challenge tables showing how contested assumptions move each result.
- **No committed third-party data** — data packs rebuild locally and verify against committed `.sha256` manifests.

---

## It's working if…

- `cargo test --workspace --lib` passes offline with zero external data.
- `cargo clippy --workspace` passes with `unsafe_code`, `missing_docs`, `unwrap_used`, `expect_used`, and `panic` denied across the library crates.
- Running the same scenario twice yields a bit-identical result digest (`created_utc` sits outside every digest).
- Changing a single number in `gb-2024-reference.toml` causes the compiled price guard to refuse price output until re-validated.

---

## Architecture & Documentation

Start at [`docs/00-doc-map.md`](docs/00-doc-map.md). The four Cargo workspace crates (`grid-core`, `grid-adequacy`, `grid-stability`, `grid-cli`), the offline run viewer (`viewer/index.html`), and the separate Quarto publication site (`gridsim.co.uk`) are governed by the immutable Architecture Decision Record in [`docs/02-architecture.md`](docs/02-architecture.md).

---

## Licence & Citing

- **Code:** dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
- **Data:** derived data packs and committed reference data under [CC-BY-4.0](data/LICENSE) with upstream attribution ([`data/PROVENANCE.md`](data/PROVENANCE.md)).
- **Citing:** see [`CITATION.cff`](CITATION.cff).

---

## About

Built by **Richard Lyon** — energy economist, former energy executive, and author of [*The Energy Trap*](https://richardlyon.net/).

GridSim is part of an open-model suite on the Great Britain electricity system:

- **[The Subsidy Clock](https://subsidyclock.co.uk)** — daily audit of UK climate policy costs through electricity bills since 2002.
- **[GB Grid Margin](https://gridmargin.co.uk)** — live reliability and firm-capacity exposure from Elexon BMRS data.
- **[GridSim](https://gridsim.co.uk)** — hour-by-hour system adequacy and stability across 40 years of real weather.
- **[Affordable Energy Report Series](https://richardlyon.net/programmes/affordable-energy/)** — independent policy reports publishing their frozen models, data manifests, and SHA-256 verification hashes.

Published research and essays live at **[richardlyon.net](https://richardlyon.net/)**. For speaking or independent advisory enquiries, see **[richardlyon.net/consulting](https://richardlyon.net/consulting/)**.
