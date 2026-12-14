# 104 - Summary

- Result: done. Interference source functions in the engine (`mains`, `eft`,
  `surge`, `esd`, `rfam`, `wifi`, `telegraph`), SPICE subcircuit library
  `library/spice/interference.lib` (R1 to R4), reference tests
  `crates/lohuwika-cli/tests/interference.rs` (R5, 26 tests), example
  `examples/emc-immunity/` (R6), docs `docs/parts/interference.md` (R7),
  CHANGELOG (Y).
- Merged into: `dev`
- Version impact: Y
- Base commit: `cba8f8c`.

## Eval

| Check | Test |
|---|---|
| C1 | `mains_rms_and_frequency_into_1k` (plus `mains_us_configuration`) |
| C2 | `mains_dip_to_50_percent` |
| C3 | `mains_harmonics_above_100_percent_is_e1340` (E1341 cases in `invalid_interference_arguments_are_e1341`) |
| C4 | `smps_load_draws_peaky_current` |
| C5 | `dimmer_angle_0_is_resistive_and_90_is_not` |
| C6 | `eft_into_50_ohm_meets_iec_61000_4_4`, `eft_burst_structure_at_100_khz` |
| C7 | `surge_open_and_short_circuit_meet_iec_61000_4_5` (1.200/50.0 us, 8.00/20.0 us), `surge_line_earth_coupling_is_12_ohm` |
| C8 | `esd_level_2_into_2_ohm_meets_iec_61000_4_2` (14.8 A, 0.83 ns), `esd_scales_with_level` |
| C9 | `eft_level_outside_standard_gives_notice` |
| C10 | `conducted_rf_into_150_ohm` |
| C11 | `wifi_coupling_follows_duty`, `wifi_capacitive_coupling` |
| C12 | all tests of `interference.rs` |
| C13 | `surge_reference_test_detects_wrong_front` |
| C14, C15 | `emc_immunity_example_passes_and_fails_without_tvs` |
| C16 | `eft_with_coarse_max_step_is_reduced_with_notice` |
| C17, C18 | `interference_docs_links_are_valid`, `interference_docs_broken_link_is_named` |

All 26 tests run in under 2 s together (release), no time class.

## Decisions

- 2026-12-11: The engine cannot instantiate TOML library parts yet (LoHuWiKa#010
  open, 011 blocked). The runnable library parts are SPICE subcircuits
  `generic_*` in `library/spice/interference.lib` (one `.include`, one `X`
  line); the waveforms are native source functions of V and I elements.
  Reason: works and is tested today; TOML parts can map onto the same
  functions when 010/011 land. No TOML part files and no new `noise_source`
  types in format 0.1 here (untestable data plus a format change).
- 2026-12-11: E1340 is an import error of `lohuwika run` (libcheck has no such
  parts, see above). New E1341 (reserved range E1340 to E1349) covers all
  other invalid arguments of the interference functions.
- 2026-12-11: `<ref>` in messages is the element name as in all other import
  messages, lower case (`v1`, `v.x1.v1`); the eval writes `V1`. Notice text
  `<file>:<line>: notice: <ref>: level <v> V outside IEC 61000-4-<x> levels`
  (unit `V` added).
- 2026-12-11: Surge generator: own network (energy capacitor charged by a
  step, Rs1, Lr, Rm, Rs2) fitted by Nelder-Mead to front time, duration and
  the 2 Ohm ratio: 5.930 uF, 20.15 Ohm, 10.87 uH, 0.8141 Ohm, 26.15 Ohm. No
  values copied from a standard.
- 2026-12-11: EFT pulse: double exponential (3.291 ns, 55.61 ns) fitted to
  5 ns / 50 ns. ESD current: sum of two Heidler functions with the parameters
  published in the literature for the ideal contact current; the tests check
  peak, rise, 30 ns and 60 ns values.
- 2026-12-11: Time step: the engine limits the step to `rise / 5` on pulse
  fronts and coarser on tails, only near pulses (`Waveform::step_limit`), so a
  300 ms burst run stays fast. Notice when the `.tran` maximum step is above
  `rise / 5`. Other waveforms return no limit, so results of other circuits
  are unchanged.
- 2026-12-11: Conducted RF level = RMS EMF of the unmodulated carrier; C10
  reads "5 V carrier" as RMS. The RF source uses the step limit with a
  quarter period as rise time.
- 2026-12-11: Wi-Fi `duty` in % (0 to 100) as in the eval; envelope model
  with explicit `m`, `cm`, `i_ant`, `v_ant`.
- 2026-12-11: Odd loads are resistive equivalents driven by pulse or
  telegraph control sources. The SMPS has an RC input snubber (100 nF +
  47 Ohm); without it Newton failed when the bridge diodes turn off against
  the mains inductance.
- 2026-12-11: Example: "after 1 ms" read as surge at 1 ms, checks over 1 ms
  to 3 ms. Behavioural regulator with absolute maximum 40 V that fails for
  good above it; a reverse-polarity diode with 100 uF holds the regulator
  input when the line rings below 0 V (without it the output dipped even
  with the TVS diode).
- 2026-12-11: Standard references name the standard and the quantity
  (generator characteristics, test levels), no clause numbers (they differ
  between editions).
