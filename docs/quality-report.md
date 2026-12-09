# Quality report — PRISM UI 0.3.0

Release gates, run on 2026-12-09 on the certification machine (Apple
Silicon, macOS 27.2.1, Rust 1.100.1, gpui-kit 0.13.0, gpui-pre 0.3.16 and
gpui-fast 0.1.22) after the last two fixes (strict perf gate coverage,
accounting of failed composition releases). Earlier evidence is not
repeated: the 565-run lab is in [benchmarks-0.3.md](benchmarks-0.3.md).

| Gate | gpui-pre | gpui-fast |
|---|---|---|
| `cargo fmt --all -- --check` | pass | — |
| `cargo clippy --workspace --all-targets -D warnings` | pass | pass |
| `cargo test --workspace` | pass | pass (`prism-platform`: 14 tests, incl. the 9 release-ledger tests) |
| `python3 -m unittest discover -s scripts` | 17 tests (perf gate strictness) | — |
| `native_lifecycle` (real window) | — | pass: 600 frames, RSS +1.8 MB |
| `native_stress` (real windows) | — | pass twice: everything released in 3.5 and 31.6 ms, IOSurfaces back below warm-up |
| `perf_gate.py --strict --min-runs 3`, frozen reference against itself (complete coverage; a fresh lab run was not repeated, the 0.3 evidence is reused) | PASS | PASS |
| `cargo publish --workspace --dry-run` (6 crates, dependency order) | pass | — |
| CI (`ci.yml`) | see the PR; required jobs listed in the release notes | |

The two fixes of this release are covered by tests:

- `scripts/test_perf_gate.py`: a strict run fails on a missing scenario,
  backend, idle or release measurement, metric, kit stack, reference metric
  or run that evaluated nothing; a complete run passes; without `--strict`
  the same gaps are reported as `not measured`.
- `crates/prism-platform/src/release_ledger.rs`: a surface whose removal
  fails stays counted until it is released, retries back off and are
  bounded, an exhausted surface is released by the next flush, a fresh
  surface is never starved, and failure counts saturate. The ledger is
  plain data, so these run on every platform. A real window cannot be made
  to refuse a removal, so the path that connects the ledger to AppKit
  surfaces is covered by `native_lifecycle` and `native_stress`
  (the no-failure path) and by review.

---

# Quality report — PRISM UI 0.2.0

Recorded 2026-12-09 on the same machine (Apple Silicon, macOS 27.2.1, Rust
1.100.1, gpui-kit 0.13.0) on both backends: gpui-pre 0.3.16 (default) and
gpui-fast 0.1.22 (`CARGO_TARGET_DIR=target/fast`).

| Gate | gpui-pre | gpui-fast |
|---|---|---|
| `cargo fmt --all --check` | pass | — |
| `cargo clippy --workspace --all-targets -D warnings` | pass, 0 warnings | pass, 0 warnings |
| `cargo test --workspace` | pass, every suite (prism-tokens 19 tests) | pass, same counts |
| `native_lifecycle` | pass: 600 frames, 1250 native renders, RSS +0.4 MB | pass, RSS +0.5 MB |
| `cargo deny check` | advisories, bans, licenses, sources ok | — |
| `cargo package` dry-run | prism-tokens, prism-platform package; crates depending on unpublished siblings package once those are on crates.io (see [publishing.md](publishing.md)) | — |
| Comparative lab | 232 runs, see [benchmarks-0.2.md](benchmarks-0.2.md) | same |

Visual and interactive evidence from real capture and live input (Computer
Use, macOS accessibility API), all under `evidence/0.2/`:
- Token Playground with SF Symbols, the Acme custom language, and dark mode
  (`gallery-playground-*.png`); HCT before and after; glass composition on
  gpui-fast.
- All five overlay roles (`overlay-*-pre.png`). Popover text input, Escape,
  click-outside dismissal, menu choice and focus return were driven live.
  A menu on the secondary display (`overlay-menu-secondary-display-pre.png`).
- Wheel scrolling over native glass on both backends
  (`scroll-over-native-*`). Live Reduce Transparency toggle
  (`live-reduce-transparency-on-fast.jpg`; setting restored afterwards).
- Accessibility tree via the macOS AX API. That check found unlabelled
  overlay menu and palette rows, now fixed. No spoken VoiceOver pass.
- Defects found and fixed during capture: SF Symbols painting late, the
  status banner clipping instead of wrapping, extra space in the menu, and
  stale "Liquid Glass" copy.

---

# Quality report — PRISM UI 0.1.0

Recorded 2026-12-08 on one machine: MacBook (Apple Silicon, aarch64), macOS
27.2.1, Rust 1.100.1, gpui-kit 0.13.0 (gpui-pre 0.3.16). Every number below
came from a run on this machine. Nothing was run on Windows or Linux: the CI
workflow for them exists but has not been executed yet (see
[platform-matrix.md](platform-matrix.md)).

## Gates

| Gate | Command | Result |
|---|---|---|
| Format | `cargo fmt --all --check` | pass |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | pass, 0 warnings |
| Unit + doc tests | `cargo test --workspace` | pass (counts below) |
| Behavior / accessibility | `cargo test -p prism-components --test ui` | 8 / 8 pass |
| Visual regression | `cargo test -p prism-components --test rendering` | 8 / 8 goldens match |
| Native lifecycle | `cargo test -p prism-components --test native_lifecycle` | pass |
| Licenses / advisories / bans / sources | `cargo deny check` | all four ok |
| Benchmarks | `cargo bench -p prism-ui --bench core` | below |
| Cross-check (tokens, motion) | `cargo check --target x86_64-pc-windows-msvc / x86_64-unknown-linux-gnu` | pass |
| Cross-check (GPUI crates) | — | not possible from macOS (needs llvm-rc / Wayland libraries); left to CI |

### Test counts

| Crate / suite | Tests |
|---|---|
| prism-tokens | 18 (includes WCAG contrast gate over 4 languages × 2 modes × 2 contrast levels) |
| prism-motion | 6 |
| prism-materials | 8 |
| prism-platform | 3 |
| prism-components `ui` | 8: clicks change state in every language; disabled controls; roles and accessible names; keyboard toggling; state survives a language switch; geometry differs by language; pagination slots; chip remove button |
| prism-components `rendering` | 8 golden images (4 languages × light/dark, 560×420), plus determinism and every-pair-differs checks |
| prism-components `native_lifecycle` | 1 (real window) |
| doc tests | pass |

### Visual regression

Goldens live in `crates/prism-components/tests/golden/`. A render must be
identical on two passes, then match its golden (per-channel tolerance 3, at
most 0.1% of pixels). Every language/mode pair must differ from every other.
Goldens were re-recorded after the review fixes (kbd radius from tokens,
darker solid warning/info badges) and checked by eye.

### Native lifecycle

A real AppKit window churns Glass, Clear Glass, Vibrant, Translucent and Solid
surfaces for 600 frames, changing language and light/dark every 40 frames:

> 600 frames, 1250 native surface renders, max RSS grew 0.8 MB after warm-up

### Benchmarks (criterion, release)

| Benchmark | Time |
|---|---|
| Resolve full token set (per language) | 2.8–4.3 µs |
| Resolve a material | 4–7 ns |
| Spring value | 2.9 ns |
| Animated value | 6.8 ns |

Token resolution runs only when the theme changes, not per frame.

### Gallery frame times (release, 120 Hz display)

| Page | First frame | p50 | p99 | Max |
|---|---|---|---|---|
| Dashboard | 239–571 ms | 8.33 ms | 27–44 ms | 59–106 ms |
| Workspace (50k-line log, editor) | 140 ms | 8.30 ms | 28.6 ms | — |
| Data | 221 ms | — | — | — |
| Materials | 219 ms | — | — | — |

p50 is vsync-bound. The p99 outliers are first-use shader and atlas work.
Dashboard RSS was about 116 MB.

## Independent review

A reviewer with no part in writing the code read the diff. All 12 findings
were fixed; each was checked in the running Gallery or by a test.

| # | Severity | Finding | Fix | Verified by |
|---|---|---|---|---|
| 1 | High | Native glass swallowed hover, clicks and page scroll | Shield above the native view; `Surface::scroll_passthrough` | Reproduced in the Gallery (page did not scroll over glass); scrolls after the fix |
| 2 | Medium | Native view showed the desktop while lagging during resize/scroll | `NativeView::set_background(backing)` | Code review |
| 3 | Medium | Accessibility setting changes were never re-read | Re-sync on window activation; docs corrected | Code review; limitation 13 |
| 4 | Medium | Focus ring invisible on accent fills; width clamped | Two-tone shadow ring at token width | Visual check |
| 5 | Medium | Chip remove control not reachable by keyboard / VoiceOver | Labelled `base::Button` | `chip_remove_is_a_labelled_button` |
| 6 | Low | Missing set position / group roles | Sidebar position-in-set; segmented `RadioGroup` | Code review (container roles are not observable in the test layer) |
| 7 | Low | Literal durations, radii, white | `loop_period`, `chip_radius`, `checkbox_radius`, `knob` tokens | Goldens re-recorded |
| 8 | Low | `NativeBackdrop::kind` reported a refused kind | Only stored when applied | Code review |
| 9 | Low | `Capabilities::detect` doc did not match behavior | Doc rewritten | — |
| 10 | Medium | Light warning/info solid badges 4.31 / 4.44:1 | `base` adjusted to 4.5:1 (7:1 high contrast); test tightened from 3.0 to 4.5 | prism-tokens contrast test |
| 11 | Low | Broken link; docs claimed native glass unconditionally | This report; docs say "where realized" | — |
| 12 | Low | `LogView` re-filtered 50k lines every frame | Cache keyed by buffer identity and level | Code review |

## Not verified

- Windows and Linux: never executed; CI is configured but has not run.
- VoiceOver end-to-end: accessibility metadata is checked through GPUI's test
  observation layer only.
- macOS versions before 26 (vibrancy fallback): not run on such a machine.
- semver checks run in CI only and have no baseline before the first
  crates.io release.
