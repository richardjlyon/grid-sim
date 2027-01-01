# The claims

This folder holds the two lists behind the claims page.

- `claims.toml`: every published sentence that carries a number or a direction, with the measure it is judged by. A claim is a direction (it holds or fails in every case run), a central figure (what the model gives on the assumptions its sentence states; no pass mark, no bounds, every figure in the sentence named beside its source) or a recorded figure. No claim is a range.
- `challenges.toml`: the other defensible ways of making a choice the model makes. Each has a list of settings.

The page made from them is `docs/11-claims.md`. It shows, for each direction, its own case, the result under each challenge setting, and the two corners; and for each central figure, the central figure, a table of what moves it, and the highest and lowest case run, which are cases that were run and not bounds. Do not edit the lists to make a claim pass. A direction that fails is reworded or withdrawn, and the change is recorded.

## Running a claim yourself

You want to change one choice and run one claim's measure again. There is no separate tool for this. The honest route is to edit a copy of the test that already runs the measures and run that one test. It covers the Committee's 2050 system (the claims whose id starts `ccc2050`). The Clean Power 2030, Royal Society and frequency claims have no such shortcut: their cases are built inside `grid-adequacy/tests/claims_runs.rs` and `grid-stability/tests/claims_loss.rs`, and you run the whole file (see "Running every claim" below).

**Where a setting is made.** A setting is a number in a challenge's `settings` list in `claims/challenges.toml`. Count from zero. For `cables`, `[0.0, 0.2814, 0.6159, 0.8063]`, setting 3 is 0.8063. A challenge a case does not name keeps its as-built setting.

**The one-case test.** `timings_of_one_case_of_each_kind` in `grid-adequacy/tests/claims_runs.rs` is marked ignored, so it runs only when asked. It works through a list of named cases and, for each, prints three figures:

1. the number of the forty weather years with energy not served, and the mean energy not served in TWh a year (the measure of the claim `ccc2050-published-fleet-short`);
2. the smallest backup fleet in GW with nothing unserved in forty years;
3. the smallest backup fleet in GW at the GB standard of three expected hours short a year, counting unit breakdowns.

**Steps.** Run these in the root of the folder. Rust is pinned by `rust-toolchain.toml`; the first build takes several minutes.

1. In `grid-adequacy/tests/claims_runs.rs`, find the list that starts `("own case", own.clone())`. Delete the lines you do not want and add one of your own, for example:

   ```rust
   ("cables at 80.63% and nuclear minimum 0", case(&[("cables", 3), ("nuclear-minimum", 0)])),
   ```

   Each pair is the challenge's name and the number of the setting.
2. To try a value that is not in the list, add it at the end of that challenge's `settings` list in `claims/challenges.toml`. It takes the next number. For `nuclear-minimum`, adding `0.3` gives it number 3, and `("nuclear-minimum", 3)` runs it.
3. Run:

   ```
   cargo test --locked --release -p grid-adequacy --test claims_runs timings -- --ignored --nocapture
   ```

   The lines to read start with `TIMING`.

**What it gave when run in the review room** (a Mac Mini, one case at a time):

- `cables at 80.63% and nuclear minimum 0`: 40 years short, 4.155 TWh a year; backup 97 GW; fleet at the standard 80 GW.
- `nuclear minimum 0.3` (after adding 0.3 to the list): 40 years short, 6.140 TWh a year; backup 103 GW; fleet at the standard 86 GW.

One case takes about 27 seconds: 0.5 seconds for the years short, 2.7 seconds for the backup fleet, 24 seconds for the fleet at the standard. The list the file ships with has nine cases and takes about four minutes. Run one heavy job at a time: each case holds forty years of inputs in memory and uses every core.

The `store-rule` challenge's third setting (`cycling`) has no backup figure; the test prints `NaN` for it.

This route prints a figure. It does not judge the claim. To compare it, look at the central figure and the rows of what moves it on the page, or for a direction at its `holds_if` in `claims.toml`.

## Running every claim

- `cargo test --locked --release -p grid-adequacy --test claims_structure --test claims_logic --test claims_page`: the lists and the page; seconds.
- `cargo test --locked --release -p grid-adequacy --test claims_runs`: every claim run against every challenge, each result held against its pin. About ten minutes.
- `cargo test --locked --release -p grid-stability --test claims_loss`: the frequency claim. About twenty seconds.
- `cargo test --locked --release -p grid-adequacy --test claims_page regenerate_claims_page -- --ignored`: remakes `docs/11-claims.md` from the lists and the pins. It gives the page as shipped, byte for byte.
