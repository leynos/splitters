# Migrate from OrthoConfig v0.11.0 to v0.12.0

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: IN PROGRESS

Branch: `issue-100-migrate-from-ortho-config-v0-11-0-to-v0-12-0`

Issue: [leynos/splitters#100](https://github.com/leynos/splitters/issues/100).
There is no roadmap item; this is dependency maintenance against the published
OrthoConfig release.

## Purpose / big picture

Splitters declares every command once as a `clap` parser that also derives
`ortho_config::OrthoConfig`. The declaration supplies the command-line flags,
the configuration keys, the environment variables, and the Fluent catalogue
identifiers. The crate currently requires `ortho_config = "0.11.0"`, and the
lockfile resolves `ortho_config 0.11.0`, `ortho_config_macros 0.11.0`, and
`ortho_l10n 0.11.0`.

OrthoConfig v0.12.0 is the published successor release. Its migration guide
marks several changes breaking for applications that load or merge
configuration: explicit configuration selectors now fail closed, typed
subcommand loaders require `RequiredConfigSchema`, nested environment variables
merge, and metadata literals gain fields. Splitters does not yet load or merge
configuration (roadmap 1.1.4 owns that), and a source comparison shows that
every API Splitters actually consumes is unchanged: `LocalizeCmd`,
`parse_localized_command`, `ArgLocalizationIds`, and the default Fluent
formatting behaviour are identical in v0.11.0 and v0.12.0. The only localizer
change is an additive, opt-in isolation switch whose default preserves the
existing output. The migration is therefore a version alignment with recorded
applicability evidence, not a behaviour change.

After this change, the dependency graph resolves all three OrthoConfig crates
at 0.12.0, the command surface, help text, catalogue identifiers, exit
statuses, and generated snapshot are unchanged, and the migration decisions are
recorded with evidence. A reader can observe:

```plaintext
$ cargo tree -i ortho_config
ortho_config v0.12.0
└── splitters v0.1.0 (/path/to/splitters)

$ cargo nextest run --all-targets --all-features
# every pre-existing test plus the migration audit tests passes
```

The release documentation from the v0.12.0 commit is imported byte-for-byte
under `docs/`, with its provenance, checksums, and relative-link mappings
recorded. The old v0.11.0 guide is retained as a historical document. No
application behaviour deliberately changes: this is a compatibility migration,
not a feature release.

## Constraints

- Preserve the declared command surface exactly: the `map`, `validate`, and
  `extract` subcommands, their flags, operands, value names, arity, and
  `require_equals` settings (`docs/splitters-design.md` Tables 3 to 5;
  `docs/adrs/adr-0001-command-line-declaration-and-help-text-conventions.md`).
- Preserve the rendered help text, the Fluent catalogue identifiers, the en-GB
  catalogue contents, and the `insta` command-surface snapshot. A changed
  snapshot is an escalation, not an accepted update, unless the change is
  traced to a deliberate OrthoConfig-mandated output change.
- Preserve stream discipline and exit status: display requests on standard
  output with status 0; usage errors and interim outcomes on standard error
  with status 2 (`tests/cli/end_to_end.rs`).
- Keep the runtime dependency requirement `ortho_config = "0.12.0"` with its
  default features, exactly as the v0.11.0 requirement used defaults. Do not
  add format features, `metrics`, or any other optional feature.
- `ortho_config_macros` and `ortho_l10n` are owned by `ortho_config`; they are
  not direct dependencies and must not be added to `Cargo.toml`.
- Only `Cargo.toml`, `Cargo.lock`, test code, compile-time fixture comments and
  expectations, and documentation may change. No production source change is
  expected; if one becomes necessary, stop and escalate.
- The pinned compiler stays `nightly-2026-11-06` unless a 0.12.0 test requires
  a newer pin. Upstream declares Rust 1.89.0; the local pin is higher and is
  retained.
- Do not mutate the process environment or working directory in tests. Binary
  tests configure child processes only (`AGENTS.md`; `clippy.toml` disallowed
  methods).
- Files stay under 400 lines; every module starts with `//!`; every assertion
  carries a diagnostic; lints are not silenced.
- Imported OrthoConfig documents are byte-for-byte copies. Do not edit their
  prose, wrap their lines, or rewrite their relative links; record mappings in
  `docs/ortho-config-docs-provenance.md` instead.
- Historical documents are not updated: completed ExecPlans and the retained
  v0.11.0 guide keep their original contents.
- The user's standing instruction authorizes implementation and delivery in
  this task, so the ExecPlan approval gate is satisfied by the issue itself.

## Tolerances (exception triggers)

Comparison base: `e2f9250cf3`, the default-branch commit surveyed by the issue,
which is also this branch's starting commit. Counted from the repository root:

```sh
git diff --numstat e2f9250cf3 -- . \
  ':(exclude)docs/execplans/' ':(exclude)Cargo.lock' \
  ':(exclude)docs/ortho-config-users-guide.md' \
  ':(exclude)docs/ortho-config-v0-12-0-migration-guide.md' \
  ':(exclude)docs/ortho-config-v0-11-0-users-guide.md'
```

Classification by whole-file rule:

- Code: `src/**`, `tests/**/*.rs`, and the compile-time fixtures under
  `tests/cli/ui/**`.
- Configuration: `Cargo.toml`, `Makefile`, `.github/**`,
  `.markdownlint-cli2.jsonc`, and `Cargo.lock`.
- Documentation: `docs/**/*.md` except `docs/execplans/`, plus `README.md`.
- Excluded generated and verbatim artefacts: `Cargo.lock` is generated by
  Cargo, and the two imported documents plus the retained historical guide are
  copied verbatim from an upstream release. They are excluded from line budgets
  but not from the file count. This ExecPlan is excluded from every count.

Budgets (net lines, each enforced independently):

- Files: stop and escalate above 18 non-ExecPlan files. The estimate is 14:
  two imported documents, one historical move, one provenance document,
  `docs/contents.md`, `docs/repository-layout.md`, `docs/developers-guide.md`,
  `docs/splitters-design.md`, `docs/adrs/adr-0001-...md`, `Cargo.toml`,
  `Cargo.lock`, `src/cli/tests/catalogue.rs`, `tests/ortho_config_version.rs`,
  `tests/cli/compile_time.rs`, and `tests/cli/ui/fail/duplicate_identifier.rs`
  (the last two may be one comment refresh each). The snapshot is expected not
  to change.
- Code: stop and escalate above 300 net lines. The estimate is 180, mostly the
  migration audit tests in `src/cli/tests/catalogue.rs` and the new dependency
  contract test.
- Configuration: stop and escalate above 30 net lines excluding the generated
  `Cargo.lock`. `Cargo.toml` changes one line; no other configuration is
  expected to change.
- Documentation: stop and escalate above 450 net lines excluding the three
  verbatim OrthoConfig documents and this ExecPlan. The estimate is 300: the
  provenance record, contents, repository layout, developers' guide, design
  footnote, and ADR update.
- Interface: the public library surface must not change. Any necessary public
  API change stops the work.
- Dependencies: any crate beyond `ortho_config` 0.12.0 and its owned
  `ortho_config_macros` and `ortho_l10n` versions stops the work. A new direct
  dependency stops the work.
- Architecture: any need to wire discovery, merging, loaders, documentation
  metadata, or generated help stops the work; those are roadmap 1.1.4 or 5.2.2.
- Iterations: stop and escalate if a focused test still fails after four fix
  attempts.
- Time: stop and escalate if a milestone takes more than four hours of active
  work.
- Ambiguity: the decision to adopt or defer the new Fluent isolation opt-out,
  and any migration-guide section whose applicability is unclear, are escalated
  rather than guessed.

## Risks

- Risk: the v0.12.0 derive generates code that trips the repository's strict
  lint set, Whitaker, or `missing_docs`. Severity: medium. Likelihood: low.
  Mitigation: `EP-M2` runs `make lint` before any review; upstream uses a
  similar lint table, and the compile-pass fixture catches declaration-level
  breakage first.
- Risk: the compile-fail `.stderr` expectation changes with the derive.
  Severity: low. Likelihood: medium. Mitigation: regenerate only with
  `TRYBUILD=overwrite`, review the diff, and update the version-scoped
  comments; the fixture is not a public error contract.
- Risk: the imported upstream documents break `mdtablefix` or `markdownlint`,
  and editing them would violate byte-for-byte provenance. Severity: medium.
  Likelihood: low. Mitigation: `mdtablefix` was pre-checked in scratch with the
  repository's exact flags, and the repository `make markdownlint` gate covers
  both imports; if the gate fails, escalate rather than edit the import.
- Risk: a stale selector or environment variable from the host leaks into
  tests. Severity: low. Likelihood: low. Mitigation: binary tests use
  `env_clear` with an allowlist and a sandbox; unit tests use `NoOpLocalizer`
  and injected values only.
- Risk: the lockfile update pulls an unintended transitive version change.
  Severity: medium. Likelihood: low. Mitigation: v0.11.0 and v0.12.0 declare
  identical dependency sets apart from the three OrthoConfig crates; the lock
  diff is reviewed and `cargo tree -i` verifies the result.
- Risk: the open Dependabot toolchain bump (#99) conflicts textually with this
  branch. Severity: low. Likelihood: low. Mitigation: do not touch
  `rust-toolchain.toml`; rebase only if GitHub reports a conflict at merge time.

## Progress

- [x] (2026-12-02) Branch renamed from `session/3c1ff3cc`; remote branch
  created and tracking configured; Lody session renamed; session link posted to
  issue #100.
- [x] (2026-12-02) Reconnaissance completed: upstream tag resolved, both
  release documents and their SHA-256 digests verified, consumed API changes
  compared between tags, existing branches and pull requests checked.
- [x] (2026-12-02) Baseline gates and test inventory recorded: 182/182 tests
  passed, 0 skipped, all gates passed. The definitive lint and test runs are the
  `-2` logs because the first attempts were stopped by the harness background
  time limit while queued behind compile admission.
- [x] (2026-12-02) `EP-M1` release documentation imported with provenance and
  link mappings; both digests verified, the historical guide retained, and
  `make check-fmt` and `make markdownlint` pass on 22 files.
- [x] (2026-12-02) `EP-M2` dependency graph upgraded and migration audit
  tests added: the red contract test failed against 0.11.0, the targeted update
  changed only the three OrthoConfig crates, the focused green runs passed (2
  contract, 25 catalogue/declaration), and the definitive full gate passed 191
  tests with 0 skipped. The first lint run rejected the contract test; the fix
  passed a focused Clippy run and the rerun gate.
- [x] (2026-12-02) `EP-M3` project documentation reconciled: the developers'
  guide and design footnote name v0.12.0 and link the migration guide and
  provenance record, and the guide documents the dependency contract and
  catalogue audit tests. The final gate passed check-fmt, markdownlint, lint,
  test (191/191, 0 skipped), workflow contracts, and nixie. The CodeRabbit M2
  review reported zero findings.
- [x] (2026-12-02) Draft pull request #102 opened; both required assessments
  requested and answered. Assessment repairs applied: the fallback test reads
  declarations and both help forms, the plan and design records are complete,
  the locked nextest run is recorded, and `.config/nextest.toml` extends only
  the fixture test's timeout.
- [x] (2026-12-02) Hosted CI green on `87671eb` (191/191 coverage tests; the
  compile-time fixture passed at 187.4s with the new timeout) and CodeRabbit's
  assessments cleared both subjects on that head. Formal review requested two
  minor provenance-record changes, fixed in the follow-up commit.
- [x] (2026-12-02) The managed CodeRabbit review completed on `2018045` and
  found one retained-guide mapping issue: a future import would lose the
  retained v0.12.0 migration guide's release-specific `users-guide.md` mapping.
  The provenance record now preserves that mapping in the historical-guide
  section; committed in the follow-up documentation commit.
- [x] (2026-12-04) The managed review of `edd18c6` found one remaining wording
  issue: the retained-guide mapping rule covered only `users-guide.md`. The
  refresh procedure and historical-guide record now require a release-specific
  mapping for every relative link in a retained guide.
- [ ] Re-review confirms the retained-guide mapping rule; pull request merged
  at equilibrium.

## Surprises & discoveries

- Observation: the current lockfile resolves the three OrthoConfig crates at
  0.11.0, and only `ortho_config` is a direct requirement. Evidence:
  `Cargo.toml` line 9 and the `Cargo.lock` entries for the three crates.
  Impact: the manifest changes one line; the targeted Cargo update owns the two
  transitive crates.
- Observation: `ArgLocalizationIds` already carried `long_help_id` and
  `value_name_id` in v0.11.0, and `LocalizeCmd` already consulted both. The
  v0.11.0 and v0.12.0 copies of
  `ortho_config/src/localizer/clap_command/mod.rs` are identical. Evidence:
  `git diff v0.11.0..00d273c -- .../clap_command/mod.rs` is empty, and the
  v0.11.0 `localization_ids.rs` contains all three fields. Impact: the issue's
  localization surface is stable; the new tests audit an existing contract
  rather than a v0.12.0 field addition.
- Observation: the only clap-error localization change filters hidden
  subcommands out of the fallback list. Evidence:
  `ortho_config/src/localizer/clap_error.rs` at `00d273c`. Impact: Splitters
  declares no hidden subcommands, so its diagnostics are unaffected.
- Observation: `ortho_l10n` v0.12.0 adds
  `FluentLocalizerBuilder::with_use_isolating` but defaults to `None`, which
  preserves each bundle's existing Fluent setting. Evidence:
  `ortho_l10n/src/fluent.rs`. Impact: the opt-out can be deferred without any
  output change; D3 records the decision.
- Observation: the published `ortho_config` 0.12.0 crate was already in the
  local registry cache, and its owned crates were fetched before the update.
  Evidence: `~/.cargo/registry/cache/...`. Impact: the update needs no unusual
  network work.
- Observation: both imported documents pass `mdtablefix --check` with the
  repository's exact flags, and the repository `make markdownlint` gate later
  checked all 22 Markdown files, including both imports, with no issues.
  Evidence: `Artefacts and notes`. Impact: a byte-for-byte import satisfies the
  format gates without edits. A scratch `markdownlint-cli2` invocation outside
  the Git root checked zero files and is not evidence.
- Observation: the first `EP-M2` `make lint` failed on the new contract test
  with three `doc_markdown` items and two `panic_in_result_fn` findings.
  Evidence: `/tmp/m2-lint-splitters-issue-100.out`. Impact: doc comments must
  backtick `OrthoConfig`, and a test function that asserts must return `()` and
  use fallible `expect` setup instead of returning `Result`; the focused Clippy
  re-run passed after the fix.
- Observation: the first hosted CI run (46845348594) failed because the
  `compile_time` trybuild test hit nextest's default 180-second termination
  window under coverage instrumentation; 190 of 191 tests passed and one timed
  out. Evidence: run 46845348594, step "Test and Measure Coverage". Impact:
  `.config/nextest.toml` gives only that test a 20-minute budget; the local
  non-coverage run takes about 26 seconds warm, so the default remains
  appropriate for every other test.

## Decision log

- D1. Decision: import `docs/users-guide.md` as
  `docs/ortho-config-users-guide.md` (the established local convention) and
  `docs/v0-12-0-migration-guide.md` as
  `docs/ortho-config-v0-12-0-migration-guide.md`, both byte-for-byte from commit
  `00d273c3bf3fa0b8009195c67be354df907c4a41`. Rationale: the issue allows the
  `ortho-config-` prefix or the established convention, and the repository
  already uses the unprefixed-suffix form for the users' guide. Byte-for-byte
  copies keep the release's prose and links intact; provenance records the
  hashes and link mappings. Date/Author: 2026-12-02, implementation agent.
- D2. Decision: retain the previous v0.11.0 guide as
  `docs/ortho-config-v0-11-0-users-guide.md` rather than deleting or
  overwriting it. Rationale: the issue says to retain historical guides, and a
  reader migrating in sequence keeps the guide for the release they are on. The
  retained file is not edited; its existing absolute links stay. Date/Author:
  2026-12-02, implementation agent.
- D3. Decision: do not adopt the new
  `FluentLocalizerBuilder::with_use_isolating(false)` opt-out in this
  migration. Rationale: the issue requires preserving the localization
  contract, and disabling isolation changes the bytes of every localized
  missing-argument diagnostic. The v0.12.0 default already preserves existing
  output. Adopting the opt-out would be a separate, user-visible diagnostic
  change with its own review; it is recorded as a follow-up option in
  `Outcomes & retrospective`. Date/Author: 2026-12-02, implementation agent.
- D4. Decision: do not add per-field environment parsers, structured-output
  declarations, profile metadata, documentation metadata, roff helpers, root
  type paths, or `cargo-orthohelp` tooling. Rationale: Splitters uses none of
  those surfaces, and roadmap 1.1.4 and 5.2.2 own configuration loading and
  generated documentation. Adding them now would expand scope beyond a
  dependency migration. Date/Author: 2026-12-02, implementation agent.
- D5. Decision: keep the compiler pin and all tool versions; do not accept the
  open toolchain bump in this branch. Rationale: upstream declares Rust 1.89.0,
  the local pin is newer, and the migration task says to update
  compiler-coupled tools only where tests require it. No test is expected to
  require it. Date/Author: 2026-12-02, implementation agent.
- D6. Decision: add migration audit tests for the consumed derive and
  localizer surface, and a lockfile contract test, rather than production code.
  Rationale: the migration changes no Splitters behaviour. The risks are an
  accidental downgrade, drift between generated identifiers and runtime
  lookups, and a lost fallback; tests at those boundaries are proportionate.
  Date/Author: 2026-12-02, implementation agent.
- D7. Decision: accept the imported-document findings about broken relative
  links and the upstream error-handling example as byte-for-byte import
  constraints rather than editing the vendored text or adding redirect stubs.
  Rationale: the issue requires byte-for-byte imports with verified digests and
  explicitly asks to record relative-link mappings; the provenance record maps
  the renamed targets, and correcting upstream prose or inventing files the
  import did not authorize would either break the digest or expand the
  documented set. Revisit upstream, or add a local redirect as a separate
  change, if readers need clickable links. Date/Author: 2026-12-02,
  implementation agent.
- D8. Decision: give only the compile-time fixture test a longer nextest
  slow-timeout in `.config/nextest.toml`. Rationale: coverage instrumentation
  makes the separate `trybuild` fixture build exceed the default 180-second
  termination window on hosted runners, while every other test finishes far
  below it; relaxing the timeout globally would let unrelated hangs run for
  twenty minutes. Date/Author: 2026-12-02, implementation agent.

## Outcomes & retrospective

- `EP-M1` (2026-12-02): imported the v0.12.0 user's guide and migration guide
  byte-for-byte from commit `00d273c3`; both SHA-256 digests match the issue.
  Retained the v0.11.0 guide as `docs/ortho-config-v0-11-0-users-guide.md` with
  its original content, and recorded the tag resolution, paths, digests, and
  relative-link mappings in `docs/ortho-config-docs-provenance.md`. Updated the
  contents and repository-layout indexes. `make check-fmt` and
  `make markdownlint` pass on 22 files without changing either import.
- CodeRabbit review of `8925a47` (2026-12-02) found four in-scope
  documentation issues: the ExecPlan's import redirections, the retained-guide
  verification hash, the provenance link-resolution claim, and the red-test
  ordering. All four are fixed in the follow-up documentation commit. The
  unverified finding noted that `docs/contents.md` listed the v0.12.0 guide
  while `Cargo.toml` still pinned 0.11.0; `EP-M2` resolves that by design, and
  the imported bytes were not edited.
- CodeRabbit re-review of `de23123` (2026-12-02) resolved all four prior
  findings. It raised three minor findings about the byte-for-byte imports
  (renamed relative links and an upstream error-handling example),
  dispositioned as accepted import constraints under D7, and one minor ExecPlan
  evidence finding, fixed by citing the repository `make markdownlint` result
  that covers all 22 files.

- `EP-M2` (2026-12-02): the red `tests/ortho_config_version.rs` failed with
  `left: ["0.11.0"], right: ["0.12.0"]` before the change and passed after it.
  `cargo update -p ortho_config --precise 0.12.0` changed only `ortho_config`,
  `ortho_config_macros`, and `ortho_l10n` (six lockfile lines), and
  `cargo metadata --locked` succeeded. The focused catalogue/declaration suite
  passed 25/25 and the contract test 2/2. The definitive full gate passed
  191/191 tests with 0 skipped, the trybuild expectation was unchanged, and
  doctests remained 2 passed and 3 ignored. Clippy initially rejected the
  contract test (three `doc_markdown`, two `panic_in_result_fn`), fixed as
  recorded in `Surprises & discoveries`.

- `EP-M3` (2026-12-02): the developers' guide and design footnote now name
  v0.12.0 and link the imported migration guide and provenance record, and the
  guide documents the dependency contract and catalogue audit tests. The two
  imported documents kept their SHA-256 digests, and the command-surface
  snapshot was unchanged.
- Final gate (2026-12-02, head `2018a76` plus the M3 documentation):
  `make check-fmt`, `make markdownlint`, `make lint`, `make test` (191/191, 0
  skipped; doctests 2 passed and 3 ignored), `make test-workflow-contracts`, and
  `make nixie` pass. CodeRabbit's review of `2018a76` reported zero findings
  across the nine EP-M2 files.

- Assessment repairs (2026-12-02, PR #102): CodeRabbit's ExecPlan and
  original-issue assessments found four items. The value-name fallback test now
  reads the declarations and checks short and long help; the plan records the
  full applicability table and the configuration-scope rationale; the design
  footnote names the provenance record; and the exact locked nextest result is
  recorded in `Artefacts and notes`. The hosted CI timeout is fixed by
  `.config/nextest.toml`.
- Hosted CI and readiness (2026-12-02): run 46855702745 passed with 191/191
  coverage tests and 0 skipped; the compile-time fixture passed at 187.4s with
  the new timeout. CodeRabbit's comment 7341753987 cleared both assessments on
  `87671eb`, and PR #102 was marked ready.
- Formal review (2026-12-02): CodeRabbit requested two minor changes to the
  provenance refresh procedure. The procedure now updates the recorded tag,
  commit, digests, and link mappings together, retains the previous migration
  guide under its versioned name, and adds the new guide to the contents index.

- Managed review (2026-12-02, review `6160133887`): CodeRabbit reviewed
  `2018045` and found one minor retained-guide mapping issue: a later import
  would leave the retained v0.12.0 migration guide's `users-guide.md` links
  pointing at the new current guide. The historical-guide section now records
  the release-specific mapping to the immutable v0.12.0 upstream users' guide,
  and the refresh procedure requires that mapping when a guide is retained.

- Managed review of `edd18c6` (2026-12-04, review `6182200110`): one minor
  wording finding remained because the retained-guide rule named only
  `users-guide.md`. The refresh procedure and historical-guide record now
  require a release-specific mapping for every relative link in a retained
  guide, using the immutable upstream targets for that release.

Pending: re-review confirmation and pull-request merge.

## Context and orientation

The repository is a single Cargo package named `splitters` (edition 2024, no
workspace) built with the pinned toolchain `nightly-2026-11-06`
(`rust-toolchain.toml`). `.cargo/config.toml` enables the parallel front end
and, on Linux, the `mold` linker. `Cargo.lock` is tracked.

The consumed OrthoConfig surface is small and lives in four places:

- `src/cli/args/{map,validate,extract}.rs` derive `Debug`, `Default`, `Clone`,
  `PartialEq`, `Eq`, `clap::Parser`, `serde::Serialize`, `serde::Deserialize`,
  and `ortho_config::OrthoConfig`, and carry
  `#[ortho_config(prefix = "SPLITTERS", localization_base =
  "splitters.cli.<command>")]`.
- `src/cli/mod.rs` builds the localized command tree with
  `LocalizeCmd::with_base("splitters.cli").localize(..)` and parses through
  `ortho_config::parse_localized_command`.
- `src/cli/localization.rs` builds a `FluentLocalizer` for `en-GB` with the
  embedded catalogue.
- `src/cli/tests/catalogue.rs` and `src/cli/tests/declaration.rs` assert that
  the derive's generated identifiers agree with the catalogue and the clap tree.

No code calls `OrthoConfig::load`, `load_and_merge*`, `SubcmdConfigMerge`,
`ConfigDiscovery`, `ConfigDiscoveryBuilder`, `CsvEnv`, `MapEnv`, or any
documentation-metadata or `cargo-orthohelp` API. Configuration discovery and
merging are deferred to roadmap item 1.1.4 (`docs/roadmap.md`). Therefore the
migration-guide sections about selectors, Windows paths, `extends` depth,
missing-required-value reports, typed subcommand bounds, nested environment
variables, Serde aliases, append-vector ordering, null resets, metadata
literals, roff escaping, root type paths, and generated documentation are not
applicable to the current code; they are recorded as such in
`Verification plan` and the pull request.

Existing tests and gates: `make check-fmt` (rustfmt and `mdtablefix --check`),
`make lint` (`interrogate`, `cargo doc`, Clippy, `whitaker`, plus `yamllint` and
`actionlint`), `make test` (`cargo nextest run --all-targets --all-features`,
then doctests), `make test-workflow-contracts`, `make markdownlint`, and
`make nixie`. Host tools include `cargo-nextest` 0.9.133, `mdtablefix` 0.6.1,
`markdownlint-cli2` 0.23.2, `whitaker`, `nixie`, and `uv`. Builds queue through
`build-limits-rustc`; a waiting build is not hung.

Budget survey: this migration touches one manifest line, one lockfile, a small
test module, a handful of comment lines, and documentation. The previous
ExecPlan
`docs/execplans/1-1-1-replace-the-stub-binary-with-command-skeletons.md`
recorded repeated code-budget increases for a large feature build (to 3,000
lines), which does not apply here; no comparable history exists for a
dependency-only migration, so the budgets above are intentionally small and
separate generated and verbatim documents.

## Conformance basis

Upstream artefacts:

- Issue `leynos/splitters#100`, the governing request.
- OrthoConfig annotated tag `v0.12.0` (tag object
  `33317381aeab22b4639aa1733658b1c23e2baa2a`), resolving to commit
  `00d273c3bf3fa0b8009195c67be354df907c4a41`.
- OrthoConfig `CHANGELOG.md` section `[0.12.0] - 2026-11-30`.
- `docs/v0-12-0-migration-guide.md` at that commit.
- `docs/users-guide.md` at that commit.
- Repository standards: `AGENTS.md`, `docs/documentation-style-guide.md`, and
  `docs/adrs/adr-0001-command-line-declaration-and-help-text-conventions.md`.

Requirements and gaps:

- `REQ-upgrade`: the direct requirement and the locked `ortho_config`,
  `ortho_config_macros`, and `ortho_l10n` versions resolve at 0.12.0.
- `REQ-manifest`: the requirement keeps default features and caret syntax.
- `REQ-surface`: the declared command surface, parsed values, help text,
  catalogue identifiers, snapshot, streams, and exit statuses are unchanged.
- `REQ-docs`: both release documents are imported byte-for-byte with matching
  SHA-256 digests, and source, destination, and relative-link mappings are
  recorded.
- `REQ-history`: the v0.11.0 guide is retained and historical ExecPlans are not
  edited.
- `REQ-applicability`: every migration-guide section has a recorded
  applicability decision, with evidence for the sections that apply.
- `REQ-regression`: tests exercise the consumed derive and localizer surface
  and fail if the resolved graph, generated identifiers, or fallbacks drift.
- `GAP-version`: `Cargo.toml` and `Cargo.lock` are at 0.11.0.
- `GAP-docs`: the repository carries the v0.11.0 users' guide and no
  migration-guide provenance.
- `GAP-tests`: no test pins the resolved OrthoConfig graph or all three
  generated identifier kinds.

Trace links:

```plaintext
issue-100 -> REQ-upgrade, REQ-manifest -> EP-M2 -> Cargo.toml, Cargo.lock
issue-100 -> REQ-docs, REQ-history -> EP-M1
  -> docs/ortho-config-users-guide.md,
     docs/ortho-config-v0-12-0-migration-guide.md,
     docs/ortho-config-v0-11-0-users-guide.md,
     docs/ortho-config-docs-provenance.md
issue-100 -> REQ-surface, REQ-applicability, REQ-regression -> EP-M2
  -> src/cli/tests/catalogue.rs, tests/ortho_config_version.rs,
     tests/cli/end_to_end.rs (existing), src/cli/tests/snapshots/ (existing)
issue-100 -> REQ-docs -> EP-M3 -> docs/contents.md, docs/developers-guide.md,
  docs/repository-layout.md, docs/splitters-design.md, ADR-0001
```

### Migration-guide applicability

Each section of the imported v0.12.0 migration guide is classified against the
published head. A `No` row means the call-site search in
`Context and orientation` found no consumer; those sections belong to roadmap
1.1.4 or later. The configuration-focused clauses in the issue (layered
defaults, files, environment, precedence, aliases, vector ordering, null
resets, nested environment siblings, and discovery selectors) target the
application's configuration loading. Splitters deliberately does not call any
generated loader until roadmap item 1.1.4, and the design forbids a second
configuration surface; testing the generated `load` or `merge_from_layers` APIs
would exercise OrthoConfig rather than this application. Those clauses are
therefore `does not apply`, not untested application behaviour.

| Section                                | Applies  | Evidence or reason                                      |
| -------------------------------------- | -------- | ------------------------------------------------------- |
| Update dependencies                    | Yes      | `Cargo.toml` 0.12.0; the lock resolves all three crates |
| Check nested environment keys          | No       | no `CsvEnv` or environment loader                       |
| Review CLI and key precedence          | No       | no `load` or merge call                                 |
| Handle missing required values         | No       | no derived loaders; clap enforces the required operand  |
| Update subcommand bounds               | No       | no `SubcmdConfigMerge` or typed subcommand loader       |
| Check explicit configuration selectors | No       | no `ConfigDiscovery` or `ConfigDiscoveryBuilder`        |
| Review Windows path shapes             | No       | no injected `EnvSource` or discovery                    |
| Check very deep `extends` chains       | No       | no configuration files are loaded                       |
| Correct nested `cli(...)` keys         | No       | only `prefix` and `localization_base` are used          |
| Update metadata construction           | No       | no `DocMetadata`, `AgentCommand`, or profile literals   |
| Update roff helper calls               | No       | no `cargo_orthohelp` dependency or calls                |
| Review generated documentation         | No       | no generated docs; the `insta` snapshot is unchanged    |
| Adopt per-field environment parsers    | No       | no manual `CsvEnv` composition                          |
| Adopt structured output                | No       | no command metadata                                     |
| Adopt profile redaction                | No       | no profiles                                             |
| Adopt skill-manifest validation        | No       | no skill manifests                                      |
| Adopt the Cargo subcommand template    | No       | not a `cargo <name>` tool                               |
| Adopt Fluent isolation opt-out         | Deferred | additive; the default preserves existing output (D3)    |
| Review CLI spelling opt-outs           | No       | no `cli_long` or `cli_short` attributes                 |

_Table 1: Migration-guide applicability at the published head._

## Verification plan

### Abstract model

The migration preserves a finite command grammar and its localization mapping.
For each command `c` in `{map, validate, extract}` and each declared argument
`a`, the derive produces one `ArgLocalizationIds` record with `name`, `help_id`,
`long_help_id`, and `value_name_id`. The runtime localizer looks up
`args.<a>.help`, `args.<a>.long_help`, and `args.<a>.value_name` under the
command's base. The shipped catalogue declares exactly the `help` identifiers
plus each command's `about`; every other lookup misses and falls back to clap's
declared metadata.

The dependency model is a graph whose root requirement is
`ortho_config = "0.12.0"`, with `ortho_config_macros = 0.12.0` and
`ortho_l10n = 0.12.0` as owned children. The observable result is the
`Cargo.lock` contents and the inverse `cargo tree` output.

### Invariants and lemmas

- `INV-resolved`: the lockfile resolves `ortho_config`, `ortho_config_macros`,
  and `ortho_l10n` at exactly 0.12.0, and no other direct dependency changes
  owner or version.
- `INV-manifest`: `Cargo.toml` declares `ortho_config = "0.12.0"` with no
  features and no new direct dependency.
- `INV-ids-agree`: for every generated `ArgLocalizationIds` record,
  `help_id`, `long_help_id`, and `value_name_id` equal `message_id_for` for the
  `args.<name>.{help,long_help,value_name}` paths under the struct's base.
- `INV-fallback`: rendered short help and long help contain the catalogue about
  and help text for every argument, the argument's clap value name, and none of
  the Rust doc-comment text; missing `long_help` and `value_name` catalogue
  entries therefore fall back without erasing metadata.
- `INV-catalogue-exact`: the catalogue declares exactly the root about and
  long-about identifiers plus each command's about and argument `help`
  identifiers, with nothing stale.
- `INV-surface`: the structured command surface snapshot is byte-identical to
  the baseline.
- `INV-streams`: display requests exit 0 on standard output with empty standard
  error; usage errors and well-formed commands exit 2 with empty standard
  output and the documented standard error.
- `INV-localized-error`: a missing required operand still produces a localized
  diagnostic that names `<PROPOSAL>` and keeps Fluent's isolation marks while
  isolation remains enabled.
- `INV-docs`: the two imported files' SHA-256 digests equal the issue's values,
  and the retained historical guide is unchanged from the pre-migration file.
- `INV-applicability`: each migration-guide row has a documented decision of
  `applies` or `does not apply` with a reason, and every `applies` row has a
  test or gate that exercises it.

### Axioms (trusted, not verified here)

- `AXIOM-registry`: crates.io serves `ortho_config_macros 0.12.0` and
  `ortho_l10n 0.12.0`, and their contents match the v0.12.0 commit.
- `AXIOM-derive`: the `ortho_config` derive generates the documented constants
  and rejects duplicate normalized identifiers; the compile-time fixture pins
  the rejection, not a public error contract.
- `AXIOM-clap`: `clap` 4.6.10 parses, renders help, and reports errors as
  documented.
- `AXIOM-fluent`: Fluent interpolates the built-in clap diagnostics with
  U+2068 and U+2069 while isolation is enabled.
- `AXIOM-git`: the local bare clone's object `00d273c` is the published
  v0.12.0 commit; the tag object and commit are verified by `git cat-file`.

### Methods per obligation

- Obligation: `INV-resolved`, `INV-manifest`.
  Method: a contract test that parses `Cargo.toml` and `Cargo.lock` through
  capability handles, plus command evidence. Artefact:
  `tests/ortho_config_version.rs`, `cargo tree -i`, and
  `cargo metadata --locked`. Evidence:
  `cargo nextest run --test ortho_config_version` and the inverse trees.
  Non-vacuity: the test fails before the update (0.11.0 in both files); a
  seeded downgrade of one lockfile entry fails it again.
- Obligation: `INV-ids-agree`, `INV-catalogue-exact`.
  Method: `rstest` tables in `src/cli/tests/catalogue.rs` using the derive's
  constants and `message_id_for`. Artefact: new test
  `generated_argument_ids_name_help_long_help_and_value_name`, extending the
  existing catalogue completeness test. Evidence: focused nextest run.
  Non-vacuity: each of the three identifiers is asserted for every argument; a
  seeded change to one expected suffix fails. The existing completeness set
  would fail if the catalogue gained a stale entry.
- Obligation: `INV-fallback`.
  Method: semantic assertions on short and long help for each command, plus the
  existing users'-guide tested examples and binary BDD scenarios. Artefact: the
  extended `rendered_help_uses_catalogue_text_only` and new
  `rendered_help_keeps_clap_value_names`. Evidence: focused nextest run.
  Non-vacuity: every value name is asserted non-empty and present in the
  rendered help; removing a `value_name` from a declaration would fail the
  snapshot as well.
- Obligation: `INV-surface`.
  Method: the existing `insta` snapshot. Artefact:
  `src/cli/tests/snapshots/splitters__cli__tests__declaration__surface.snap`.
  Evidence: `cargo nextest run --lib -E 'test(/declaration/)'`; the snapshot
  must not change. Non-vacuity: any declaration change changes the snapshot.
- Obligation: `INV-streams`, `INV-localized-error`.
  Method: the existing `assert_cmd` end-to-end table and BDD scenarios, plus
  one in-process assertion on the localized missing-operand error. Artefact:
  `tests/cli/end_to_end.rs`, `tests/cli/bdd.rs`, and
  `localized_missing_argument_keeps_isolation_and_names_the_operand` in
  `src/cli/tests/catalogue.rs`. Evidence: `cargo nextest run --test cli` and
  the focused library run. Non-vacuity: the tables include display,
  usage-error, and well-formed cases; the new test would fail if isolation were
  disabled or the operand name disappeared.
- Obligation: `INV-docs`.
  Method: `sha256sum` and `git diff` evidence. Artefact:
  `docs/ortho-config-docs-provenance.md`. Evidence: digests match the
  provenance document. Non-vacuity: editing either imported file changes its
  digest; the retained guide is compared with
  `git show e2f9250cf3:docs/ortho-config-users-guide.md`.
- Obligation: `INV-applicability`.
  Method: a documented applicability table in the pull request, checked against
  the migration guide's rows. Artefact: `Outcomes & retrospective` and the
  pull-request body. Evidence: review of each row against the code search in
  `Context and orientation`. Non-vacuity: at least the derive and localization
  rows are marked applicable and have tests; the loader and discovery rows are
  marked inapplicable with the call-site search as evidence.

### Formal verification decision

No formal proof, model check, or property test is warranted. This change adds
no algorithm, state machine, arithmetic, or unsafe code; the behaviour under
test is a finite mapping over three commands and their declared arguments,
which a parameterized table covers exhaustively. The dependency graph is
checked by Cargo itself and by a small lockfile contract test. The only
open-ended input is third-party parser behaviour, which is treated as an axiom
and exercised at the process boundary.

### Suggested BDD features

The existing `tests/features/command_surface.feature` already covers the
observable command surface, help listing, usage errors, and documented help. No
new scenario is required; the migration adds no user-facing capability. The
localized diagnostic assertion is added as an in-process unit test rather than
a new feature file.

## Plan of work

### `EP-M1` release documentation imported with provenance

Assigned: `REQ-docs`, `REQ-history`; D1, D2.

1. Move the current `docs/ortho-config-users-guide.md` to
   `docs/ortho-config-v0-11-0-users-guide.md` without editing it.
2. Extract the two v0.12.0 files byte-for-byte from the local bare clone's
   commit `00d273c3bf3fa0b8009195c67be354df907c4a41` into
   `docs/ortho-config-users-guide.md` and
   `docs/ortho-config-v0-12-0-migration-guide.md`.
3. Verify both destinations with `sha256sum` against the issue's values.
4. Add `docs/ortho-config-docs-provenance.md` recording the tag resolution,
   source and destination paths, digests, the retained historical guide, and
   the relative-link mappings.
5. Update `docs/contents.md` and `docs/repository-layout.md` to index the
   current guide, migration guide, historical guide, and provenance record.
6. Run `make check-fmt` and `make markdownlint`; commit.

Red-green substitute for a documentation import: the red state is the missing
destination files and the failing digest check, and the green state is the
matching digests and passing Markdown gates. A seeded fault is a one-byte edit
to one imported file, which must fail `sha256sum`; revert it before committing.

### `EP-M2` dependency graph upgraded and migration audit tests added

Assigned: `REQ-upgrade`, `REQ-manifest`, `REQ-surface`, `REQ-applicability`,
`REQ-regression`; D3 to D6.

1. Red: add `tests/ortho_config_version.rs` and run it before changing the
   manifest; it must fail because `Cargo.toml` and `Cargo.lock` still name
   0.11.0. Record the failure. Add the catalogue audit tests and run them; they
   pass before and after the update, so they are regression guards rather than
   migration discriminators, which the plan records explicitly.
2. Change `Cargo.toml` to `ortho_config = "0.12.0"`.
3. Run `cargo update -p ortho_config --precise 0.12.0`, then inspect the lock
   diff and verify the three resolved versions with `cargo tree -i` and
   `cargo metadata --locked`.
4. Green: after the dependency update, the contract test passes.
5. Refresh the version-scoped comments in `tests/cli/compile_time.rs`,
   `tests/cli/ui/fail/duplicate_identifier.rs`, `docs/developers-guide.md`, and
   ADR-0001 to 0.12.0. Regenerate the compile-fail expectation only if the
   diagnostic changed, with `TRYBUILD=overwrite`, and review the diff.
6. Exercise the public binary boundary: run the existing end-to-end and BDD
   suites, plus the users'-guide examples.
7. Run `make check-fmt`, `make lint`, and `make test`; commit.

### `EP-M3` project documentation reconciled and delivery

Assigned: `REQ-docs`, `REQ-history`, `REQ-applicability`.

1. Update `docs/splitters-design.md` footnote 6 and
   `docs/developers-guide.md` footnote 3 to name v0.12.0, the imported
   migration guide, and the provenance record.
2. Reconcile `docs/contents.md` and `docs/repository-layout.md` with the final
   document set.
3. Record the migration-guide applicability decisions and the before/after
   dependency graph in this plan and the pull-request body.
4. Run the complete gate sequence sequentially: `make check-fmt`,
   `make markdownlint`, `make lint`, `make test`,
   `make test-workflow-contracts`, and `make nixie`.
5. Compare the baseline and migrated test inventories; explain every skip and
   any unavailable check.
6. Commit, push, open a draft pull request, request CodeRabbit review through
   `scrutineer`, clear concerns, and hand the draft to `pr-babysitting` for
   readiness and merge.

## Milestones and plateaus

- `EP-M1`: the repository carries the v0.12.0 release documents, their
  provenance, and the retained v0.11.0 guide; Markdown gates pass. Requirements:
  `REQ-docs`, `REQ-history`. Evidence: digest verification and
  `make check-fmt`/`make markdownlint`. Conformance check:
  - Imported bytes match the release; no prose edits.
  - Historical guide and completed ExecPlans are untouched.
  - No dependency or code change yet.
  Recovery: revert the documentation commit. Remaining: dependency upgrade.
  Compatibility: none.
- `EP-M2`: the lockfile resolves 0.12.0 and the migrated test suite passes,
  with the command surface unchanged. Requirements: `REQ-upgrade`,
  `REQ-manifest`, `REQ-surface`, `REQ-applicability`, `REQ-regression`.
  Evidence: inverse dependency trees, the contract test, focused tests, full
  gates. Conformance check:
  - No production behaviour change and no public API change.
  - The snapshot and users'-guide examples are unchanged.
  - Migration-guide applicability is recorded.
  Recovery: revert the manifest/lockfile and test commit together. Remaining:
  documentation reconciliation. Compatibility: none; the crate is pre-1.0 and
  the dependency is internal.
- `EP-M3`: documentation is current, all gates pass, and the draft pull
  request is delivered. Requirements: `REQ-docs`, `REQ-history`,
  `REQ-applicability`. Evidence: full gate logs, inventory comparison, PR.
  Conformance check:
  - Version references are consistent outside historical documents.
  - Provenance and link mappings are complete.
  - No unapproved dependency, interface, or trust-boundary change.
  Recovery: revert documentation commits independently. Remaining: merge and
  release, owned by the maintainer. Compatibility: none.

## Concrete steps

Run every command from the repository root. Set `set -o pipefail` before any
`tee` pipeline.

```plaintext
EP-M1 import and verify:
  C=00d273c3bf3fa0b8009195c67be354df907c4a41
  d=/path/to/ortho-config/bare.git
  git --git-dir="$d" show "$C:docs/users-guide.md" \
    > docs/ortho-config-users-guide.md
  git --git-dir="$d" show "$C:docs/v0-12-0-migration-guide.md" \
    > docs/ortho-config-v0-12-0-migration-guide.md
  sha256sum docs/ortho-config-users-guide.md \
    docs/ortho-config-v0-12-0-migration-guide.md
  -> cf9bfb6f... and 1df1d8a6...

EP-M2 red (before the manifest change):
  cargo nextest run --test ortho_config_version
  -> failure: the manifest and lockfile still name 0.11.0

EP-M2 update and focused runs:
  cargo update -p ortho_config --precise 0.12.0
  cargo tree -i ortho_config        -> ortho_config v0.12.0
  cargo nextest run --test ortho_config_version
  cargo nextest run --lib -E 'test(/cli::tests::catalogue/)'
  cargo nextest run --lib -E 'test(/cli::tests::declaration/)'

EP-M2 boundary runs:
  cargo nextest run --test cli

Gates after every milestone (sequential, never parallel):
  make check-fmt 2>&1 | tee "/tmp/check-fmt-splitters-${BR}.out"
  make markdownlint 2>&1 | tee "/tmp/markdownlint-splitters-${BR}.out"
  make lint 2>&1 | tee "/tmp/lint-splitters-${BR}.out"
  make test 2>&1 | tee "/tmp/test-splitters-${BR}.out"
  make test-workflow-contracts 2>&1 | tee "/tmp/workflow-contracts-splitters-${BR}.out"
  make nixie 2>&1 | tee "/tmp/nixie-splitters-${BR}.out"
```

Builds queue for compile slots through `build-limits-rustc`; a waiting build is
not hung. Gate logs live under `/tmp` and are named by branch.

## Validation and acceptance

- `cargo tree -i ortho_config` prints `ortho_config v0.12.0`, and the inverse
  trees for `ortho_config_macros` and `ortho_l10n` print 0.12.0 and no other
  version.
- `cargo metadata --locked` succeeds, proving the manifest and lockfile agree.
- `docs/ortho-config-users-guide.md` and
  `docs/ortho-config-v0-12-0-migration-guide.md` have the issue's SHA-256
  digests; `docs/ortho-config-v0-11-0-users-guide.md` is unchanged from the
  base revision.
- `cargo nextest run --all-targets --all-features --locked` passes with the
  same inventory as the baseline plus the new regression tests; any baseline
  skip is still skipped for the same reason.
- `splitters --help`, each subcommand's `--help`, and the users'-guide tested
  examples render exactly the baseline text.
- `splitters validate` still exits 2 with a usage diagnostic naming
  `<PROPOSAL>`; `splitters map` still exits 2 with
  `splitters map: not implemented yet`.
- `make check-fmt`, `make markdownlint`, `make lint`, `make test`,
  `make test-workflow-contracts`, and `make nixie` pass.
- The draft pull request records the documentation provenance, the
  before/after dependency graph, compiler and feature evidence, the
  migration-guide applicability decisions, the regression tests, and the exact
  validation commands and results.

Quality criteria:

- Tests: all baseline tests plus the new contract and audit tests pass.
- Verification: `INV-*` obligations are discharged as described above.
- Lint/typecheck: `make lint` passes with warnings denied.
- Performance: no runtime performance claim or benchmark is affected.
- Security: no new trust boundary, network call, or secret handling is added.

Quality method: run the gate sequence above and inspect the captured logs.

## Idempotence and recovery

Every step is re-runnable. The import overwrites the two destinations with the
same bytes and can be repeated safely. `cargo update` is idempotent once the
lockfile resolves 0.12.0. Test and gate runs are pure. Each milestone is one
commit, so reverting a milestone's commit restores the previous plateau. Seeded
faults are applied and reverted in the working tree and never committed; after
each, `git status --short` must show only intended changes. Snapshot updates go
through review; never accept an unchanged-contract snapshot blindly.

## Artefacts and notes

Baseline evidence (`2026-12-02, commit e2f9250cf3, clean tree`):

```plaintext
Baseline (2026-12-02, commit e2f9250cf3, clean tree):
  rustc 1.101.0-nightly (249c1e4e3 2026-11-05), LLVM 23.1.5
  cargo 1.101.0-nightly (3c747ea3e 2026-11-03)
  cargo-nextest 0.9.133
  resolved: ortho_config 0.11.0, ortho_config_macros 0.11.0,
    ortho_l10n 0.11.0 (both owned by ortho_config)
  cargo nextest list --all-targets --all-features -> 182 tests
    lib unit 45, cli 66, build_standard_contract 56,
    build_standard_backend 13, dev_build_footprint 2
  make check-fmt -> pass (18 files unchanged)
  make markdownlint -> pass (0 issues in 18 files)
  make lint -> pass (interrogate 100%, cargo doc, Clippy, Whitaker)
  make test -> pass: 182 passed, 0 skipped; doctests 2 passed,
    3 ignored (the derive-generated merge_from_layers examples)
  make test-workflow-contracts -> pass (CV-005 ok, 6 pytest passed)
  make nixie -> pass (all diagrams validated)
  failures: none; the 3 ignored doctests are generated by the
    OrthoConfig derive and are unrelated to this migration
```

Migration evidence (2026-12-02, head `2018a76` plus the M3 documentation):

```plaintext
red:    cargo nextest run --test ortho_config_version
        -> 2 failed: left ["0.11.0"], right ["0.12.0"]
update: cargo update -p ortho_config --precise 0.12.0
        -> ortho_config, ortho_config_macros, ortho_l10n 0.11.0 -> 0.12.0
           (26 unchanged dependencies)
green:  cargo nextest run --test ortho_config_version
        -> 2 passed
        cargo nextest run --lib -E 'test(/cli::tests::(catalogue|declaration)/)'
        -> 25 passed
final:  make check-fmt      -> 22 files unchanged
        make markdownlint   -> 22 files linted, 0 issues
        make lint           -> pass (interrogate 100%, doc, Clippy, Whitaker)
        make test           -> 191/191 passed, 0 skipped;
                               doctests 2 passed, 3 ignored
        make test-workflow-contracts -> CV-005 ok; 6 pytest passed
        make nixie          -> all diagrams validated
locked: cargo nextest run --all-targets --all-features --locked
        -> 191/191 passed, 0 skipped (compile_time 132.9s)
```

Tag resolution and document digests:

```plaintext
tag object 33317381aeab22b4639aa1733658b1c23e2baa2a
  -> commit 00d273c3bf3fa0b8009195c67be354df907c4a41
users-guide.md              cf9bfb6f8d1b51a6153cca43d1c3b11d1ce9078a62e1163e7d889772bd5e7eaf
v0-12-0-migration-guide.md  1df1d8a62835f0208af65ea88121fb4c6a8a2c174bfe1e8a679077a9d77447e1
```

Scratch format check before import and the repository gate after it:

```plaintext
mdtablefix --check ... -> 2 files left unchanged
make markdownlint -> 22 files linted, 0 issues
```

The scratch `markdownlint-cli2` invocation outside the Git root checked zero
files because the repository configuration ignores paths outside its Git root;
it is not used as evidence. The `make markdownlint` result is the gate evidence
and covers both imported documents.

Migration results and gate logs are added here as milestones complete.

## Interfaces and dependencies

Authorized dependency change:

- `ortho_config = "0.12.0"` (caret requirement, default features only) in
  `[dependencies]`. No other direct dependency changes.
- Transitive, owned by `ortho_config`: `ortho_config_macros 0.12.0` and
  `ortho_l10n 0.12.0`.
- Development dependencies are unchanged.

Public library surface: unchanged. `splitters::cli` keeps `Cli`, `Commands`,
`Invocation`, `MapArgs`, `ValidateArgs`, `ExtractArgs`, `localized_command`,
`try_parse_from`, `localization::help_localizer`, and the provisional
`dispatch` module.

Reuse policy: the existing `help_localizer()` remains the only localizer
constructor; the catalogue remains the only owner of user-facing help text;
`localized_command` remains the only command-tree constructor; tests continue
to use the shared `splitters_cmd` fixture for process-boundary checks and
`NoOpLocalizer` for in-process parsing.

## Revision note

- 2026-12-02: initial draft from issue #100, the upstream v0.12.0 changelog and
  migration guide, and repository reconnaissance. Revised before implementation
  after comparing the v0.11.0 and v0.12.0 sources: the consumed localizer and
  identifier APIs are unchanged, so the audit tests guard an existing contract
  rather than a new field set.
- 2026-12-02: CodeRabbit review fixes. The import commands now keep each
  redirection on the same logical command, the retained-guide check hashes both
  the base and working-tree copies, the provenance record says the upstream
  relative links are mapped rather than locally resolvable, and the `EP-M2` red
  step precedes the manifest change. Baseline evidence and the `EP-M1` outcome
  are recorded.
- 2026-12-02: `EP-M2` implemented. The red contract test failed against 0.11.0
  and passed after the targeted update; the definitive full gate passed 191/191
  tests with 0 skipped. One lint iteration fixed the new test's `doc_markdown`
  and `panic_in_result_fn` findings, and one formatting iteration fixed the
  ExecPlan table that `mdtablefix` rejected.
- 2026-12-02: `EP-M3` documentation reconciled and the final gate set passed:
  check-fmt, markdownlint, lint, 191/191 tests with 0 skipped, workflow
  contracts, and nixie. The developers' guide and design footnote link the
  v0.12.0 documents and provenance record, and the guide describes the new
  contract and audit tests. CodeRabbit reviewed `EP-M2` with zero findings.
- 2026-12-02: formal-review fixes. The provenance refresh procedure now
  updates every release-bound record together and retains the previous
  migration guide under its versioned name. Hosted CI and both assessments are
  green on `87671eb`, and PR #102 is ready.
- 2026-12-04: managed-review fix. The provenance record now preserves a
  release-specific mapping for the retained v0.12.0 migration guide's
  `users-guide.md` links, and the refresh procedure requires that mapping when
  a guide is retained. This is the only finding from the managed review of
  `2018045`.
- 2026-12-04: second managed-review fix. The retained-guide rule now covers
  every relative link, not only `users-guide.md`, and maps each to the same
  release's immutable upstream target. This is the only finding from the
  managed review of `edd18c6`.
