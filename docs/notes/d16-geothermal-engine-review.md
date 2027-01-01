# D16 engine package + continuum re-run — reviewer adjudication

2026-07-06 (reviewer, pre-commit gate). Package under review: the
UNCOMMITTED working tree implementing D16
(`docs/notes/d16-geothermal-source-temperature.md`; work order
`docs/notes/d16-work-order.md`; implementer's record
`docs/notes/d16-geothermal-engine-run-report.md`). Reviewed against
docs/02 (ADR-4 units, ADR-5 determinism), docs/06, docs/05 rules 1–4,
the D16 note rules 1–6, and the work order's load-bearing safety
property. Every claim below was verified by running it, not read from
the report.

## Verdict: **ACCEPT-WITH-CONDITIONS** (two conditions, both doc-only; no code change required)

## What was independently verified (all green)

1. **Gates, run by the reviewer**: `cargo fmt --all --check` clean;
   `cargo clippy --workspace --all-targets --release -- -D warnings`
   clean; `cargo test --workspace --release` exit 0 —
   `geothermal_depth` binary 5 passed / 1 ignored (the OWED anchor,
   debt named in the ignore message), all committed suites green.
2. **The safety pin (D16 rule 4 test 1)**: the three committed D9 pins
   re-ran green in `grid-adequacy/tests/heating.rs` (92.23871490574456
   / 113.4466987983204 GW; 23,872 / 40,224 GWh, at the same 200 GW
   store-power convention the continuum table uses — verified at
   heating.rs:211). The absent-depth arithmetic in
   `grid-core/src/heating.rs::compute_overlay` was checked expression
   by expression: the `component_cop` closure's `else` arm and the
   `None` source arms reproduce the committed pre-v8 calls with
   identical arguments in identical order — no path differs. The
   datum path shares `kusuda_achenbach` with `fit_ground_wave` and
   adds `gradient × 0.0` to the mean; the unit test asserts full
   struct equality (`re_anchored` at the datum `==` the fitted wave).
3. **heating-cop-v2 is purely additive**: the diff touches only the
   header comments, the schema string, and the new `[geothermal]`
   section. No v1 value edited; the parse-pin test still asserts every
   v1 number.
4. **Citations**: sha256 of the source PDFs matches the file header for
   both [BUSBY14] and [BT17]; the two quoted sentences ("average UK
   geothermal gradient is 26 °C km-1, but locally it can exceed 35",
   "assuming a geothermal gradient of 28 °C km−1") verified inside the
   checksummed PDFs via pdftotext. Licence lines consistent with the
   standing BUSBY15/16 NORA precedent; BT17 CC BY 4.0. [PC26]
   provenance (personal communication, thread named) recorded with the
   margin direction stated.
5. **Schema v8**: `SchemaVersion7Superseded` carries the docs/05 rule-4
   migration message (names the field, the gshp-only rule, the
   version-line-only migration, docs/03); the frozen fixture
   `grid-core/tests/fixtures/v7-gb-2024-reference.toml` is
   byte-identical to the pre-migration committed reference scenario
   (sha256 570176e3… = `git show HEAD:scenarios/gb-2024-reference.toml`).
   All 14 scenario diffs verified version-line-only. `resource_depth_m`
   crosses the API as `Length` and the gradient as the new
   `TemperatureGradient` newtype (ADR-4); validation is structured
   (gshp-only, positive-finite), no library panics introduced, no new
   dependencies, determinism preserved (no clock/global/randomness in
   any touched path; the ADR-5 test green).
6. **The knowing re-pin**: `regression_8zone.rs` `PINNED_SCENARIO_SHA256`
   — old sha matches the HEAD file, new sha matches the working-tree
   file whose only change is the version line; the five per-zone RESULT
   digests are untouched by the diff. Correctly recorded as a file-hash
   re-adjudication, not a result move.
7. **The pinned continuum**: every number in the run-report table
   matches `continuum_curve_peak_and_storage_vs_depth_pinned`
   (grid-adequacy/tests/geothermal_depth.rs), which the reviewer's own
   test run executed green against the local packs — the publication
   rule is satisfied ahead of any quote.
8. **docs/03**: migration note and committed-reference registry entry
   (heating-cop-v2) accurate against the code and data file.

## The two interpretation rulings — RATIFIED

- **Ruling 1 (gradient datum `z − loop_depth`)**: the D16 note's rule-1
  formula (`G·z` from the surface) is internally inconsistent with its
  own rule-4 test-1 (bit-identity at the explicit shallow default:
  G × 1 m = 0.025 °C ≫ any pin tolerance). The implemented loop-depth
  datum is the only resolution satisfying the load-bearing property; it
  is conservative (under-credits depth by 0.025 °C, far inside the
  band) and is recorded in the data file, docs/03, and the module docs.
  The work order's "STOP and report" was discharged by reporting the
  ruling in the run report under the supervisor's collapsed one-package
  sequencing; this adjudication ratifies it. docs/03 now carries the
  normative formula.
- **Ruling 2 (per-period cap-then-switch)**: per-period COP continuity
  is unachievable with the calibrated curve and its 15 K ΔT floor
  frozen (curve tops out at 4.611 vs cop_const 15.0); the note's own
  prescribed mechanism ("capped at, then handed to") is what was built.
  The one honest step in the depth aggregate (peak +11.75 → +4.21 GW
  between 1250 and 1500 m, where the binding winter hours flip) is
  correctly disclosed in the run report and the data-file comment, and
  MUST travel with any ch. 27 / reply-to-the correspondent quote of the curve
  (it does, in the report's reading and caveats). An uncalibrated
  bridge regime would have violated the frozen-calibration rule and
  broken the explicit-1 m invariance. Ratified.

## Conditions (before commit)

1. **Propagate the D10 v8 → v9 re-target to the places an implementer
   would actually read.** The package claims the re-target but records
   it only in docs/03 and a code comment. `docs/notes/d10-ev-overlay.md`
   still says v8 throughout (rule 6 heading "(v8 bump)", lines ~381,
   403, 407, 493–496, 526, 561, 572) and the docs/08 D10 row still says
   "schema v8, additive". Required change: a dated banner note at the
   top of the D10 note (one entry: "schema bump re-targeted v8 → v9 —
   v8 taken by D16, 2026-07-06; read v9 wherever this note says v8")
   and the same parenthetical in the docs/08 D10 row. The D16 note's
   own instruction is "coordinate the bump; do not collide" — a future
   D10 implementer following the adopted note as written would collide.
2. **Bring the status records current at commit.** The docs/08 D16 row
   still reads "Design DRAFTED …, adjudication PENDING" and
   `memory/project-state.md` still reads "AWAITING DISPATCH" — both now
   false. Update the D16 row (engine package delivered; adjudicated
   ACCEPT-WITH-CONDITIONS, this note; anchor OWED) and the
   project-state entry (delivered + gated; owed items: calibration
   anchor, ch. 27 figure) in the same commit as the package (CLAUDE.md
   session hygiene: the state file must be true at end of session).

## Notes (non-blocking)

- (a) **Defence-in-depth**: `compute_overlay` builds `entry_waves` for
  ANY entry carrying `resource_depth_m`; the gshp-only rule lives only
  in `Scenario::validate`, and `entry_params`' heat-pump arm copies the
  depth for ASHP too. Unreachable through the validated load path, but
  a raw `HeatingSpec` fed to the library function would silently give
  an ASHP a ground wave. Suggest filtering on `kind == Gshp` in the
  wave construction next time the file is touched.
- (b) **TDD evidence**: a single uncommitted package cannot demonstrate
  red-first by commit order; the run report's compile-level-RED record
  is accepted as the evidence under the supervisor's collapsed
  sequencing. The substance (frozen fixture, refusal test, property
  tests, exact-arithmetic unit tests including the cap side and the
  per-component 1200 m case) is exemplary.
- (c) The sequencing deviation itself (data + engine + re-run as one
  package, gate at the end) was supervisor-instructed and is recorded
  in the run report; noted, not held against the implementer.
- (d) **Owed, carried forward**: the rule-4 test-4 calibration anchor
  (`#[ignore]`d, debt named — un-ignore and pin when the company (on file)/United
  Downs/Southampton/Eastgate data arrives); the ch. 27 figure through
  the `figures/` pipeline. The direct-use pass-through's inherited
  network-loss basis is a stated stand-in convention — keep it in the
  quote caveats.
- (e) Untracked working-tree residue not part of this package:
  `figures/rs-37y-storage-trace.{csv,png}` (Jul 4). Do not sweep into
  the D16 commit. Whether `docs/notes/d16-work-order.md` is committed
  is the supervisor's call; this review and the run report should be.

## Bottom line

The physics extension is faithful to the note, the safety spine held
under independent re-measurement, the data discipline (provenance,
licence, checksums, quoted-sentence verification) is complete, and the
one schema collision hazard the note itself warned about is the only
real defect — a documentation propagation, fixable in minutes. Apply
the two conditions and commit.
