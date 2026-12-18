# 163: formulas in the compiled code (R4), and where

- Ticket: 163
- Asked: 2026-12-18, DennisPockrandt
- Status: closed

## Question

R4 of 163 asks for simple formulas (`+ - * /`, `min`, `max`, `if`, `exp`, `ln`, `sqrt`,
`abs`) in the machine code of the compiled solver, with the same bits as the interpreter.
The compiled solver lives in `lohuwika-core`. It sees a formula only as two closures
(`Behaviour`, `BehaviourGrad`). The formula itself (tape, opcodes, derivative with `Dual<N>`)
lives in `lohuwika-spice`, which depends on `lohuwika-core`. So core cannot read a formula
today. May the tape move into `lohuwika-core` with a new public API for it, and may R4 become
its own ticket so 163 can close without it?

## Why it matters

- A new public type in `lohuwika-core` and a second way to add a B source: hard to take back
  (WORKFLOW: architecture across crates, public API).
- R4 is large: the machine code knows only sums, products and the reciprocal today. It needs
  compare and select, `sqrt`, and calls into `lohuwika-math` for `exp` and `ln`, plus the
  derivatives in the order of `Dual<N>`.
- Everything else of 163 is done and merged or on its way (R1 to R3, R5; see below).

## Options

| Option | Consequences |
|---|---|
| A: move `expr/tape.rs` and `eval.rs` (tape, opcodes, `evaluate`) from `lohuwika-spice` to `lohuwika-core`. New `Circuit::behavioural_current_tape` and `behavioural_voltage_tape`; the closure API stays. `lohuwika-spice` passes the tape. The compiled solver translates it | One formula type for both crates. New public API in core (MINOR). Spice keeps parser and tree |
| B: core defines its own small formula type (opcode list); spice translates its tape into it | Two formula types to keep in step. Core API as in A |
| C: no formulas in the machine code; R4 dropped | Formulas stay one by one in the interpreter (up to 55 % of a step in `filt_l3` and the timer circuits) |

Second part: **R4 in 163 or in a new ticket** (my proposal: new ticket, "Formulas in the
compiled code", needs this decision; 163 is archived with R4 moved there).

## Recommendation

A, in a new ticket. 163 closes with R1 to R3 and R5.

## State of 163 (2026-12-18)

- Merged on `dev`: op retries (part 1); settling switch, Early effect, LED strand, saturating
  inductor (parts 2 to 5). On `ticket/163-compiled-solver-all-parts--parts-2-5`, CI running:
  `method=euler`, breakpoints, gate driver (parts 6 to 8).
- Every new part within the R3 limit (worst 9.9e-7 of the limit) and 2.2 to 6.2 times faster
  (R5).
- Left as fallback with a note: `--fixed-step`, `method=gear` (R2: no hit in the
  repository); coupled saturating inductor (cannot be built today); `pin drivers` (2
  co-simulation examples; the ticket says "last, only if measured useful").

## Blocked

R4 of 163; archiving 163.

## Can continue

Everything else: merge of parts 6 to 8, the next tickets (167, 008, 175, 176).

## Answer

2026-12-18, Henry: option A, as own ticket. `expr/tape.rs` and `eval.rs` move from
`lohuwika-spice` to `lohuwika-core`; new `Circuit::behavioural_current_tape` and
`behavioural_voltage_tape`, closure API stays. R4 moves to a new ticket "Formulas in the
compiled code". 163 closes with R1 to R3 and R5.
