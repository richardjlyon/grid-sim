# Limitations

The model's limits are stated once, in [`docs/10-limits.md`](../10-limits.md). This page keeps the smaller limits from earlier rounds.

Six limits that are small beside the ones on each result page, from the hostile
review of 19 December 2026 (`minor-method-notes`). Checked the same day.
Items from 7 on are from the second review of 20 December 2026, and are not small.

1. **Store sizes (M-11).** A size now counts as enough only if the store
   refills: the record must repeat from the charge it ends with. No published
   store size changed. "No store is big enough" therefore means "no store can
   be refilled": a huge store would last forty years by running down. A year
   taken alone starts with a full store and is not asked to refill it.
2. **Optimiser precision (m-05).** The foresight runs accept a constraint missed
   by up to 0.0000001 GW. A hundred times tighter, the CCC 2050 backup under
   foresight is the same whole number of gigawatts.
3. **Weather is hourly (m-07).** The wind and sun files are hourly, and each
   half-hour between is the average of its neighbours. National wind never falls
   below about 1% of capacity. **Do not use Grid Sim for ramps, reserve, or how
   fast plant must respond.**
4. **The PyPSA comparison tests the sums, not the assumptions (m-08).** Both
   models read the same inputs. It is not an independent model. The
   independent check was run on 20 December 2026
   (`docs/notes/independent-check.md`): the Royal Society's store sizes are
   reproduced, most of NESO's and the Committee's yearly tables are not, and
   nothing published can test the 162 GW of backup. A test of its peak
   demand on NESO's own 2050 inputs missed too: 9% lower than NESO's in
   total, with far more vehicle charging at the peak and less heat.
5. **Two flaws in the 2024 record (m-11).** Gas prices change at midnight UTC,
   not at the 05:00 start of the gas day. Elexon's generation record has about
   20 faulty half-hours, nine of them showing no generation at all. Runs that
   repeat 2024's small "other" and pumped-storage series across forty years
   repeat those half-hours too.
6. **Emissions are unabated gas only (m-12).** Coal, biomass stacks, carbon
   capture and imported power are left out. The run output says so.
7. **The 9 August 2019 replay is a calibration, not a validation (second
   review, F-23).** The event file was fitted to the record, and the second
   review found two of its three gates cannot fail: the load-shedding relay
   sets the lowest frequency whatever the inertia, and the rate of change
   passes with every response service removed. The first arrest is at
   49.17 Hz after 14 seconds against 49.08 Hz after 26 seconds on the record,
   a known miss. With the net load-shedding relief on the record (350 MW,
   not the gross 931 MW used) the model sheds a second block, which did not
   happen. **The replay is no evidence for the response and damping model
   behind the pathway stability figures.**
