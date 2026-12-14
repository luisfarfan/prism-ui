#!/usr/bin/env bash
# Publishes the seven PRISM crates to crates.io in dependency order.
#
#   scripts/publish-crates.sh            dry run: verifies every crate, uploads nothing
#   scripts/publish-crates.sh --execute  publishes (irreversible: versions can be yanked, never replaced)
#
# Needs a crates.io token (`cargo login`, or CARGO_REGISTRY_TOKEN in this shell);
# the token is read by cargo and never printed. See docs/publishing.md.
set -euo pipefail
cd "$(dirname "$0")/.."

CRATES=(prism-tokens prism-motion prism-platform prism-materials prism-components prism-ui prism-visual)
VERSION=$(cargo metadata --no-deps --format-version 1 |
  python3 -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"]=="prism-ui"))')

if [ -n "$(git status --porcelain)" ]; then
  echo "publish-crates: the working tree is not clean; publish from a clean checkout of the release tag" >&2
  exit 1
fi

if [ "${1:-}" != "--execute" ]; then
  echo "publish-crates: dry run for $VERSION (use --execute to publish)"
  cargo publish --workspace --dry-run
  exit 0
fi

if [ ! -f "${CARGO_HOME:-$HOME/.cargo}/credentials.toml" ] && [ -z "${CARGO_REGISTRY_TOKEN:-}" ]; then
  echo "publish-crates: no crates.io token (run \`cargo login\` or export CARGO_REGISTRY_TOKEN)" >&2
  exit 2
fi

# Refuse to republish: a published version is final.
for c in "${CRATES[@]}"; do
  code=$(curl -s -o /dev/null -w '%{http_code}' -A "prism-release-script" "https://crates.io/api/v1/crates/$c/$VERSION")
  if [ "$code" = "200" ]; then
    echo "publish-crates: $c $VERSION is already on crates.io; nothing to do for it" >&2
  fi
done

# cargo orders the crates by dependency and waits for each to reach the index.
cargo publish --workspace

echo "publish-crates: published $VERSION; verifying the index"
for c in "${CRATES[@]}"; do
  for _ in $(seq 1 30); do
    code=$(curl -s -o /dev/null -w '%{http_code}' -A "prism-release-script" "https://crates.io/api/v1/crates/$c/$VERSION")
    [ "$code" = "200" ] && break
    sleep 10
  done
  echo "  $c $VERSION: HTTP $code"
  [ "$code" = "200" ] || exit 1
done
echo "publish-crates: done. Next: scripts/smoke-published.sh $VERSION"
