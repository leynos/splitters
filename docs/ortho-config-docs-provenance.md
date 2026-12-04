# OrthoConfig documentation provenance

This document records the origin, checksums, and relative-link mappings for the
OrthoConfig reference documents vendored under `docs/`. The imported files are
byte-for-byte copies of their upstream sources, so this record maps their links
rather than editing the text.

## Current import

The annotated tag `v0.12.0` is the tag object
`33317381aeab22b4639aa1733658b1c23e2baa2a`, which resolves to commit
`00d273c3bf3fa0b8009195c67be354df907c4a41`. Both files were extracted with
`git show <commit>:<path>`, and their SHA-256 digests match the release:

- `docs/users-guide.md` is imported as
  `docs/ortho-config-users-guide.md`, SHA-256
  `cf9bfb6f8d1b51a6153cca43d1c3b11d1ce9078a62e1163e7d889772bd5e7eaf`.
- `docs/v0-12-0-migration-guide.md` is imported as
  `docs/ortho-config-v0-12-0-migration-guide.md`, SHA-256
  `1df1d8a62835f0208af65ea88121fb4c6a8a2c174bfe1e8a679077a9d77447e1`.

Verify the import from the repository root:

```sh
sha256sum docs/ortho-config-users-guide.md \
  docs/ortho-config-v0-12-0-migration-guide.md
```

The command must print the two digests above. Import a later release as one
change that updates every release-bound record together:

- extract the new tag's user's guide over
  `docs/ortho-config-users-guide.md` and replace its digest;
- retain the previous migration guide under its existing versioned name,
  import the new guide as
  `docs/ortho-config-v<major>-<minor>-<patch>-migration-guide.md`, add a link
  to it in `docs/contents.md` and the historical-guide list, and record a
  release-specific mapping for every relative link in the retained guide,
  including its `users-guide.md` links to the tagged upstream users' guide;
- replace the recorded tag object, commit, digests, and relative-link
  mappings for the new release.

Never edit the vendored prose. A new import that leaves the tag object, commit,
or link mappings at the previous release, or that overwrites the previous
migration guide, is incomplete.

## Historical guides

- `docs/ortho-config-v0-11-0-users-guide.md` is the guide imported from
  OrthoConfig tag `v0.11.0` at commit `742ed58`. It is retained so a reader
  migrating from v0.11.0 keeps the guide that describes that release. Its
  external links were rewritten to absolute upstream URLs when it was first
  imported. Its SHA-256 digest is
  `eddafbade03dd2261cfcc9944cff06dcda28f18fca1d518728d82e96a12a1a82`, the same
  content the default branch carried before the v0.12.0 import.
- `docs/ortho-config-v0-12-0-migration-guide.md` is the v0.12.0 migration
  guide. Every relative link in it maps to the same release's immutable
  upstream target: its `users-guide.md` links map to
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/users-guide.md>,
  and its `adrs/...` and `cargo-orthohelp-api-guide.md` links map to the same
  commit's paths. None of them maps to the Splitters guide or to a later
  release. A later import keeps that release-specific mapping rather than
  repointing the retained guide at the new current targets.

Historical guides are not updated when a new release is imported. Their links
name the release they describe. Verify that the retained guide was not edited
by hashing both the default-branch copy and the working-tree copy:

```sh
git show e2f9250cf3:docs/ortho-config-users-guide.md | sha256sum
sha256sum docs/ortho-config-v0-11-0-users-guide.md
```

Both commands must print the digest above.

## Relative-link mappings

The current import keeps the upstream relative links so its bytes match the
release, which means those links do not resolve as written in this repository.
This section maps each upstream relative target either to the local document
that holds the same content or to the immutable upstream location. Where a
target appears with an anchor, the anchor belongs to the mapped destination.

Two cross-references need a renamed local target:

- `v0-12-0-migration-guide.md` in the user's guide maps to
  `docs/ortho-config-v0-12-0-migration-guide.md`; the unprefixed name does not
  exist locally.
- `users-guide.md` in the current migration guide would resolve to the
  Splitters user's guide, not the OrthoConfig guide. While
  `docs/ortho-config-v0-12-0-migration-guide.md` is the current import, read it
  as `docs/ortho-config-users-guide.md`; once the guide is retained and a later
  release is current, use the release-specific mapping in `Historical guides`.

Every other relative target maps to the immutable upstream commit:

- `adrs/adr-0004-cargo-external-subcommand-entry-point.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/adrs/adr-0004-cargo-external-subcommand-entry-point.md>
- `adrs/adr-0029-windows-path-shapes-in-injected-working-directories.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/adrs/adr-0029-windows-path-shapes-in-injected-working-directories.md>
- `cargo-orthohelp-api-guide.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/cargo-orthohelp-api-guide.md>
- `cargo-orthohelp-design.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/cargo-orthohelp-design.md>
- `developers-guide.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/developers-guide.md>
- `v0-9-0-migration-guide.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/v0-9-0-migration-guide.md>
- `v0-10-0-migration-guide.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/v0-10-0-migration-guide.md>
- `v0-11-0-migration-guide.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/v0-11-0-migration-guide.md>
- `../CHANGELOG.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/CHANGELOG.md>
- `../README.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/README.md>
- `../examples/hello_world/`:
  <https://github.com/leynos/ortho-config/tree/00d273c3bf3fa0b8009195c67be354df907c4a41/examples/hello_world>
- `../ortho_l10n/README.md`:
  <https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/ortho_l10n/README.md>

Anchors are not listed separately because they belong inside the mapped
destination; for example, `v0-12-0-migration-guide.md#update-subcommand-bounds`
maps to the `Update subcommand bounds` heading of the local migration guide.
