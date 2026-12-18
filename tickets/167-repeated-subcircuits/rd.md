# 167 - Equal subcircuits: plan once, calculate side by side

- Status: in-progress
- Difficulty: expert (graph work, generated code), measure first
- Task: ENG-20
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/167-repeated-subcircuits
- Merge into: dev
- Needs: 162: compiled solver on `dev`
- Related: 008, 018, 031, 163
- Decision: none
- Version impact: Z

## Goal

Large circuits often contain the same block many times: gates of an adder, filters of a bank,
phases of a converter, op-amps. Today every copy is planned and calculated alone.
Recognise equal blocks, plan one, calculate four copies at once with SIMD.

## Findings

Measured 2026-12-16 on a Ryzen 9 9900X3D, Windows 11, release build, against `dev`
`ee0ae70`. Suite: `scripts/bench/suite50` (25 short and 25 long netlists), on the
reference branch. Its second independent review is not finished: factors are
intermediate values, measure again before quoting them.

- Nothing recognises repeated structure today. Only equal device types are calculated side by side
  (`compiled/devices.rs`, lanes of four). The matrix part is scalar.
- The matrix part takes 20 to 40 % of a step, planning 0.4 to 11 ms, 0.38 s for 200 op-amp stages.
  Upper limit of the gain with 4 lanes: 1.2 to 1.4 times per step on fitting circuits, and
  shorter planning. So: measure first.
- Candidates in suite50: `cmos_l1` (adder), `filt_l1` and `filt_l3` (filter banks), `opamp_l1`, `smps_l1` (4 phases).
- The splitting of 008 (`split.rs` on `ticket/008-threads-in-one-run--reference`) already finds
  independent groups of statements. Two groups with the same shape are candidates for lanes.

### Suggested way

1. In `lu.rs`: eliminate the inner nodes of each `X` instance first, in the same order for every copy of
   the same subcircuit. Then the statement lists of the copies differ only in slot numbers.
2. Compare the lists after replacing slots by their first occurrence. Equal lists form a group.
3. Place the slots of four copies next to each other, emit packed SSE2 (2 lanes) or AVX2 (4 lanes) code.
   Order of additions inside a copy stays, so the bits equal the scalar code.

## Requirements

- R1: Study first: for all long circuits the share of statements in groups of at least 4 equal lists, and
  the cost of the forced order (operation count against today). Table in `SUMMARY.md`. If fewer than 5
  of 25 circuits can gain 1.15 times by operation count, the ticket ends here with the table.
- R2: Lanes for equal groups. Same bits for SSE2, AVX2 and table.
- R3: At least 1.15 times faster (solver time, median of 5) on 5 long circuits, none slower by more than 3 %.
- R4: Planning time for 200 equal op-amp stages at most half of today.

## Edge cases and errors

- Copies with different part values: same shape, different numbers. Still one group.
- A copy in another switch or pivot state: the normal residual check finds it, this step is solved alone.
- Circuit without repetition: code as today.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/compiled/`: `lu.rs`, `code.rs`, new module for groups.

## Out of scope

- Repetition in time: 018, 030, 031. Skipping copies whose inputs are equal or at rest (latency): changes
  results, needs its own decision.

## Decisions and assumptions

- 2026-12-17: limits of R1, R3, R4 (assumed). Nothing of this is tried yet.
- 2026-12-18: stop after R1, although 5 of 25 circuits pass the operation count rule: the
  matrix part is 13 to 23 % of the solve time, so even ideal lanes give at most 1.15 times
  (R3 asks 1.15 on 5 circuits; reachable on none for sure). Table in `SUMMARY.md` (assumed).
