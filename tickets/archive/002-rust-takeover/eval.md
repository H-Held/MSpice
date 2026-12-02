# 002 - Rust takeover - Eval

## Setup

`git fetch --all`. Use temporary worktrees.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `git merge-base --is-ancestor origin/dev origin/rust`, same for `origin/main`, before R3 | both exit 0 |
| C2 | R1 | negative | in a temporary clone, add a commit to `dev` after the merge and run the same check | exit 1, takeover stops |
| C3 | R2 | positive | Rust commands in [TESTING.md](../../../docs/TESTING.md), golden comparison, CI on `rust` | all exit 0, CI green |
| C4 | R2 | negative | temporary copy: change one golden value by more than its tolerance, run the comparison | comparison fails, names file and value |
| C5 | R3 | positive | `git log -1 --format=%P <merge commit on dev>` | two parents, second is the tested `rust` commit |
| C6 | R3 | negative | temporary bare repository: push an outdated `dev` | push rejected as non-fast-forward, remote unchanged |
| C7 | R4 | positive | compare Henry's written release with the next push to `main` after `49d1984` ([decision](../../../decisions/closed/2026-12-01-002-early-takeover.md)) | release is older than the push and names `main` |
| C8 | R4 | negative | before that release: `git rev-parse origin/main` | still `49d1984` |
| C9 | R5 | positive | `git diff --stat origin/rust origin/dev -- . ":(exclude)tickets" ":(exclude)decisions"`, same for `origin/main` | both empty |
| C10 | R5 | negative | `git merge-base --is-ancestor <old tip> <new tip>` for all three branches; `git tag` | all exit 0 (no force-push), no new tag |
| C11 | R6 | positive | `git grep -n "takes no new work" -- AGENTS.md docs/WORKFLOW.md docs/VERSIONING.md` | hit for `rust` in each file |
| C12 | R6 | negative | `git ls-remote --heads origin rust`; search `rd.md` files on `dev` outside the archive for `Base: rust` | `rust` still exists; only this ticket, if not archived yet |

## Required tests

- all

## Done when

- All checks and required tests pass. Henry released `main`.
