Current release: **0.5.0**, 2026-12-25 (Liquid Glass like a native app),
from the `v0.5.0` tag. 0.4.0 was published on 2026-12-14 (visual excellence;
added `prism-visual`, the seventh crate) from `v0.4.0`. 0.3.1 and 0.3.0
were published on 2026-12-09 from their tags; each was verified with
`scripts/smoke-published.sh` on both backends.
Publishing needs a crates.io API token (see **Credentials**). crates.io
rate-limits *new* crates (a burst of 5): the first publication stopped at
`prism-ui` with HTTP 429 and was retried at the time the error gave. New
versions of existing crates are not affected.

## Crates and order
Crates are published leaf-first, because crates.io builds each one against
dependencies that already exist in its index:

1. `prism-tokens` (depends on `gpui-kit-material-color`, on crates.io)
2. `prism-motion`
3. `prism-platform` (depends on `gpui-kit`, on crates.io)
4. `prism-materials`
5. `prism-components`
6. `prism-ui`
7. `prism-visual` (new in 0.4.0; headless capture and audit)

`prism-gallery` and `prism-lab` are `publish = false`.

## Credentials
A crates.io API token with the `publish-new` and `publish-update` scopes
(none of the six names existed on 2026-12-09). The token never goes in the
repo or in chat. Either:

```bash
cargo login            # prompts for the token and writes ~/.cargo/credentials.toml
# or, for one shell only:
read -rs CARGO_REGISTRY_TOKEN && export CARGO_REGISTRY_TOKEN
```

## Publish
From a clean checkout of the release tag:

```bash
git checkout vX.Y.Z
scripts/publish-crates.sh            # dry run: verifies all seven, uploads nothing
scripts/publish-crates.sh --execute  # publishes, in order, waiting for the index
```

The script publishes with `cargo publish --workspace` (cargo orders the
crates by dependency and waits for each to appear in the index) and then
verifies every crate resolves from crates.io. Publishing is irreversible:
a version can be yanked but never replaced.

## Verify from crates.io
`scripts/smoke-published.sh` creates a throw-away project outside the
workspace that depends only on the published crates, for both backends,
builds it and runs a headless check:

```bash
scripts/smoke-published.sh X.Y.Z
```

## What CI verifies
- `cargo publish --workspace --dry-run`: package, unpack and build every
  publishable crate against its siblings, in dependency order.
- `cargo-semver-checks` for `prism-tokens` and `prism-motion` against the
  PR's base commit (no crates.io baseline existed before 0.3.0; from 0.3.1
  it compares with the published crates).
- `cargo deny` for licenses, sources and advisories.
- `scripts/test_perf_gate.py`: the release performance gate's own tests.

## Checklist for a release
- [ ] `CHANGELOG.md` section dated; version bumped in `[workspace.package]`
      and in the internal `[workspace.dependencies]` entries.
- [ ] CI green (macOS, Windows, Ubuntu; both backends).
- [ ] Quality gates in `AGENTS.md` pass locally; on a quiet Mac,
      `scripts/perf_gate.py --strict --min-runs 3` on a fresh lab run.
- [ ] Merge to `main`, tag `vX.Y.Z` on the merge commit, GitHub Release.
- [ ] `scripts/publish-crates.sh --execute`, then `scripts/smoke-published.sh`.

## Features consumers see
Each GPUI-facing crate has `gpui-pre` (default) and `gpui-fast`; exactly
one must be enabled (ADR 0012). `prism-tokens` and `prism-motion` have no
GPUI dependency and no backend features.
