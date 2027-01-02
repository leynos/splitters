# 1.1.2 Introduce top-level error and exit-code handling

Status: DRAFT (awaiting explicit owner approval)

Branch: `1-1-2-top-level-error-and-exit-code-handling`

Roadmap item: [1.1.2](../roadmap.md#11-establish-the-executable-command-surface)

## Purpose and scope

Give scripts a reliable way to distinguish a rejected invocation from an
operation that could not run. Today both `splitters map --unknown` and
`splitters map` exit with status 2. Under this proposal the first exits with 1
and the second still exits with 2. Both keep standard output (stdout) empty and
explain the problem on standard error (stderr). Explicit help still succeeds.

Only this execution plan (ExecPlan) changes during planning. The owner must
explicitly approve the plan, including the usage-status change below, before
implementation. Leave the roadmap open. No owner-only command, live repository
fixture, network service or privileged host setup is needed for acceptance.

## Constraints

- Preserve the command-line interface (CLI) grammar, typed options, proposal
  operands, localization, help and version text, error wording, stream choice,
  sandbox and fixtures. Only the interim usage status changes. Preserve
  argument provenance for later configuration merging.
- Do not repeat completed 1.1.1, edit its historical plan or reopen the
  declaration and help decisions in [ADR-0001][adr].
- Exclude discovery and cleanliness checks (1.1.3), configuration loading
  (1.1.4), manifests, proposal validation, check execution (3.2.1–3.2.2),
  worktrees, extraction, publication and JSON reports. No magic inputs,
  environment switches, dummy success, or fake validation in the executable.
- Keep the existing toolchain and dependencies. Keep modules within 400 lines,
  document public items and examples, retain warning denial and never silence
  unused variants or mutate the process environment. Follow `AGENTS.md`.

## Context and orientation

At `be8f7202c2d628cdc7cf1fd9517740a4b08e737c` on `main`, 1.1.1 is checked and
1.1.2 is open. The only required predecessor is present. Both 1.1.3 and 1.1.4
independently require 1.1.1. Neither supplies a rejection path today.

`src/main.rs` loads the en-GB catalogue via
`cli::localization::help_localizer`, then calls `cli::try_parse_from` in
`src/cli/mod.rs` once with `args_os`. Clap returns explicit display requests
and malformed input through its error channel. Calling `error.exit()` hands it
both rendering and status selection. Successful parsing yields an `Invocation`.
In `src/cli/dispatch.rs`, `dispatch` selects
`CommandOutcome::NotYetImplemented(CommandName)` for every command. `report`
writes to an injected writer. Both `report_and_fail` and `fail` in the binary
return 2 even if stderr is unwritable.

## Conformance basis

Use the revision above for the following trace links. Recheck the checked
boxes, callers and contracts on any new base before starting. Stop if another
change has delivered or superseded the task.

- R1 links [roadmap §1.1](../roadmap.md) and
  [design §7, Tables 3–5](../splitters-design.md) to the classification below
  and milestone M1. Table 3 explicitly assigns 1 to invalid arguments and
  rejected repository state. Tables 4 and 5 assign 1 to rejected validation.
  Operational failures are 2. The later check policy distinguishes a completed
  failing check from a failure to spawn it.
- R2 links the [current exit table](../users-guide.md) and
  [OrthoConfig guide](../ortho-config-users-guide.md) to stream preservation
  and the M1 migration. The user guide explicitly calls status 2 for usage
  interim. Extending Table 3 to root, `validate` and `extract` usage errors is
  a proposed uniform policy requiring owner assent.
- R3 links [repository layout](../repository-layout.md),
  [developer's guide](../developers-guide.md) and
  [documentation contents](../contents.md) to the CLI boundary and M1 tests.
  Keep domain classification independent of process output. Follow the
  [style guide](../documentation-style-guide.md) for all guide changes.

## Verification plan

### Abstract model and obligations

Consider one invocation with catalogue initialization followed by parsing, then
dispatch only on a parsed command. Classify the first terminal result by its
meaning, independently of message text, library status and command spelling.
With functioning streams the observable result is as follows.

| Terminal result      | Status | Stdout today   | Stderr today              | Witness                                |
| -------------------- | ------ | -------------- | ------------------------- | -------------------------------------- |
| Explicit display     | 0      | Requested text | Empty                     | `--help`, `help validate`, `--version` |
| Invalid arguments    | 1      | Empty          | Existing usage diagnostic | `map --unknown`                        |
| Repository rejection | 1      | Empty          | Domain diagnostic         | Constructed rejection                  |
| Validation rejection | 1      | Empty          | Domain diagnostic         | Constructed rejection                  |
| Operational failure  | 2      | Empty          | Existing diagnostic       | `map`, catalogue failure               |

A completed successful command would share status 0. No skeleton completes one.
The empty stdout rule here covers diagnostics. Future structured reports may
occupy stdout even on rejection under their own design contracts.

- V1 (R1). Each outcome belongs to exactly one row. Matching the distinct
  semantic cases exhaustively must yield only 0, 1 or 2. Repository and
  validation failures remain distinguishable even though their codes agree. A
  preparation failure cannot establish that a proposal was rejected.
- V2 (R2). A requested display terminates before dispatch. Missing arguments
  can cause help text on stderr and still constitute rejection. Therefore
  classify by parser kind, never by the presence of help text. No usage failure
  may reach the stub. A parsed stub cannot masquerade as validation.
- V3 (R2, R3). Exactly one renderer owns each result. A failed domain
  diagnostic write yields operational status 2 with no retry on stdout.
  Preserve clap's existing best-effort display behaviour on broken pipes. A
  partially written stream cannot be rolled back. No panic or second diagnostic
  is an acceptable fallback.

These are case-analysis obligations. V1 follows by partitioning outcomes, V2 by
the mutually exclusive parse branches and V3 by routing each branch once to its
designated sink. Check the representation against independent expected values
below. The premises are clap's error-kind and rendering contract, normal
process termination and captured streams. Signals, terminal colour negotiation
and operating-system delivery after a successful write are outside the claim.

### Methods and proof decision

Use exhaustive named `rstest` rows for V1, real parser properties and child
processes for V2, injected write failures and child stream assertions for V3. A
finite mapping with no arithmetic, state history or unbounded algorithm needs
neither Kani nor Verus. Neither would establish actual process streams. There
is no formal milestone, assumed lemma, solver scaffold or proof command.
Reassess before expanding to a new semantic kernel. Record any resulting
representation decision in the design and obtain approval for changed scope.

### Behaviour-driven examples

Adapt the existing scenarios in `tests/features/command_surface.feature` with
`tests/cli/bdd.rs` (`rstest-bdd`). These are M1 acceptance examples for R1–R3.
Reuse existing step wording and bindings wherever equivalent. Keep scenario
indices or names synchronized and check that each scenario actually runs.

```gherkin
Feature: Command exit status
  Scenario: Requested help succeeds
    Given an untouched command sandbox
    When I run "splitters help validate"
    Then the exit status is 0
    And stdout contains validate help and stderr is empty

  Scenario: An unknown map option is rejected before dispatch
    Given an untouched command sandbox
    When I run "splitters map --unknown"
    Then the exit status is 1
    And stdout is empty and stderr names the unknown argument

  Scenario: A declared command cannot yet execute
    Given an untouched command sandbox
    When I run "splitters map"
    Then the exit status is 2
    And stdout is empty and stderr reports "splitters map: not implemented yet"
```

## Interfaces and dependencies

Keep one policy at the existing CLI boundary. In `src/cli/dispatch.rs` evolve
the provisional outcome and its consumers together. Use a typed `CommandError`
with argument, repository-state, validation and operational variants. Nest the
current named stub under operational failure. Keep the catalogue cause typed
until the binary renders its existing prefix and message. Keep clap payloads in
the parser adapter. Use a small semantic classification for the mapping and
implement standard error traits for inspectable failures. Avoid string matching
or an opaque library report.

Proposed signatures are `dispatch(&Cli) -> Result<(), CommandError>`,
`CommandError::exit_code(&self) -> u8` and
`report(&CommandError, &mut dyn Write) -> io::Result<()>`. Use the existing
library dispatch boundary for the rejection types so later producers can return
them. Keep rendering and conversion to `std::process::ExitCode` at the
application edge. Do not add a parallel parser, compatibility wrapper, global
exit hook or dependency. Reuse existing crates at their locked versions. Check
callers before replacing the provisional type.

In `src/main.rs` split `DisplayHelp` and `DisplayVersion` from usage before
mapping errors. Preserve clap's formatted output via
[clap error printing][print]. Use the argument classification to select the
usage status independently of clap's default exit. Treat failed usage writes as
operational failures. Keep parser printing separate from domain reporting to
avoid duplicate diagnostics. Keep catalogue, stub and reporting failures on the
operational path. Preserve the catalogue failure prefix
`splitters: cannot load the en-GB help catalogue:`. Return status from `main`
without a second library diagnostic. Use a narrow injected writer or printing
closure to test failure, with the production adapter as caller.

## Plan of work and milestones

### M1 — Deliver the complete exit policy and executable contract

One atomic implementation milestone keeps the mapping, callers, test
expectations and migration guidance consistent. The following checkpoints are
review points within the change. Never commit a failing checkpoint.

1. Establish the baseline with the focused commands below. Inspect the
   current grammar and capture the usage, display and stub streams from the
   built executable via the existing `splitters_cmd` fixture. Require the
   current suite to pass before editing. Record the two status-2 cases.
2. First change the usage assertions in `tests/cli/end_to_end.rs` and the
   feature, including the detached boolean and missing proposal scenarios. Run
   the focused CLI command. Require a behavioural failure showing expected 1,
   observed 2 for `map --unknown`. An unbound step, compiler failure or missing
   executable is inconclusive. Keep the passing status-0 and status-2 controls.
3. Add V1 tables beside dispatch and adapt its naming and report tests.
   Cover each class independently, all three stub names and the successful
   result. Assert the semantic variant as well as status. Use `googletest`
   matchers for distinguishing fragments and `pretty_assertions` for exact
   stream diffs, with custom diagnostics. Implement the typed boundary and
   connect the parser, dispatch and reporting paths in the same change.
4. Exercise V2 with `proptest` in the CLI tests. Generate suffixes matching
   `[a-z]{1,24}` for `map --unknown-test-<suffix>`. Establish an unknown
   argument through the real localized parser, then require argument rejection
   and 1 through the production adapter. Preserve failing seeds. This samples
   option spellings. Keep explicit boundary cases separately.
5. Exercise V3 through production reporting with an in-memory writer and a
   writer returning `BrokenPipe`. Require a rejection to change from 1 to 2 on
   domain write failure. Inject a catalogue failure at the startup boundary and
   check the prefix, status 2 and empty stdout. Use a synthetic cause marker to
   detect leaks. Keep existing `insta` help snapshots unchanged. There are no
   new output formats. Use exact strings for stubs and semantic checks for
   usage, avoiding snapshots of library internals.
6. Re-run the focused commands. Temporarily restore the old usage status,
   swap validation with operational status and redirect a stub to stdout, one
   at a time. Require respectively the usage child, validation table and stub
   stream assertion to fail for the intended reason. Undo each local fault
   immediately. Re-run clean and inspect for residual changes.
7. Update [the design](../splitters-design.md) §7 and its CLI architecture
   discussion with classification ownership, precedence and stream rules.
   Document the script migration from usage 2 to 1 in the
   [user's guide](../users-guide.md), keeping tested help fences intact.
   Describe reuse, failure injection and the test matrix in the
   [developer's guide](../developers-guide.md). Correct the interim dispatch
   description in the layout if affected. Record any substantive departure in a
   new linked architectural decision record (ADR) after owner review. Keep the
   historical ADR intact.
8. Run the sequential gates. Only after acceptance, tick 1.1.2 alone,
   reconcile the living sections and rerun the gates on the final candidate.
   Inspect the full diff, commit and push the passing milestone without a
   CI-skip marker. Record the revision and required check results.

## Concrete steps and acceptance

Run from the repository root in Bash with automatic exit disabled. Inspect each
result before continuing. Use the same logging function for each focused pass,
changing the label per run. Capture both statuses before another command
overwrites them. Retain the output even for expected failures.

```bash
record_gate() {
    local label=$1
    shift
    local log
    log=$(mktemp "/tmp/splitters-112-${label}.XXXXXX") || return 1
    "$@" 2>&1 | tee "$log"
    local results=("${PIPESTATUS[@]}")
    printf '%s command=%s tee=%s\n' "$log" "${results[0]}" "${results[1]}"
    if (( results[0] != 0 )); then return "${results[0]}"; fi
    return "${results[1]}"
}
record_gate unit cargo test --lib --bin splitters
record_gate cli cargo test --test cli
```

For M1 require passing unit, property, behaviour, guide, compile-time and
end-to-end cases. Confirm non-zero test counts. Use `tests/cli/support/mod.rs`
and its `Splitters::run` sandbox with the built binary, cleared child
environment and untouched-tree check. Assert normal termination
(`Some(expected)`) and both streams for every case.

- Explicit root and subcommand help, `help validate` and version produce
  their existing stdout with empty stderr and 0.
- Bare invocation, unknown subcommand, `map --unknown`, missing proposal
  for both commands, `extract p --publish false` and the existing Unix
  non-UTF-8 operand yield 1, empty stdout and the appropriate usage diagnostic
  without stub text. Preserve the detached-value assertion for
  `Unknown argument`. Run Unix cases on a Unix host and record exclusions
  elsewhere.
- `map`, `validate p` and `extract p` yield 2, empty stdout and exactly
  `splitters <command>: not implemented yet` followed by one newline.
  Repository and validation rows are mapping evidence only until real producers
  land. Nothing may create files, run checks or contact GitHub.

Have `scrutineer` run these M1 gates sequentially, stopping on failure.

```bash
record_gate format make fmt &&
record_gate formatting make check-fmt &&
record_gate markdown make markdownlint &&
record_gate diagrams make nixie &&
record_gate lint make lint &&
record_gate tests make test &&
record_gate contracts make test-workflow-contracts
```

Require zero command and log statuses and review any formatter edits.
Formatting checks cover Rust and Markdown. Markdown lint and Nixie check prose
and Mermaid. Lint includes YAML, Actions, Python docstrings, Rustdoc, Clippy
and Whitaker with warnings denied. Tests cover all targets and features via
nextest plus workspace doctests, with the Cargo fallback when nextest is
absent. Run `cargo test --doc --workspace --all-features` separately through
`record_gate doctests` on fallback. Workflow contracts cover CV-005 and pytest.
No benchmark or new compile-time contract is involved.

## Tolerances (exception triggers)

Measure net additions minus deletions independently from the inspected base.
Stage intended new files first so they count. Use whole files, including tests
and features as code. Exclude all ExecPlans. No generated changes are expected.
Count manifests and lockfiles as configuration.

```bash
git diff --numstat be8f720 -- . ':(exclude)docs/execplans/**' |
  awk '$3 ~ /^docs\// {doc+=$1-$2; next}
       $3 ~ /^(src|tests)\// {code+=$1-$2; next}
       {config+=$1-$2}
       END {print "code",code+0,"configuration",config+0,"documentation",doc+0}'
```

Proposed limits are 550 net code lines (180 boundary, 270 tests, 100 margin),
zero configuration changes and 160 net documentation lines (120 across guides,
design and roadmap plus 40 margin). Check for any configuration diff even at
net zero. The 1.1.1 plan grew from 1,500 to 1,700 during review, then through
2,300, 2,400, 2,600, 2,800 and 2,850 to 3,000 as fixtures and review coverage
expanded. Reusing its harness and snapshots bounds this smaller change. Stop
before exceeding any limit, changing dependencies, expanding the public surface
beyond the stated outcome boundary or changing other output. Set status to
BLOCKED, log options and seek owner direction.

## Risks

- A script may rely on interim usage status 2. Require owner acceptance and
  explicit migration guidance. Preserve malformed-input diagnostics.
- The same numeric code can conceal the wrong cause. Check typed variants,
  dispatch absence, exact stub text and both streams independently.
- A formatter or snapshot refresh can obscure unrelated drift. Inspect all
  changes and isolate the cause before proceeding.

## Idempotence and recovery

Repeat tests in fresh fixture sandboxes. Keep failed logs, review snapshot
proposals individually and remove only generated artefacts from this run.
Restore local negative controls from the saved candidate diff without
discarding concurrent edits. On a failed gate fix the cause and rerun in order.
If the delivered mapping must be withdrawn, revert the atomic implementation
commit with `git revert <implementation-commit>` on a review branch, including
guide and roadmap changes, and gate the revert before publication. Never
force-push shared history. No data migration is involved.

## Artefacts and notes

Record base, candidate revision or staged tree, commands, test counts, status
and stream observations, red and green logs, negative controls and cleanup with
M1. Queueing, timeouts and skipped cases cannot establish a pass. Keep this
document current at every checkpoint.

Use CodeGraph MCP for navigation, `execplans` for revisions, `rust-router` and
`rust-errors` for error boundaries, `kani` and `verus` for verification
selection and `firecrawl-mcp` for external gaps. Consult the
[complexity guide](../complexity-antipatterns-and-refactoring-strategies.md)
for small exhaustive matches, the
[injection guide](../reliable-testing-in-rust-via-dependency-injection.md) for
deterministic failures, the
[fixture guide](../rust-testing-with-rstest-fixtures.md) for shared setup and
the [doctest guide](../rust-doctest-dry-guide.md) for public examples.

## Progress

- [x] 2026-12-16 17:23 UTC. Confirmed the branch, base and predecessor.
- [x] 2026-12-16 17:28 UTC. Reconciled Wyvern findings and CLI and
  verification expert reviews.
- [ ] Obtain explicit owner approval of this plan and usage policy.
- [ ] Complete M1, collect evidence and close 1.1.2.

## Surprises & discoveries

The existing executable already supplies real successes and operational
failures. Only invalid arguments need a new reachable status. The
`DisplayHelpOnMissingArgumentOrSubcommand` case can resemble explicit help. Its
status follows the missing input.

## Decision log

- 2026-12-16. Propose uniform usage rejection across commands to avoid
  command-dependent interpretation of the same parsing error. Retain separate
  repository and validation causes for later callers.
- 2026-12-16. Keep policy, adapters, tests and documentation together so
  no passing intermediate revision advertises a different status contract.

## Outcomes & retrospective

Planning identified executable witnesses for all three statuses. Runtime
changes, test results and roadmap completion remain pending approval.

[adr]: ../adrs/adr-0001-command-line-declaration-and-help-text-conventions.md
[print]: https://docs.rs/clap/latest/clap/error/struct.Error.html#method.print

## Revision note

- 2026-12-16. Initial draft against `be8f720`. Expert review added explicit
  missing-input coverage, production mapping tests for future rejections and
  the usage migration decision.
