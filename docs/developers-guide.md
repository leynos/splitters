# Splitters developer's guide

This guide is for maintainers and contributors working on the Splitters
codebase. It documents the target module architecture, the current
implementation baseline, the expected integration boundaries, and the local
build, test, and release workflow for day-to-day development.

## 1. Normative references and current state

The primary source of truth for behaviour and architecture remains
`docs/splitters-design.md`.[^1] The implementation sequence and expected
delivery phases remain defined in `docs/roadmap.md`.[^2] This guide explains
how contributors should translate those documents into maintainable Rust
modules and operational workflows.

The current repository state is intentionally early:

- `src/main.rs` is a thin binary entry point that parses arguments, reports the
  selected command's interim status, and maps it to an exit code.
- `src/lib.rs` exposes `cli`, whose `map`, `validate`, and `extract` commands
  are declared and documented but not implemented (roadmap item 1.1.1).
- The remaining architectural modules described below are target module
  boundaries that should be introduced incrementally as roadmap items land.

Contributors should therefore treat this guide as an implementation contract
for code that is about to be added, not as a claim that the full module graph
already exists in the current tree.

## 2. Architecture overview

Splitters should evolve into a library-first package with a thin command-line
interface (CLI) wrapper. The binary should remain responsible only for command
parsing, configuration resolution, process exit behaviour, and human-facing
terminal concerns. All repository operations, manifest handling, fragment
matching, and extraction logic should live in library modules so they can be
tested without spawning the binary.

For screen readers: The following flowchart shows the intended high-level
module boundaries. The CLI enters through orchestrating library modules,
manifest data flows into matching and validation, diff generation feeds
manifest creation, and extraction depends on both validation and manifest state.

```mermaid
flowchart LR
    CLI[cli] --> MANIFEST[manifest]
    CLI --> DIFF[diff]
    CLI --> MATCHING[matching]
    CLI --> VALIDATE[validate]
    CLI --> EXTRACT[extract]
    DIFF --> MANIFEST
    MANIFEST --> MATCHING
    MANIFEST --> VALIDATE
    MANIFEST --> EXTRACT
    MATCHING --> VALIDATE
    VALIDATE --> EXTRACT
```

_Figure 1: Intended module dependency flow for the Splitters library and binary
entry point._

The dependency rule is strict:

- `cli` may depend on all command-serving modules, but those modules must not
  depend on `cli`.
- `extract` may depend on `validate`, `matching`, and `manifest`, because it
  reruns validation and persists manifest lifecycle updates.
- `validate` may depend on `matching` and `manifest`, because it consumes
  rematched fragments and proposal records.
- `matching` may depend on `manifest` types and `diff`-produced fragment
  representations, but it must not depend on `validate` or `extract`.
- `diff` and `manifest` should remain reusable foundations that do not depend
  on higher-level command orchestration modules.

## 3. Module responsibilities

Table 1: Target module responsibilities.

| Module     | Primary responsibility                                                                                           | Key inputs                                                           | Key outputs                                                                              |
| ---------- | ---------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `cli`      | Resolve OrthoConfig-derived command configuration, map results to exit codes, route stdout and stderr            | Process arguments, environment, configuration files, library results | Structured command reports, exit status                                                  |
| `manifest` | Load, validate, persist, and evolve manifest data                                                                | Manifest directory, serialized TOML and JSON, proposal identifiers   | Typed manifest records, persistence side effects, schema diagnostics                     |
| `diff`     | Materialize the change universe and emit fragments                                                               | Git repository state, base ref, merge base                           | Fragment records, patch payloads, metadata mirrors                                       |
| `matching` | Rematch stored fragments against live repository state                                                           | Manifest fragment records, current diff state                        | Unique rematch results or stale and ambiguous-match errors                               |
| `validate` | Prove replayability and subtraction safety in isolated worktrees                                                 | Rematched fragments, proposal selection, optional check command      | Validation report, candidate and residual proof outcomes                                 |
| `extract`  | Create the extracted branch, subtract the validated patch set, update manifest lifecycle, and optionally publish | Validated proposal, target branch details, publish flag              | Extraction report, branch mutations, manifest updates, optional pull request side effect |

### 3.1. `cli`

`cli` should remain a translation layer. It should define the root parser as a
plain `clap` type that selects a subcommand, and each command as a
`clap`-derived argument struct that also derives `ortho_config::OrthoConfig`,
so command-line parsing, configuration-file keys, environment variables, and
defaults come from one declaration.[^3] It converts the resolved configuration
into typed command requests and maps domain results into the documented process
exit codes.

The module tree introduced by roadmap item 1.1.1 is:

| Path                      | Responsibility                                                         |
| ------------------------- | ---------------------------------------------------------------------- |
| `src/cli/mod.rs`          | `Cli`, `Commands`, `Invocation`, `localized_command`, `try_parse_from` |
| `src/cli/args/`           | One argument struct per command, with shared re-exports                |
| `src/cli/localization.rs` | The embedded catalogue and `help_localizer`                            |
| `src/cli/dispatch.rs`     | Command naming, the interim outcome, and its diagnostic                |

`localized_command` is the only constructor of the command tree used for
parsing or help. It applies `LocalizeCmd::with_base("splitters.cli")` and a
fixed help width of 100 columns to the root and every subcommand, so
localization and layout are never skipped.

A subcommand's localization base is the root base plus its command name
(`splitters.cli.map`), which makes the identifier the localizer looks up equal
to the identifier the OrthoConfig derive generates. `LocalizeCmd` falls back to
clap's text when an identifier is missing, so the catalogue tests, not review,
prove the agreement.

Implementation guidance:

- Keep stdout machine-readable. Structured JSON reports belong on stdout, while
  progress and advisory text belong on stderr.
- Convert library errors into explicit exit code categories rather than
  printing raw debug output.
- Declare each option once on the OrthoConfig-derived type. Do not add a
  parallel configuration parser, and do not read environment variables by
  hand.[^3]
- Never call `OrthoConfig::load()` on an argument struct. That generated loader
  reads un-namespaced keys such as `SPLITTERS_BASE` and would become a second
  configuration surface; configuration discovery and `load_and_merge*` belong
  to roadmap item 1.1.4.
- Avoid placing repository logic, manifest parsing, or worktree mutation in the
  CLI layer.

#### Add an option in four steps

1. Add the typed field to the command's argument struct, with an
   `#[arg(...)]` declaration and a `///` comment that states the Rust semantics.
2. Run the catalogue test: it names the generated help identifier that is
   missing.
3. Add that identifier, and its en-GB text, to
   `locales/en-GB/messages.ftl`.
4. Review the surface snapshot and the users'-guide example the change
   affects, and update both deliberately.

The catalogue is the only owner of user-facing help text. Rust doc comments
describe semantics for developers and must not restate help text; the catalogue
is always loaded, so doc-comment help is never rendered.

### 3.2. `manifest`

`manifest` should own the public workflow contract on disk. It should define
schema types, version handling, proposal graph validation, and persistence
operations for `manifest.toml` plus fragment metadata mirrors.

Implementation guidance:

- Treat manifest `version` as a strict compatibility boundary.
- Keep serialization rules centralized so version upgrades do not leak across
  unrelated modules.
- Expose typed identifiers for fragments and proposals rather than passing raw
  strings throughout the codebase.

### 3.3. `diff`

`diff` should inspect the repository change universe defined by
`merge-base(base, HEAD)..HEAD` and convert it into stable fragment records plus
patch payloads.

Implementation guidance:

- Keep Git traversal and fragment construction deterministic.
- Separate textual hunks from file-level fragments such as pure renames,
  binary changes, and mode-only deltas.
- Prefer small helper functions for fragment classification rather than one
  monolithic diff walker.

### 3.4. `matching`

`matching` should resolve stored manifest fragments against the current
repository state. It is the layer that makes rebased or amended history either
recoverable or explicitly invalid.

Implementation guidance:

- Keep the rematch order stable: blob identifiers first, fingerprints second,
  path plus anchor context last.
- Reject ambiguous matches rather than guessing.
- Return diagnostics that let `validate` explain whether failure came from
  staleness, ambiguity, or repository-state drift.

### 3.5. `validate`

`validate` should be the safety barrier for all mutating commands. It should
create isolated candidate and residual worktrees, apply the selected fragments
forward and in reverse, and optionally run policy hooks through `--check`.

Implementation guidance:

- Keep worktree lifecycle management inside this module or in tightly scoped
  helper types that it owns.
- Treat `--check` failures as validation rejections and subprocess setup
  failures as operational errors.
- Preserve enough structured detail in the validation report for both human and
  agent callers to act on the result.

### 3.6. `extract`

`extract` should be the only module that mutates long-lived branch state. It
should rerun validation, materialize the candidate branch, subtract the exact
validated patch set from the current branch, update the manifest lifecycle, and
optionally publish through `gh`.

Implementation guidance:

- Reuse validated results rather than recomputing proposal contents from
  scratch during subtraction.
- Keep local repository mutation ordered and explicit so reflog-based recovery
  remains understandable.
- Treat remote publication as a post-extraction side effect rather than part of
  the local transaction boundary.

## 4. Integration points and hand-offs

The modules above are intentionally narrow, but their hand-offs must still be
clear and typed. The most important integration points are:

- `cli` to `manifest`: command entry loads manifest state and checks proposal
  identifiers before calling deeper logic.
- `diff` to `manifest`: `map` produces fragment and proposal-ready records that
  the manifest layer persists.
- `manifest` to `matching`: rematching consumes stored fragment records and
  current repository state.
- `matching` to `validate`: validation should operate on rematch results rather
  than raw manifest fragments so stale-state handling is centralized.
- `validate` to `extract`: extraction should consume the same proof inputs that
  passed validation, not reconstruct a different patch set later.

For screen readers: The following sequence diagram shows the preferred
maintainer workflow for implementing one command change. Work begins by
updating the normative design or roadmap if the contract changes, then code
lands in the library modules, the CLI adapts to the new types, and the
maintainer runs the repository gate stack before committing.

```mermaid
sequenceDiagram
    actor Maintainer
    participant Design as design and roadmap docs
    participant Lib as library modules
    participant CLI as cli layer
    participant Gates as make targets
    participant Git as git commit and push

    Maintainer->>Design: confirm behavioural contract
    Design-->>Maintainer: module and workflow expectations
    Maintainer->>Lib: implement or refactor module logic
    Lib-->>Maintainer: typed APIs and tests
    Maintainer->>CLI: wire command handling to library APIs
    CLI-->>Maintainer: structured stdout and exit-code mapping
    Maintainer->>Gates: run check-fmt, lint, test, markdownlint, nixie
    Gates-->>Maintainer: clean gate evidence
    Maintainer->>Git: commit and push focused change
```

_Figure 2: Preferred contributor workflow from design confirmation through gate
verification and publication._

## 5. Implementation workflow

Contributors should introduce the planned modules incrementally rather than
landing a single large refactor. The practical order already exists in
`docs/roadmap.md`[^2] and should remain the default implementation path:

1. Establish the `cli` surface and exit-code mapping.
2. Introduce `manifest` schema types and proposal validation.
3. Add `diff` fragment construction and persistence.
4. Add `matching` rematch logic for stale-history handling.
5. Add `validate` worktree proof execution and `--check` policy hooks.
6. Add `extract` branch materialization, subtraction, and optional
   publication.

When a change alters the behavioural contract, the contributor should update
`docs/splitters-design.md`[^1] first or in the same patch set. When a change
alters delivery sequencing or validation scope, the contributor should update
`docs/roadmap.md`[^2] in the same patch set.

## 6. Build, test, and lint procedure

The repository uses `make` targets as the supported maintainer interface.
Contributors should prefer these targets over raw Cargo commands unless a
focused debugging session requires lower-level invocation.

Table 2: Maintainer command surface.

| Command             | Purpose                                                            |
| ------------------- | ------------------------------------------------------------------ |
| `make check-fmt`    | Verify Rust formatting without modifying files                     |
| `make lint`         | Run Rustdoc, Clippy, and Whitaker; fail if Whitaker is unavailable |
| `make test`         | Run the configured test runner and documentation tests             |
| `make all`          | Replay the main Rust gate stack: format check, lint, and test      |
| `make fmt`          | Apply Rust and Markdown formatting                                 |
| `make markdownlint` | Lint Markdown files                                                |
| `make nixie`        | Validate Mermaid diagrams                                          |
| `make build`        | Build the debug binary                                             |
| `make release`      | Build the release binary                                           |

The expected maintainer gate order for documentation and code changes in this
repository is:

1. `make fmt` when formatting fixes are needed.
2. `make markdownlint` for documentation changes.
3. `make nixie` when Mermaid diagrams are added or changed.
4. `make check-fmt`
5. `make lint` (see [Process-wide state in tests](#process-wide-state-in-tests))
6. `make test`

### The `cli` integration target

Integration tests for the executable live under `tests/cli/` and run as one
`cli` target. Every child process starts through the `splitters_cmd` fixture in
`tests/cli/support/mod.rs`, which clears the child environment, keeps only
`PATH` and coverage variables, points `HOME` and `XDG_CONFIG_HOME` at a
temporary sandbox, and sets `GIT_CEILING_DIRECTORIES` above it. The fixture is
the only way tests start the binary, so the environment and sandbox rules
cannot be forgotten.

`tests/cli/support/doc_examples/mod.rs` is the shared tested-example loader for
user-facing Markdown. It extracts fences marked with
`<!-- tested-example: <identifier> -->` and rejects an unmarked fence, an
unterminated fence, a missing identifier, and a duplicate identifier.
`tests/cli/guide_examples.rs` runs each users'-guide example and compares its
output with the fence. To update an example, change the binary or catalogue, run
`make test`, copy the reviewed output into the guide's fence, and rerun the
gate; never paste output without reviewing it.

The loader's fence grammar also has a property suite in
`tests/cli/support/doc_examples/properties.rs`. `proptest` samples delimiter
character and length, opening and closing indentation, closing-fence length,
trailing blanks, and body content, and asserts the rules the example tests pin
one point at a time: a shorter closer never closes, four or more spaces never
open a block, a marked block loads its identifier and indentation-stripped
body, a shorter run inside the body is content, an unmarked fence is rejected,
and `command_and_output` succeeds exactly at the shell prompt. The example
tests stay as the readable specification.

`tests/cli/compile_time.rs` runs the `trybuild` fixtures under `tests/cli/ui/`:
`pass/declarations.rs` mirrors the accepted `MapArgs`, `ValidateArgs`, and
`ExtractArgs` declarations, and `fail/duplicate_identifier.rs` gives two fields
one explicit clap argument identifier that `ortho_config` rejects. The
`.stderr` expectation is scoped to `ortho_config` 0.12.0 and `trybuild`
1.0.125; refresh it with
`TRYBUILD=overwrite cargo test --test cli compile_time` when either version
changes, and review the new expectation before accepting it. ADR-0001 records
this ownership boundary. The fixture test builds a separate `trybuild` target
tree, which can exceed nextest's default 180-second termination window under
coverage instrumentation, so `.config/nextest.toml` gives only that test a
larger slow-timeout; the rest of the suite keeps the default.

`tests/ortho_config_version.rs` is the dependency contract test. It reads
`Cargo.toml` and `Cargo.lock` through `cap_std` handles and asserts that the
direct requirement and all three resolved OrthoConfig crates name the target
release, so an accidental downgrade or a second version fails the suite rather
than reaching review.

The structured command surface is pinned by one `insta` snapshot under
`src/cli/tests/snapshots/`. Accept a snapshot update only after comparing it
with design Tables 3 to 5 and the decision log in the ExecPlan that introduced
the change.

The behaviour-driven layer is `tests/cli/bdd.rs`, whose `#[given]`, `#[when]`,
and `#[then]` functions are the step definitions, and
`tests/features/command_surface.feature`, which holds the Gherkin scenarios.
The scenarios run the binary through the same `splitters_cmd` fixture, and the
final scenario reads a marked users'-guide example, runs its documented
command, and compares the result with the fence. Focused runs use
`cargo nextest run --test cli -E 'test(/bdd/)'`; `make test` runs the BDD
scenarios with the rest of the suite.

The `cli` integration target uses these development dependencies:

- `assert_cmd` runs the built binary and captures its streams and status.
- `proptest` generates the loader's fence-rule inputs for the property suite.
- `rstest-bdd` and `rstest-bdd-macros` provide the scenario runner and step
  attributes.
- `shlex` splits documented and scenario command strings into argument vectors.
- `tempfile` creates the sandbox directory that the no-effects checks compare
  against its baseline.
- `trybuild` compiles the compile-pass and compile-fail declaration fixtures.

The library unit tests under `src/cli/tests/` use `googletest` for the
set-equality and substring matchers in the declaration and catalogue tables.
`pretty_assertions` supplies readable whole-struct and guide-output diffs, and
is shared by those unit tests and the `cli` target. The catalogue tests also
assert that every generated argument identifier kind (`help`, `long_help`, and
`value_name`) agrees with the runtime lookup, and that rendered short and long
help keep clap's value names while using only catalogue text.

### Process-wide state in tests

`clippy.toml` disallows `std::env::set_var`, `std::env::remove_var` and
`std::env::set_current_dir`, and `make lint` fails on any unsuppressed call. A
test that changes the process-wide environment or working directory forces the
runner to serialize tests. Inject an environment object (`mockable::Env`, or a
narrow closure seam where a trait object would be disproportionate), pass a
directory in, or isolate the change to a child process with `Command::env` and
`Command::current_dir`. Do not suppress these entries for in-process test
mutation. The testing policy is in [`AGENTS.md`](../AGENTS.md#testing).

Contributors should tee command output to `/tmp` logs during substantial work
so gate evidence survives long output truncation. The repository has repeatedly
required this pattern during review follow-ups and release-style passes.

## 7. Release and publication procedure

The current release process is intentionally lightweight because Splitters is
still at the stub and design-validation stage.

The expected local release workflow is:

1. Ensure the relevant design, roadmap, and guide documents match the current
   implementation contract.
2. Run the full local gate stack described above.
3. Build the release binary with `make release`.
4. Verify the binary name and target path match the intended package surface.
5. Commit the change with a file-based commit message.
6. Push the branch and capture the exact remote response.

The roadmap already reserves later work for GitHub Actions, packaged release
artefacts, and wider platform coverage. Until that lands, maintainers should
not claim automated release guarantees that the repository does not yet provide.

## 8. Contributor guardrails

Contributors should preserve the following engineering rules while the module
graph fills in:

- Keep the binary thin and place reusable logic in library modules.
- Prefer explicit domain types over passing raw strings and paths between
  modules.
- Keep filesystem and Git side effects behind narrow, testable boundaries.
- Add or update tests whenever behaviour changes, especially around manifest
  compatibility, fragment identity, replay safety, and subtraction safety.
- Keep the design document, roadmap, and developer's guide synchronized when
  architectural boundaries or responsibilities change.

## Build standard

Development builds follow the estate's Rust build standard, which
`.cargo/config.toml` sets and Cargo auto-discovers, so a bare `cargo build`
gets it. Every `rustflags` source enables the parallel `rustc` frontend with
`-Zthreads=8`, and the `cfg(target_os = "linux")` source also links with
`mold`; macOS and Windows keep their platform linker. A Linux host building for
a Linux target links with `mold`, so install it before a `cargo` build or a
`make` development target, build scripts included; `make release` and Make
builds for a non-Linux target add no `mold`, though a caller's own `RUSTFLAGS`
may still name it. LLVM is the default codegen backend: the estate standard
dropped Cranelift, with review due 14 May 2027 (see the
[concordat decision record](https://github.com/leynos/concordat/blob/main/docs/adrs/adr-0004-cranelift-is-not-part-of-the-rust-build-standard.md)).
The Cranelift selection in `.cargo/config.toml` is commented out; uncommenting
it is a persistent opt-in and must come with an update to the contract in
`tests/build_standard_backend.rs`. For a one-off opt-in, pass
`--config 'profile.dev.codegen-backend="cranelift"'`; Cranelift does not
unwind, so no test may rely on a caught panic under it. An inherited
`CARGO_PROFILE_*_CODEGEN_BACKEND` can still select it. Coverage holds the
development profile on LLVM, because `-Cinstrument-coverage` is LLVM-only and
the test profile inherits the development profile's backend.

The development profile also follows the dev-build footprint standard: it sets
`incremental = false` and `debug = 0`, and `.cargo/config.toml` sets the native
Cargo key `[unstable] embed-metadata = false`, which `nightly-2026-07-31` and
later pins use to avoid duplicated metadata in `.rlib` files; Cargo still
produces the corresponding `.rmeta` metadata. Do not replace it with a raw
`rustc` metadata flag; those broke build scripts.

Cargo applies a single `rustflags` source rather than merging them, and an
assigned `RUSTFLAGS` replaces every source. So each source repeats the frontend
flag, and the Makefile restates both flags as `STANDARD_RUSTFLAGS` for the
targets that assign `RUSTFLAGS`, adding them to any `RUSTFLAGS` the recipe
inherits (setup-rust exports one in CI) rather than replacing it; every `lint`
command assigns it too. The Makefile adds `mold` only when both the host and
the compilation target (`CARGO_BUILD_TARGET`, when set) are Linux; an Android
triple contains `-linux-` but is not Linux to Cargo's `target_os`, so it does
not get `mold`. `make release` assigns the inherited `RUSTFLAGS`, which is
empty when the caller exports none, so it takes neither flag. A bare
`cargo build --release` still takes both flags, because Cargo does not select
`rustflags` by profile. The target is read from `CARGO_BUILD_TARGET` alone,
which is the supported way to cross-compile here: a `--target` passed through
`TEST_FLAGS` or `CARGO_FLAGS` is invisible to Make, so set the variable as
well. CI installs `mold` before the first gate target.

`make lint` runs Whitaker on LLVM, because its Dylint driver builds outside
this workspace on a toolchain that need not carry the Cranelift component. The
recipe sets `CARGO_UNSTABLE_CODEGEN_BACKEND=true` (the driver crate is outside
the `[unstable]` table) and `CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm`. It assigns
`RUSTFLAGS="-D warnings"` alone, so the development frontend and mold flags do
not reach Whitaker's own toolchain. A failing Whitaker run fails the target,
and so does a missing `whitaker` binary. Install it with `whitaker-installer`,
following the
[Whitaker users' guide](https://github.com/leynos/whitaker/blob/main/docs/users-guide.md);
the installer places the `whitaker` wrapper in `~/.local/bin`, which must be on
`PATH`. Never build the installer with `cargo install`, since that route is
rejected by the estate's Whitaker provisioning rule. CI uses the
`install-whitaker` action instead. The coverage step in `ci.yml` sets the same
two variables for the same reason.

Cognitive complexity is not gated by Clippy. Clippy's `cognitive_complexity`
scores code after macro expansion, so it counts branching a macro generated,
and neither `Cargo.toml` nor `clippy.toml` enables it. Whitaker's experimental
`macro_aware_cognitive_complexity` gates it at `max_complexity = 9`,
CodeScene's ceiling. `dylint.toml` opts in with
`[whitaker] experimental = ["macro_aware_cognitive_complexity"]`. Fix a finding
by extracting named helpers, never by raising the threshold. A Whitaker suite
installed before the lint existed (v0.2.12 or earlier) does not register it and
silently leaves the gate inactive, so rerun `whitaker-installer` to refresh the
suite after updating a checkout.

`tests/build_standard_contract.rs` (readers in
`tests/build_standard/support.rs`) holds the configuration and the Makefile
recipes to the flag rules. `tests/build_standard_backend.rs` holds the
Cranelift configuration, the coverage step's LLVM overrides and the Whitaker
boundary.

[^1]: `docs/splitters-design.md`
[^2]: `docs/roadmap.md`
[^3]: `docs/ortho-config-users-guide.md`, the imported user's guide for
  `leynos/ortho-config` v0.12.0. Its origin and relative-link mappings are
  recorded in `docs/ortho-config-docs-provenance.md`, and the release migration
  guide is imported as `docs/ortho-config-v0-12-0-migration-guide.md`.

## Markdown formatting

Markdown follows the estate's `markdown-formatting-baseline` rule.

- `make fmt` rewrites Markdown with
  `mdtablefix --in-place --git --include-untracked --wrap --renumber --breaks
  --ellipsis --fences`,
  then runs `markdownlint-cli2 --fix "**/*.md"`.
- `make check-fmt` runs the same mdtablefix command with `--check` in place of
  `--in-place`, and fails when any file would change.
- `--git --include-untracked` selects the Markdown files Git tracks plus the
  untracked files Git does not ignore, so a new document is checked before it
  is staged.
- `.markdownlint-cli2.jsonc` carries the canonical markdownlint configuration.
  Keep its `config` entries and `ignores` globs; add repository-specific rules
  or globs beside them.
- CI installs mdtablefix 0.6.1 with the shared `install-mdtablefix` action
  before `make check-fmt`, and lints Markdown with
  `DavidAnson/markdownlint-cli2-action` over `**/*.md`.

Install mdtablefix 0.6.0 or later locally with
`cargo binstall --no-confirm mdtablefix@0.6.1`, or
`cargo install --locked mdtablefix@0.6.1`. Install markdownlint-cli2 with
`bun add --global markdownlint-cli2` or
`npm install --global markdownlint-cli2`.

## CodeScene coverage and the CV-005 contract

Main owns coverage publication (estate rule CV-005). A pull request measures
coverage for its own ratchet check only, in the `build-test` job of `ci.yml`
(`with-ratchet: 'true'`, `publish-artefact: 'false'`); it never contacts
CodeScene. `.github/workflows/coverage-main.yml` runs on every push to `main`
in the `codescene` environment, generates coverage again and uploads it with
`mode: upload`, guarded on `github.ref == 'refs/heads/main'` alone. The token
reaches the uploader only through its `access-token` input, never an `env`.
When the repository has no `CS_ACCESS_TOKEN` (no CodeScene project yet) the
uploader records a `CodeScene upload skipped` notice and a step-summary line
and the run still succeeds.

`make test-workflow-contracts` checks that shape. It runs the shared
`cv005-contracts check --repository .` from the commit named by
`CV005_CONTRACTS_REF` in the `Makefile` (a bump of that pin is a reviewed
change, never a silent upgrade), then the local wiring tests in
`tests/workflow_contracts`. It needs `uv`, Python 3.13 for the checker, and
`pytest` and `pyyaml`, pinned in the `Makefile`. Both runs go through the
vendored `scripts/uv_gate.py` helper (`UV_GATE`), which needs `python3` 3.9 or
newer, finds `uv` on `PATH` (outside `~/.lody`) and runs offline first with at
most one online attempt; there is no `UV` override. `make all` and CI run the
target; `.github/cv005.toml` holds the repository name and nothing else. A
Dependabot pull request merged by the automerge workflow fires no push event,
so that merge publishes nothing until the next push to `main` (shared-actions
issue 518 tracks the fix).

A `uv` that reports only `Git operation failed` for a Git source missing from
the cache is not retried online by the helper: warm the cache once by running
`uv tool run` on that source, or use a `uv` that names the offline reason.

`make lint` runs `make interrogate` first, which requires a docstring on every
definition under `INTERROGATE_TARGETS` (`scripts` and `tests` by default)
through the vendored helper. Add any new Python directory to the variable, and
run `make interrogate INTERROGATE_TARGETS="-vv scripts tests"` to list each
undocumented definition.

## YAML lint

`make lint` runs `make yamllint` and `make actionlint` as prerequisites.
`make yamllint` runs `yamllint --strict` over every tracked `.yml` and `.yaml`
file, reading `.yamllint.yml`, which extends the estate base
`.yamllint-estate.yml` (a verbatim copy of the concordat canon; do not edit
it). The base ignores Helm chart templates (`**/charts/**/templates/`), so a
tracked file there is passed to yamllint but not checked, and a local `ignore`
in `.yamllint.yml` replaces that entry rather than adding to it. Run it from
the repository root, because yamllint resolves `extends` against the current
directory. `make actionlint` checks the GitHub Actions workflows, accepting the
runner labels in `.github/actionlint.yaml`, and runs ShellCheck over their Bash
and `sh` `run:` scripts when it is on `PATH` (it skips PowerShell steps).

Install the tools locally at the versions CI uses:
`uv tool install yamllint==1.38.0`, and the `actionlint` 1.7.12 and
`shellcheck` 0.11.0 release binaries (a package manager's builds can differ and
change what the lint reports). CI installs the same pinned versions with the
`install-yaml-lint` action of `leynos/shared-actions` before it runs
`make lint`. The `YAMLLINT` and `ACTIONLINT` variables name the commands when
they are not on `PATH`.

## Mutation testing

`.github/workflows/mutation-testing.yml` runs cargo-mutants daily over what
changed, and over everything when started by hand, through the shared
`shared-actions` workflow. It is informational: a surviving mutant points at a
test gap and blocks nothing.
