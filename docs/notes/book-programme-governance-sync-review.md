# Review — book-programme governance-sync package (docs-only)

Reviewer adjudication, 2026-07-06. Package under review: uncommitted
docs-only changes to `docs/08-risks-and-decisions.md` (new D15 row + D10
promotion note), `docs/07-research-syllabus.md` (reframing blockquote),
`memory/project-state.md` (top block + V1/BETA SCOPE supersession header).
Source of truth: the book workspace
`/Users/rjl/Code/book-grid/book/` (docs 00–07,
verified on disk at HEAD 7a3e79c; adoption commit aa0f6cd verified to
exist). Unrelated in-flight engine changes in the same working tree
(grid-adequacy/*, grid-core/*, the uncommitted docs/03-domain-model.md
Stage 7 pathways schema note, untracked tests/scenarios/figures) are NOT
part of this package and are not adjudicated here — they must pass their
own package review.

## VERDICT: ACCEPT-WITH-CONDITIONS

Conditions 1, 2 and 4 are substantive; 3 and 5 are minor. Apply all five;
a delta re-check of the three package files closes the gate — no full
re-review needed.

## Findings

### (i) Fidelity to the book documents and Richard's rulings

1. **PASS — carried-forward list.** D15's "old beta items 1–5 (Stage 7
   remainder, banked multi-zone record, heating overlay, the manual)"
   correctly maps the old five-item beta list (project-state §V1/BETA:
   Stages 0–7, B6 two-zone, priced ladder/tier-2, heating overlay, the
   manual) onto book/03's four carried-forward items — old items 2 and 3
   are both done/banked and correctly merged into "banked multi-zone
   record" (book/03 item 2).
2. **PASS — promoted list (items 5–13).** Q13 (backcast gate vs Subsidy
   Clock 2024, D-note before code), D10 EV overlay (with the correct
   "FES EE demand at 2035+, not only Q12" rationale carried onto the D10
   row), D9 behavioural-heating variant, Q1 ELCC, Q7 nuclear availability,
   Q6 DSR, Q3 carbon sweep, the Plan scenario pack, the sandbox — each
   matches book/03 items 5–13 one for one.
3. **DEFECT — Q14 omitted.** book/03 item 14 promotes the Q14
   emergency-response corpus into v1 **conditional on D-B7** (open;
   claims-register ch. 25 GAP row). D15's promoted list drops it without
   noting the conditional. An enumerated scope list that silently omits a
   conditional item will be read as excluding it. → Condition 1.
4. **DEFECT (minor) — ADR-11 misquoted.** D15 renders ADR-11 in quotation
   marks as "engine and CLI before any UI; web app is deliverable two".
   The ADR's actual text (docs/02-architecture.md:112–117) is "Phase one
   deliverable is the library + CLI … The web UI (WASM, client-side, no
   server) is phase two with its own spec." An amendment proposal must
   quote the clause it proposes to amend verbatim. → Condition 3.
5. **PASS — demoted list.** D14 / D12 step-3 remainders / R7 / literal
   EU-27 Q12 match book/03's demotions exactly; the catch-all ("anything
   else no register row names") is covered by D15's definition pointer to
   the claims register.
6. **PASS — rulings.** D-B2 (class critique, current formulation as dated
   worked example = the Stage 7 pack 5aa2d22), D-B6 (sandbox inside the
   critical path per the competition-scan verdict), D-B8 (Audit fold-in,
   one-way firewall, NO engine scope) are all rendered faithfully to
   charter (00) §Decisions and book/03 §Audit.
7. **PASS — docs/07 blockquote.** Matches charter §Relationship ("the
   research syllabus reorients … to the book's figure-production
   programme") and the chapter map's module anchoring (M1→ch. 3/18,
   M6→ch. 4, M3→ch. 15, M5→ch. 20 etc.); correctly points the figure
   register at book/02; content below unchanged, as claimed.

### (ii) No silent drift

8. **PASS — ADR untouched.** `git diff docs/02-architecture.md` is empty.
   The ADR-11 change is framed as PROPOSAL in both docs/08 and
   project-state, satisfying CLAUDE.md ("note any proposed ADR amendment
   there rather than editing the ADR") and book/03's own instruction
   ("proposed in the grid-sim repo, per the no-silent-drift rule").
9. **RULING — docs/04-implementation-plan.md untouched is CORRECT for
   this package.** The book's Phase 1 work order (book/06:15–24) scopes
   the governance sync to docs/07 + docs/08 + project-state only.
   book/03:7–9 ("docs 04, 07, 08 get amended by a normal engine-session
   package") is satisfied for docs/04 during Phase 3, where each promoted
   item receives its D-note and then its work order ("the v1 scope doc is
   the work order", book/06:40). Amending docs/04 now would front-run the
   D-note-before-code discipline that D15 itself records. The obligation
   must not silently lapse, however. → Condition 4(a).

### (iii) Consistency with the committed record

10. **DEFECT — ratification status contradicts itself.** The
    project-state top block says book/03 "SUPERSEDES the V1/BETA SCOPE
    section below **once Richard ratifies**"; the §V1/BETA header
    (~line 1487) says "**SUPERSEDED 2026-07-06**" unconditionally; D15
    says "Resolved (Richard's direct ruling) … superseding". The book
    docs carry the same ambiguity (book/06 Phase 0 marked DONE while its
    gate reads "Richard ratifies the charter, chapter map, and v1 scope";
    book/03 "once ratified"). The grid-sim record must state one status
    at all three sites. → Condition 2.
11. **DEFECT (minor) — package self-description ≠ delivery.** The
    project-state NEXT block promises "docs/08 ADR-11 amendment proposal
    **+ D-B rows**", but the delivered docs/08 adds only D15 (D-B2/6/8
    covered inline — a defensible design; docs/08 is the engine's
    decision log and the D-B register lives in the charter). The block
    also describes the very package being delivered as "NEXT", which goes
    stale on landing. → Condition 4.
12. **PASS — committed record preserved.** D14 row untouched and stays
    NOT SCHEDULED (D15: "demoted … unchanged"); the manual stays gated on
    Richard's readability sign-off (both records); the Stage 7 remainder
    stays next in the engine queue, matching book/06 Phase 3's first
    item; DOCS-TRACK and D13 blocks explicitly remain current engine
    truth.
13. **Minor — stale commit pointer.** The block cites the book workspace
    as "committed aa0f6cd" (verified: the adoption commit), but the
    D-B2/D-B8 rulings the same block records landed in later commits
    (34e95ac, ef38f54, 7a3e79c). → Condition 5.

### (iv) Completeness

14. **Gap (minor) — claims-register maintenance duty unrecorded.**
    book/06 Phase 3 ("the claims register's STATUS column updates as each
    [package] lands") and §Cadence ("claims register reviewed at each
    session close — the single source of programme truth alongside
    grid-sim's project-state") impose a new standing per-session duty on
    engine work that appears nowhere in the grid-sim record. One line in
    the project-state block suffices. → Condition 4(b).
15. **Otherwise complete.** Beta-test retirement noted (superseded
    header); figure-register pointer in docs/07; D-B5/D-B7 open decisions
    recorded with their gates; the D-B8 no-engine-scope firewall recorded;
    the sandbox coordination rule (separate worktree/agent) lives in
    book/03/06 and is not needed in grid-sim until the sandbox track
    opens. Nothing else in book docs 00–07 changes grid-sim governance.

### (v) CLAUDE.md hard rules / docs/06 conventions

16. **PASS.** Docs-only package: no code, no schema, no dependency
    changes; no ADR edit; the amendment proposal is recorded in
    project-state as CLAUDE.md requires; project-state updated. TDD/data
    checklist items are N/A for a governance-sync package.

## Conditions

1. Add Q14 to D15's promoted list as a conditional entry: "Q14
   emergency-response corpus — conditional on D-B7 (open)" (book/03
   item 14; claims-register ch. 25 row).
2. Reconcile the ratification status: either record Richard's
   ratification of book/03 explicitly (a dated line in the project-state
   top block) and delete "once Richard ratifies", or soften the §V1/BETA
   SCOPE header and D15 to "supersession pending ratification". One
   status, stated identically at all three sites.
3. In D15, quote ADR-11 verbatim ("Phase one deliverable is the library +
   CLI … The web UI (WASM, client-side, no server) is phase two with its
   own spec") or remove the quotation marks from the paraphrase.
4. Correct the project-state NEXT block: mark this package delivered /
   pending review-close; remove or justify "+ D-B rows"; and add two
   lines — (a) docs/04-implementation-plan amendments arrive per promoted
   item with its D-note/work order in Phase 3 (pending, not lapsed), and
   (b) engine packages update the book claims-register STATUS column at
   package close (book/06 Phase 3 + cadence).
5. (Minor) Cite the book workspace state as aa0f6cd..7a3e79c (or HEAD at
   sync time): the D-B2/D-B8 rulings postdate the adoption commit.

## Gate

Apply conditions 1–5; reviewer delta-checks the three package files only,
then the package may commit. The unrelated in-flight engine changes in the
working tree commit separately under their own review.
