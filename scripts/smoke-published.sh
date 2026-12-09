#!/usr/bin/env bash
# Smoke test of the *published* crates: a throw-away project outside this
# workspace that depends only on crates.io, built and run for both backends.
#
#   scripts/smoke-published.sh [VERSION]      (default: the workspace version)
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
VERSION=${1:-$(cargo metadata --no-deps --format-version 1 --manifest-path "$ROOT/Cargo.toml" |
  python3 -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"]=="prism-ui"))')}
GPUI_KIT=$(sed -n 's/^gpui-kit = { version = "\(=[0-9.]*\)".*/\1/p' "$ROOT/Cargo.toml")

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

for backend in gpui-pre gpui-fast; do
  dir="$WORK/$backend"
  mkdir -p "$dir/src"
  # Same toolchain as the workspace (the throw-away project is outside it).
  cp "$ROOT/rust-toolchain.toml" "$dir/"
  cat > "$dir/Cargo.toml" <<TOML
[package]
name = "prism-smoke-${backend}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
prism-ui = { version = "=${VERSION}", default-features = false, features = ["${backend}"] }
gpui-kit = { version = "${GPUI_KIT}", default-features = false, features = ["${backend}"] }
TOML
  cat > "$dir/src/main.rs" <<'RS'
use prism_ui::platform::Backend;
use prism_ui::prelude::*;

/// Compiles the common UI surface (shell, sidebar, toolbar, controls, a
/// material surface); never rendered: this smoke test has no window.
struct Home;

impl Render for Home {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppShell::new()
            .sidebar(Sidebar::new("nav").section(SidebarSection::untitled().item(
                SidebarItem::new("home", "Home", IconName::House).selected(true),
            )))
            .toolbar(Toolbar::new("bar").title(Text::headline("Home")))
            .content(
                Surface::new("card", SurfaceRole::Card)
                    .child(Text::title("Hello, PRISM"))
                    .child(Button::new("go", "Continue").primary()),
            )
    }
}

fn main() {
    let _ = std::mem::size_of::<Home>();
    let expected = std::env::args().nth(1).expect("expected backend");
    let backend = Backend::current();
    assert_eq!(backend.name(), expected, "compiled against the wrong GPUI backend");

    for policy in [
        PerformancePolicy::Balanced,
        PerformancePolicy::Performance,
        PerformancePolicy::VisualFidelity,
    ] {
        let _ = PrismSettings::default()
            .language(VisualLanguage::Professional)
            .brand(Rgba::hex(0x0EA5E9))
            .performance_policy(policy);
    }
    let slugs: Vec<_> = VisualLanguage::ALL.iter().map(|l| l.slug()).collect();
    assert_eq!(slugs.len(), 4);
    println!("prism-smoke: {} ok, languages {slugs:?}", backend.name());
}
RS
  echo "== $backend: prism-ui =$VERSION from crates.io"
  (cd "$dir" && CARGO_TARGET_DIR="$WORK/target-$backend" cargo build --quiet)
  # Every prism-* crate must come from the registry, not from a path.
  (cd "$dir" && cargo metadata --format-version 1 | python3 -c '
import json, sys
pk = [p for p in json.load(sys.stdin)["packages"]
      if p["name"].startswith("prism-") and not p["name"].startswith("prism-smoke")]
names = sorted(p["name"] + " " + p["version"] for p in pk)
bad = [p["name"] for p in pk if not (p["source"] or "").startswith("registry+")]
assert len(pk) == 6 and not bad, "expected 6 registry crates, got %s (not from crates.io: %s)" % (names, bad)
print("   registry crates:", ", ".join(names))')
  "$WORK/target-$backend/debug/prism-smoke-$backend" "$backend"
done
echo "smoke-published: OK ($VERSION, gpui-pre and gpui-fast)"
