# Publishing to crates.io

Status for 0.2.0: **ready for a dry run, not published.** No release is cut
from this branch.

## Order
Crates must be published leaf-first, because `cargo publish` verifies each
crate against dependencies that already exist on crates.io:

1. `prism-tokens` (depends on `gpui-kit-material-color`, already on crates.io)
2. `prism-motion`
3. `prism-platform`
4. `prism-materials`
5. `prism-components`
6. `prism-ui`

`prism-gallery` and `prism-lab` are `publish = false`.

## What CI verifies
- `cargo package` + `cargo publish --dry-run` for the crates whose
  dependencies are all on crates.io today (`prism-tokens`; `prism-platform`
  also packages locally).
- `cargo package --list` for every publishable crate (manifest, readme,
  license and included files are valid).
- `cargo-semver-checks` for `prism-tokens` and `prism-motion` against `main`.
- `cargo deny` for licenses, sources and advisories.

## Checklist before a real release
- [ ] `CHANGELOG.md` section dated, version bumped in `[workspace.package]`
      and in the internal `[workspace.dependencies]` entries.
- [ ] CI green on macOS for both backends (Windows and Linux deferred).
- [ ] Publish in the order above, waiting for each crate to appear in the
      index before the next.
- [ ] Tag `vX.Y.Z` on the merge commit.

## Features consumers see
Each GPUI-facing crate has `gpui-pre` (default) and `gpui-fast`; exactly
one must be enabled (ADR 0012). `prism-tokens` and `prism-motion` have no
GPUI dependency and no backend features.
