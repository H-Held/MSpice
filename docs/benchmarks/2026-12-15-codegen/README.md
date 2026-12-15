# Codegen experiment, 2026-12-15

Question (ENG-20): does it pay to compile the whole net into one program?
Full report with charts (German): [report.html](report.html).

Ryzen 9 9900X3D, Windows 11, 12 analog circuits, same tolerances, minimum of 7 runs.
Times: solver only, geometric mean, generated program = 1.

| Program | Relative time |
|---|---|
| Generated program | 1 |
| Same plan as tables, no code per net | 1.6 |
| ngspice-47 | 9.8 |
| Engine (`lohuwika run`, dev `86fa9dd`) | 8.7 |

- **Main gain is the plan, not the compiler.** Tables alone: 5.3 times faster than the engine.
  Plan = fixed pivot order, exact derivatives, SIMD device loops, linear part computed once
  per step size.
- **Compile time:** 0.3 to 2.1 s. Solver time only, it pays from about 0.5 to 1.7 s of engine
  time (3 circuits measured). All 12 short runs are slower than the engine with compile time.
- **Engine:** factorisation and solve take 21 to 81 % of the time, over 30 % in 10 of 12 circuits
  (limit of ENG-20). ENG-07 and ENG-09 are still open.
- **Accuracy:** deviation from a tight reference run at most 0.09 % RMS for all programs.
- **Limits:** sizes and AVX are compiled in, also in the table variant. Linux not measured.

State: prototype only, not part of the engine, code not on this branch yet.
