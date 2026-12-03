# Releasing

1. Make sure `main` is green.
2. Bump `version` in `[workspace.package]` in `Cargo.toml`.
3. Preview the changelog with `git cliff --unreleased`, then move the
   `[Unreleased]` entries in `CHANGELOG.md` under the new version and date.
4. Commit as `release: vX.Y.Z`, tag `vX.Y.Z`, push the tag.
5. Create the GitHub release from the tag, with the changelog section as notes.

Pre-built binaries and a crates.io publish are not automated yet (see
ISSUES.md).
