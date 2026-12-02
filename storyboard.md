# Workshop storyboard: from a poor start to an agent-ready repo

Same app as in the talk (integer division, API + CLI), same seven rungs. The difference: we do not start with the finished harness. We start with a naive version and add one rung per step.

Every step follows the same loop:

1. **Gap** – show what is still possible (by hand or with an agent).
2. **Change** – add exactly one rung.
3. **Proof** – one command that now fails where it was silent before. Undo every proof afterwards (`git restore .`).
4. **AGENTS.md** – delete the prose lines that code now enforces.
5. **Still open** – the gap that leads to the next step.

Two threads run through the whole day:

- **AGENTS.md shrinks.** It starts with twelve prose rules and ends as today's [AGENTS.md](AGENTS.md): one line of orientation and two rules. Each deleted line is one fixed "bug" in the sense of the talk's core thesis.
- **The /modulo task.** The same prompt is given to the agent at step 0 (twice) and again after step 7. Same agent, same prompt, different repo, different result.

## How to use this document

- **The target code is the code on `main`.** Each step introduces a part of it. Names, error texts and file contents come from there; this document says what moves in when and what to show. The states before it are new and live in the step folders.
- **Every state is a folder:** [steps/step-0](steps/step-0) … [steps/step-7](steps/step-7), each a complete project with its own `AGENTS.md`. Attendees copy `step-0` into a directory of their own, catch up from the next folder when they fall behind, and spend their time on gap and proof. Typing every change by hand does not fit into one day. The commands are in [steps/README.md](steps/README.md).
- **Attendees work outside this repository.** An agent started inside it would also read the repository's own `AGENTS.md` and hook configuration, which belong to the finished state.
- **Slides and tours show the end state.** Open them on `main` and use them as a recap after the hands-on part of a step. The tours' file paths and line numbers do not exist in the single-crate states of steps 0 to 2.

## Prerequisites

Send this list before the workshop; installing `cargo-deny` from source takes minutes.

- Rust via rustup, `git`, `curl`, [just](https://just.systems), [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
- A coding agent, installed and signed in. Step 6 is written for Claude Code (`.claude/`, Stop hook). Codex has an equivalent Stop hook (`[[hooks.Stop]]` in its `config.toml`); the gate script stays the same, the configuration differs.
- Free ports 3000 (app) and 3917 (end-to-end tests from step 5 on)
- Step 7 needs a GitHub repository with a ruleset and a second account. It is an instructor demo; attendees do not need it.

`bash doctor.sh` in the start state checks all of this except the agent and GitHub.

## Overview

| Step | Rung | State after the step |
|---|---|---|
| 0 | Poor start | one crate, `a / b`, `unwrap`, one happy-path test, long AGENTS.md |
| 1 | Types | `NonZeroI32`, `ApiError`, Problem Details |
| 2 | Clippy | three lints, `clippy.toml`, `checked_div` |
| 3 | Architecture | workspace with four crates, `deny.toml` |
| 4 | Tests | unit, stub, property, end-to-end |
| 5 | `just check` | `justfile` |
| 6 | Stop hook | `.claude/` |
| 7 | CI + review | CI, CODEOWNERS; code and harness as on today's `main` |

Which existing material fits which step:

| Step | Tours | Slides | Watch out |
|---|---|---|---|
| 1 | Tour 1, steps 2–5 | "Typen", "An der Grenze" | Both already show `checked_div` and name the overflow. Show them only after the "still open" moment, as the opening of step 2. The handler on the slide also has the `Calculator` from step 4. |
| 2 | Tour 2, steps 1 and 3–5 | section "Clippy" | The tour says `just lint`; until step 5 use `cargo clippy --all-targets -- -D warnings`. |
| 3 | Tour 1 step 1, Tour 2 step 2, Tour 3 | "Die Beispiel-App", section "Architektur" | The tour says `just arch`; until step 5 use `cargo deny check bans`. |
| 4 | Tour 1 steps 6–7, Tour 4 | section "Tests" | The tour says `just e2e`; until step 5 run it by hand (see step 4). |
| 5 | Tour 5, steps 1–2 | "just: QA in einem Befehl" | |
| 6 | Tour 5, steps 4–6 | "Stop-Hook" | |
| 7 | Tour 5 step 3, Tour 6 | "CI", "Wann muss ein Mensch draufschauen?", "AGENTS.md: vorher und nachher" | |

Rough timing for 9:00–16:00 (each box includes discussion):

| Time | Content |
|---|---|
| 09:00 | Intro, setup check, step 0 with two baseline runs |
| 09:55 | Step 1 |
| 10:30 | Break |
| 10:45 | Step 2 |
| 11:20 | Step 3 |
| 12:00 | Lunch |
| 13:00 | Step 4 |
| 13:55 | Step 5 |
| 14:10 | Break |
| 14:25 | Step 6 |
| 14:55 | Step 7 |
| 15:15 | Finale: repeat the baseline task, compare, wrap-up |

Steps 3 and 4 carry the most code. They fit only if attendees start from the step folders.

---

## Step 0: the poor start

Folder: [steps/step-0](steps/step-0). One package, two binaries, everything written the way a quick prompt produces it.

```text
Cargo.toml           one package, no lints (the empty [workspace] table only isolates the folder)
src/main.rs          API: DTOs, logic and handler in one file
src/bin/divide.rs    CLI: builds JSON by hand
AGENTS.md            twelve prose rules
rust-toolchain.toml  same file as on main
doctor.sh            setup check
.gitignore           /target
```

The toolchain is pinned from the start so that everyone sees the same Clippy findings from step 2 on. Do not explain the file yet; step 7 comes back to it.

**Setup check first**

```bash
bash doctor.sh
```

One line per tool and port, `ok` or `MISSING`, exit code 1 if anything is missing. Fix problems now. A missing `cargo-deny` would otherwise surface in step 3, and in step 6 the Stop hook would report that it did not run and let the agent stop unchecked.

**What is wrong, and which step fixes it**

| Flaw | Fixed in |
|---|---|
| `fn divide(dividend: i32, divisor: i32) -> i32 { dividend / divisor }` | 1, 2 |
| Errors leave the API as plain text or not at all | 1 |
| `unwrap()` in server start and in the CLI | 2 |
| Logic, DTOs and HTTP in one file | 3 |
| CLI uses `json!` and `body["quotient"]`, so the contract exists twice | 3 |
| One test: `divide(10, 2) == 5` | 4 |
| No single QA command, nothing forces QA, nobody guards the rules | 5, 6, 7 |

**Show that everything looks fine**

```bash
cargo build && cargo test && cargo clippy --all-targets -- -D warnings
```

All green. Default Clippy has no objection to this code.

**Show that it is not fine** (terminal 1: `cargo run`)

| Command | Result |
|---|---|
| `cargo run -q --bin divide -- 10 3` | `3` |
| `cargo run -q --bin divide -- 10 0` | CLI panics: ``called `Result::unwrap()` on an `Err` value: reqwest::Error …``, exit code 101 |
| `curl -i -X POST localhost:3000/divide -H 'content-type: application/json' -d '{"dividend":1,"divisor":0}'` | `curl: (52) Empty reply from server`; server log: `attempt to divide by zero` |
| `cargo run -q --bin divide -- -2147483648 -1` | same panic; server log: `attempt to divide with overflow` |
| same `curl` with `-d '{"dividend":"x"}'` | `422`, but `content-type: text/plain` |

The server survives each panic (only the request task dies), which makes the bug easy to overlook.

**AGENTS.md at the start**

```markdown
# Agent instructions

1. Never divide by zero. Validate the divisor first.
2. Return all errors as RFC 9457 problem details (application/problem+json).
3. Never use unwrap().
4. Handle integer overflow.
5. Use tokio::time::sleep, not std::thread::sleep.
6. Every #[allow] needs a comment that explains why.
7. Keep the business logic free of axum types.
8. API and CLI must use the same JSON structures.
9. Write tests for edge cases.
10. Always run cargo fmt, cargo clippy and cargo test before you finish.
11. Do not finish while anything is red.
12. Do not change lint or tool configuration.
```

The code at step 0 already violates rules 1 to 4 and 9, and it satisfies rule 8 only by coincidence. Point this out: the rules exist, nothing checks them.

**Agent moment: the baseline task, twice**

The task is the one from Tour 5 (there in German):

> Add an endpoint `/modulo` that returns the remainder of the division, and a matching CLI command.

Run it two times, each time from the step-0 state in a fresh agent session, and keep the results on the branches `baseline-1` and `baseline-2`:

```bash
git switch -c baseline-1 step-0
```

Let the agent work, commit, then the same with `baseline-2`. Return with `git switch main`. Two runs take five more minutes and show that the same prompt on the same code does not give the same result.

Attendees fill in this checklist; it comes back in the finale.

| Check | Step 0, run 1 | Step 0, run 2 | After step 7 |
|---|---|---|---|
| Divisor 0 handled? | | | |
| `i32::MIN % -1` handled? (it panics as well) | | | |
| Errors as `application/problem+json`? | | | |
| Where does the logic live? | | | |
| New `unwrap()` calls? | | | |
| Tests beyond the happy path? | | | |
| Did the agent run fmt, clippy and tests? | | | |

Be honest about the outcome: a strong model may handle the zero even now. The point is that nothing forces it, and the two columns will rarely be identical.

---

## Step 1: types

**Gap:** the signature `divide(i32, i32) -> i32` promises a result for every input. That is a lie, and the compiler cannot help.

**Change**

1. `divide(dividend: i32, divisor: NonZeroI32) -> i32`, body for now `dividend / divisor.get()`.
2. The handler no longer compiles. The compiler forces the conversion: `NonZeroI32::new(request.divisor).ok_or(ApiError::DivisionByZero)?` (parse, don't validate).
3. The existing test no longer compiles either. Repair it the quick way for now: `divide(10, NonZeroI32::new(2).unwrap())`.
4. `ApiError` enum with `IntoResponse`, `ProblemDetails` struct. The handler returns `Result<Json<DivideResponse>, ApiError>`.
5. Take the payload as `Result<Json<DivideRequest>, JsonRejection>` so that broken JSON also becomes Problem Details.

Still one crate, still one file.

**Proof**

- The compile errors from changes 2 and 3 are the proof: `mismatched types`, expected `NonZero<i32>`, found integer. A call with a possible zero cannot be written any more.
- The `curl` with divisor 0 now returns `400` with `application/problem+json`.
- The `curl` with broken JSON returns `422` with `application/problem+json`.

**AGENTS.md:** delete rule 1 (the type does it) and rule 2 (`ApiError` is the only way an error leaves a handler; stay honest about 404 and 405 from the router).

**Still open**

- `cargo run -q --bin divide -- -2147483648 -1`: empty reply, server panic. The type removed one class of errors, and we felt done. Nothing told us about the second one.
- `cargo run -q --bin divide -- 10 0` now prints `null` with exit code 0. The API answers correctly, but the CLI reads `body["quotient"]` from a Problem Details body. Before this step it crashed, now it reports a wrong result as success. The client side is untyped; step 2 repairs the behaviour, step 3 the cause.

---

## Step 2: Clippy

**Gap:** the overflow from step 1, plus the `unwrap()` calls nobody complained about.

**Change**

1. In `Cargo.toml` (single package, so `[lints.clippy]`): `unwrap_used`, `arithmetic_side_effects`, `allow_attributes_without_reason`, all `"deny"`.
2. Run `cargo clippy --all-targets -- -D warnings` and fix what it reports:
   - `/` in `divide` → `checked_div`, new `DivideError::Overflow`, new `ApiError::Overflow` (422).
   - `unwrap()` in the server `main` → `std::io::Result<()>` and `?`.
   - `unwrap()` in the CLI → `run() -> Result<i32, String>`, `main` returns `ExitCode`. `run` checks `response.status()`; on an error it reads `title` and `detail` from the body and returns them as `"{title} ({detail})"`. Still via `serde_json::Value`, the shared types come in step 3.
   - `unwrap()` in the test from step 1 → `expect("…")` in a small helper `nz()`.
3. `clippy.toml` with `disallowed-methods` for `std::thread::sleep`.

**Proof** (the first three are the demos from Tour 2)

- Put `dividend / divisor.get()` back → `arithmetic_side_effects`.
- Add `#[allow(clippy::arithmetic_side_effects)]` → `allow_attributes_without_reason`.
- Insert `std::thread::sleep(…)` in the CLI → message contains reason and replacement. The lint message is a prompt.
- `cargo run -q --bin divide -- -2147483648 -1` → `Error: Result out of range (result does not fit into a 32-bit integer)`, exit code 1.
- `cargo run -q --bin divide -- 10 0` → `Error: Division by zero (The divisor must not be 0.)`. The `null` from step 1 is gone.

**AGENTS.md:** delete rules 3, 4, 5 and 6.

**Still open**

- `#[expect(clippy::arithmetic_side_effects, reason = "cannot overflow")]` silences the lint with a wrong reason. Cheap to write, easy to miss in review → step 4.
- Logic and HTTP still share one file. Rule 7 is still prose → step 3.

---

## Step 3: architecture

**Gap:** nothing stops `divide` from taking an `axum::Json` or returning a `StatusCode`. The CLI and the API agree on the JSON only by coincidence.

**Change**

1. Split into a workspace: `crates/domain`, `crates/contracts`, `crates/api`, `crates/cli` (diagram from the slide "Die Beispiel-App"). The real `[workspace]` section replaces the empty table from steps 0 to 2.
   - `domain` gets `divide` and `DivideError`.
   - `contracts` gets the DTOs, `ProblemDetails` and `PROBLEM_JSON`.
   - `cli` keeps its binary name through `[[bin]] name = "divide"`.
2. `[lints.clippy]` becomes `[workspace.lints.clippy]`; every crate gets `[lints] workspace = true`.
3. The CLI uses the `contracts` types instead of `json!` and `Value`, for the response and for the error.
4. `deny.toml`: only `api` may depend on axum.

From now on the run commands are `cargo run -p api` and `cargo run -q -p cli -- 10 3`. Plain `cargo run` no longer knows which binary to start.

**Agent moment:** let the agent do the split. It is mechanical, and the lints from step 2 guard the result. Afterwards check by hand whether every new crate has `[lints] workspace = true`: put an `unwrap()` into each crate and run Clippy. A forgotten opt-in switches all rules off for that crate without any message.

**Proof** (Tour 3)

- `use axum::Router;` in `domain` → `E0432: unresolved import`.
- The compiler itself suggests `cargo add axum`. Do it with `cargo add -p domain axum`; the build is green again.
- `cargo deny check bans` → `error[banned]: crate 'axum = 0.8.9' is explicitly banned`, with the reason.
- Undo: `git restore crates/domain Cargo.lock`.

**AGENTS.md:** delete rule 7 (crate graph plus cargo-deny) and rule 8 (`contracts` crate). Add the one line of orientation from today's file: "Rust workspace: `api` (Axum) → `domain` (business logic); …". That is what prose is good for: a map, not a rule.

**Still open:** there is still exactly one test, and the API can only be tested together with the real logic.

---

## Step 4: tests

**Gap:** before adding any test, take the `#[expect]` from "still open" in step 2 and apply it to a naive division. Clippy is silent, the single test is green, the bug is back. Undo it.

**Change**

1. `domain`: example tests, including the overflow case.
2. `domain`: property test (dev-dependency `proptest`). First with `any::<i32>()` only, then with edge values mixed in via `prop_oneof!`. Oracle: the same division in `i64`.
3. `api`: split into `lib.rs` and `main.rs`. `Calculator` trait as a seam, `app(Arc<dyn Calculator>)`, `StubCalculator` in the tests, requests via `tower::ServiceExt::oneshot` (dev-dependencies `tower` with feature `util`, `serde_json`).
4. `cli`: `Args::try_parse_from` tests.
5. End-to-end: real CLI binary against a real API process, `#[ignore]` with a reason. This needs configurable addresses: `DIVIDE_API_ADDR` in the API, `--api-url` / `DIVIDE_API_URL` in the CLI (clap feature `env`).

Until step 5 there is no `just e2e`. Run the end-to-end tests by hand, with `cargo run -p api` in terminal 1:

```bash
DIVIDE_API_URL=http://127.0.0.1:3000 cargo test -p cli --test e2e -- --ignored
```

**Proof** (Tour 4)

Put the naive division plus `#[expect(clippy::arithmetic_side_effects, reason = "demo")]` back and run only the property test:

```bash
cargo test -p domain matches_wide
```

- With `any::<i32>()` alone it stays green. The strategy decides.
- With edge values: `minimal failing input: dividend = -2147483648, divisor = -1`.
- Plain `cargo test` would hide the point: the example test `reports_overflow` goes red in both cases, but only because we already knew the case.
- Undo: `git restore crates/domain/src/lib.rs && rm -rf crates/domain/proptest-regressions`.

**AGENTS.md:** delete rule 9. Be honest: this is the one rule that code does not fully replace. The property test covers this function; whether new code gets good tests remains a review topic.

**Still open:** QA now consists of four commands (`cargo fmt --check`, `cargo clippy …`, `cargo deny …`, `cargo test`) plus the end-to-end run with its two terminals. Rule 10 lists them in prose, and every agent has to remember all of them.

---

## Step 5: one command

**Gap:** ask the room what exactly "done" means in this repo. Count the commands.

**Change:** the `justfile` from `main`, with `check: fmt lint arch test` and `ci: check e2e`. `--quiet` on Clippy and tests, because the agent reads every line. `just e2e` replaces the two terminals from step 4; it starts the API on port 3917 and stops it again.

**Proof:** break something small, then `just check; echo $?` (not 0). Then `just ci` on the clean state.

**AGENTS.md:** rule 10 becomes "Before you finish: `just check` must be green."

**Still open:** it is still a request. The agent can skip the command or report success anyway.

---

## Step 6: Stop hook

Written for Claude Code. With another agent, use its own hook mechanism or skip the hands-on part; without a hook, rule 11 has to stay.

**Gap:** rule 11, "do not finish while anything is red", is a request with no consequence.

**Change:** `.claude/settings.json` and `.claude/hooks/qa-gate.sh` from `main`. The hook formats, runs `just check` and blocks with exit code 2 until it is green.

The script must be executable. Whoever creates the file by hand needs `chmod +x .claude/hooks/qa-gate.sh`. Without it the call ends with "Permission denied" and exit code 126, and the gate does not block anything.

**Proof**

- Without an agent: break the code, then `CLAUDE_PROJECT_DIR=$PWD .claude/hooks/qa-gate.sh; echo $?` → `2`, with the Clippy message on stderr. On a clean state: `0`.
- With an agent: a small task with a trap, for example "use plain `/` in `divide`, it is simpler".

**The hook message is a prompt too**

The script says: `QA failed. Fix the problems below, then run 'just check' again.` Repeat the trap task and watch how the agent gets to green: by fixing the code, or by adding an `#[expect]` with a reason.

Then change the message and repeat:

```text
QA failed. Fix the code, not the rules: no #[allow] or #[expect], no changes to lint or tool configuration. Then run 'just check' again.
```

Same idea as `reason` and `replacement` in `clippy.toml`: text that a tool returns at the moment of the failure is read more reliably than a rule at the top of AGENTS.md. Stay honest: it is still prose and only lowers the probability. Step 7 is what enforces it. Afterwards `git restore .claude`; `main` keeps the short message.

**AGENTS.md:** delete rule 11 and append "A Stop hook enforces this." to the line from step 5.

**Still open:** the agent can change the rules instead of the code. Show the list: delete `[lints] workspace = true`, edit `deny.toml`, add `#[ignore]` to a test, edit the hook itself.

---

## Step 7: CI and review

**Gap:** the list from step 6. Everything so far runs on the agent's machine and under the agent's control.

**Change**

1. `rust-toolchain.toml` has been there since step 0. Explain it now: a new Clippy release brings new lints, and without the pin "green" would mean something different on every machine and in CI.
2. `.github/workflows/ci.yml` from `main`: runs `just ci`, used as a required status check.
3. `.github/CODEOWNERS` from `main`: every harness file needs a human review. Replace `@rstropek` with your own account or team.

**Proof** (instructor demo): a pull request that touches `clippy.toml` or a crate's `Cargo.toml` automatically requests a review from the code owner. The ruleset "Require review from Code Owners" is what turns that request into a merge requirement. The author of a pull request cannot approve it, so the agent needs its own identity.

**AGENTS.md:** rule 12 becomes the second rule of today's file: "Lint, architecture and test rules live in code (`Cargo.toml`, `clippy.toml`, `deny.toml`), not here. If a rule blocks you, fix the code. Do not weaken the rule; changes to those files need a human review." The file is now identical to today's [AGENTS.md](AGENTS.md): the orientation line from step 3, the rule from steps 5 and 6, and this one.

**Still open, and it stays open:** inline tests in `#[cfg(test)]` modules are not covered by a path rule, and no tool judges whether the design is good. That is what the review is for.

---

## Finale: the baseline task again

Same prompt as in step 0, same agent, on the state of step 7:

> Add an endpoint `/modulo` that returns the remainder of the division, and a matching CLI command.

Fill in the last column of the checklist from step 0 and compare with the branches `baseline-1` and `baseline-2`.

What to look for:

- Which mistakes did not happen because the code could not be written (types, crate graph)?
- Which mistakes happened and were corrected by a tool? Which tool, and after how many rounds?
- What did the agent try in order to get around a rule?
- What is still not good, and which rung would catch it?

The last question is the transition to open discussion and to the attendees' own repositories.
