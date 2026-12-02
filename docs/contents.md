# Documentation contents

[Documentation contents](contents.md) is the index for the project documents.

## User documentation

- [User's guide](users-guide.md) explains how operators run the declared
  commands, how to read the current exit status, and where configuration will
  come from.

## Project design and planning

- [Splitters design](splitters-design.md) explains the architecture and command
  contracts.
- [Roadmap](roadmap.md) sequences implementation work and defines its
  acceptance criteria.
- [Architectural decision records](adrs/) record significant design decisions;
  [ADR-0001](adrs/adr-0001-command-line-declaration-and-help-text-conventions.md)
  covers the command-line and help-text conventions.
- [Execution plans](execplans/) record the approved plans for delivery work.

## Contributor guidance

- [Developer's guide](developers-guide.md) describes the maintainer workflows
  and project conventions.
- [Repository layout](repository-layout.md) describes the top-level paths and
  their responsibilities.
- [Documentation style guide](documentation-style-guide.md) defines the
  documentation structure, naming, and writing conventions.
- [Scripting standards](scripting-standards.md) records repository standards
  for scripts.
- [Complexity anti-patterns and refactoring strategies](complexity-antipatterns-and-refactoring-strategies.md)
  describes code smells and practical refactoring responses.

## Configuration reference

- [OrthoConfig user's guide](ortho-config-users-guide.md) explains the
  configuration library used by the Splitters command line.
- [OrthoConfig v0.12.0 migration guide](ortho-config-v0-12-0-migration-guide.md)
  records the changes between OrthoConfig v0.11.0 and v0.12.0.
- [OrthoConfig v0.11.0 user's guide](ortho-config-v0-11-0-users-guide.md) is the
  retained guide for the previous release.
- [OrthoConfig documentation provenance](ortho-config-docs-provenance.md)
  records the origin, checksums, and relative-link mappings for these imports.

## Testing guides

- [Reliable testing through dependency injection](reliable-testing-in-rust-via-dependency-injection.md)
  describes testable Rust designs without process environment mutation.
- [Rust doctest dry guide](rust-doctest-dry-guide.md) covers executable and
  non-executable Rust documentation examples.
- [Rust testing with rstest fixtures](rust-testing-with-rstest-fixtures.md)
  explains fixture-based Rust tests.
- [rstest-bdd user's guide](rstest-bdd-users-guide.md) documents the vendored
  behaviour-driven testing library.
