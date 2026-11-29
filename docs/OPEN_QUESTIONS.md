# Open questions and gaps

Things that are not decided, not specified or not verified yet, across all
MSpice repositories. Each item names who decides or which task closes it.
Remove an item when it is resolved and note the decision in the relevant
document. Ticket questions to Henry go to [decisions/](../decisions/README.md).

## Decided on 2026-11-29 (Henry)

| # | Decision | Still open |
|---|---|---|
| D1 | Fork name: `mspice-eda` | owner, remote (below) |
| D2 | Base: KiCad 10.0.8 | - |
| D3 | `mspice-kicad` in Rust | own repository, licence (below) |
| D5 | `egui`/`eframe` with `wgpu` | - |
| D6 | `mspice-emu/bridge` in Rust with a C ABI | - |

## Decisions for the maintainers

| # | Question | Proposal | Affects |
|---|---|---|---|
| D1 | Who owns `mspice-eda` (professor or H-Held), and which remote | fork of the GitHub mirror under the account that does most of the work; GitLab fork only for upstream merge requests | KICAD_FORK.md |
| D3 | Repository and licence of `mspice-kicad` (language decided: Rust) | own repository under the MSpice licence (protobuf with `prost`, transport with an `nng` binding, both permissively licensed) | INT-10 |
| D4 | Company prefix for library ids | `<company>_*` next to `generic_*` | library SPEC, VERSIONING |
| D7 | Default AI provider and model in the chat, cost limits per session | no default; user chooses; configurable token/cost limit with warning | KICAD_FORK.md section 9 |
| D8 | First release: when to tag v0.1.0 and what it contains | after RST-02 (validator in Rust) with the C++ engine still as reference | VERSIONING |
| D9 | Documentation hosting (GitHub Pages or only Markdown in the repository) | Markdown first, Pages once the API exists | - |
| D10 | Status of the old internal tickets (013 superseded, tickets in review) | close or mark superseded | internal repository |

## Specifications not written yet

| Gap | Closed by |
|---|---|
| Engine API (C ABI, JSON-RPC methods, error codes) | INT-14 |
| Co-simulation protocol | SIL-00 |
| Project sidecar file format `<project>.mspice.toml` (devices, probes, tests) | INT-09 |
| Event format of the activity stream (complete list of kinds and fields) | INT-11 |
| MCP tool definitions (names, arguments, results, permission level) | INT-10, INT-15 |
| Mapping of library parts to KiCad `Sim.*` symbol fields | INT-01 |
| Golden reference data set for the Rust migration (which circuits, which machine) | RST-03 |
| Thermal coupling between parts (LED and driver on one heat sink) | not planned yet; candidate for a new LIB/ENG task |
| Profiles shipped with the library (solar day, wind, drive cycle): source data must be under an open licence | LIB-08 |

## Not verified yet

| Item | How to verify |
|---|---|
| CI on GitHub (Linux GCC/Clang, Windows MSYS2/MSVC) | look at the Actions tab, fix failures |
| KLU build path | build with `-DMSPICE_USE_KLU=ON` on a machine with SuiteSparse |
| Values of all 24 library parts (all `draft`) | compare against cited datasheets, then raise `quality` |
| Whether KiCad would accept an upstream event-subscription API | ask on the KiCad developer list before writing the patch |
| Licence model (Apache-2.0 + Commons Clause) | lawyer or HTW legal office before the first release |
| Joint installer: may GPL parts and Commons Clause parts ship together | legal check before the first release |
| Rights in contributions: the DCO (`git commit -s`) transfers no rights to Henry and does not allow a later licence change. `AUTHORS` already names a second person. Is a contributor licence agreement (CLA) needed? Does HTW hold rights? | legal check before giving further write access |
| Name `mspice-eda` free? KiCad trademark rules (search on 2026-11-29 found no current rules) | clarify both before the first publication; replace program name and logos before the first installer |
| Trademark "MSpice" | direct search in DPMAregister, EUIPO eSearch, WIPO Global Brand Database |

## Repository settings to do on GitHub

Check what GitHub offers for these rules during setup.

- `main`: rule "Restrict updates", bypass only for Henry. Similar rule for
  version tags (`v*`).
- `main`, `dev`, `rust`: no force-push, no deletion. `dev`: **no** pull request
  requirement, because team AIs merge directly.
- Default branch `dev`, so new clones have the current tickets.
- Admin rights only for Henry. 2FA for everyone. Write access only for the team.
- Private vulnerability reporting on (SECURITY.md refers to it).
- DCO app installed.
- Invite Lucas Roy David (`Livadlol`) as collaborator.
- Create `mspice-emu` and `mspice-studio` on GitHub and push.
