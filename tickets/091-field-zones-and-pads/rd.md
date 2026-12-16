# 091 - Layout `field`: zone outlines on `F&B.Cu`/`*.Cu` in the viewer; area ports in `results.pads`

- Status: in-progress
- Difficulty: easy (layer list, filter) plus one decision
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 084)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/091-field-zones-and-pads
- Merge into: dev
- Needs: none
- Related: 084 (findings F2, F3), 046
- Decision: [areas in their own list](../../decisions/closed/2026-12-16-091-areas-in-pads.md) (R2)
- Version impact: Y

## Goal

Two gaps of `crates/lohuwika-layout/src/field/mod.rs`, found in cleanup 084:

1. `viewer_data` looks up zone layers by single name; a zone with
   `(layers "F&B.Cu")` or `*.Cu` gets no outline in the viewer, while `dc`
   solves it on both layers.
2. `results.pads` also lists source and sink areas (`[[dc_source]] area`),
   with names like `in`. `docs/api/layout.md` describes `pads` as current
   "from the pad into the copper".

## Requirements

- R1: A zone on several copper layers (`F&B.Cu`, `*.Cu`) has its outline
  on every one of these layers in the viewer data.
- R2: `results.pads` holds pads only; areas go to a separate list
  `results.areas` with the same fields (decision Henry: see below).

## Edge cases and errors

- Zone on a layer the grid does not have: no outline, no error (as today for single layers).

## Affected areas

- `crates/lohuwika-layout/src/field/mod.rs`, `crates/lohuwika-layout/tests/field.rs`, `docs/api/layout.md`.

## Out of scope

- Viewer look, other result keys.

## Decisions and assumptions

- 2026-12-09: found by review in 084. Item 2 needs Henry's choice: (A) areas out of `pads` into `results.areas` (proposed), (B) keep areas in `pads` and fix the doc.
- 2026-12-16: Henry: A, areas in `results.areas`.
