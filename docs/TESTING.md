# Testing

Rules and time classes: [WORKFLOW.md](WORKFLOW.md#tests). Run commands from the
repository root.

## C++ (until R4)

```sh
cmake -S engine -B build/engine -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build/engine
cmake -S library/tools/libcheck -B build/libcheck -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build/libcheck
```

| Scope | Command |
|---|---|
| All, engine | `ctest --test-dir build/engine --output-on-failure` |
| All, libcheck | `ctest --test-dir build/libcheck --output-on-failure` |
| Fast, engine | `ctest --test-dir build/engine -LE "medium\|slow" --output-on-failure` |
| Fast, libcheck | `ctest --test-dir build/libcheck -LE "medium\|slow" --output-on-failure` |
| Library data | `build/libcheck/mspice-libcheck check --deny-warnings library/` |

In the table, `\|` is Markdown escaping. In the shell: `-LE "medium|slow"`.

All tests are `fast` on 2026-11-29: engine 43, libcheck 105. No labels needed.

## Rust (once a Cargo workspace exists)

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --release --locked
cargo deny check
```

Fast: `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow`

## Set a time class

- **CTest:** `set_tests_properties(<name> PROPERTIES LABELS medium)` or `slow`.
- **Rust:** put the test into a module `speed_medium` or `speed_slow`.
- Measure first: release build, median of 3 runs. Note the times in
  `PROGRESS.md`. A wrong class is test manipulation.
