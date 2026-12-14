# PRISM UI brand

<p><img src="logo/prism-ui-horizontal.svg" alt="PRISM UI" height="56"></p>

**The PRISM rhombus cut into three faces.** An off-centre edge splits the light differently on each face, the way glass splits light. It keeps the ◇ PRISM always used and gives it volume and material.

This folder is the single source of PRISM UI's identity. Use these files as they are; do not redraw, re-space or
recolour them. Full guidelines: [guidelines.pdf](guidelines.pdf).

## Logo and app icon

The **logo** (`logo/`) is a flat vector: one or two flat colours, no effects. It must hold at 16 px and in one colour.
The **app icon** (`app-icon/`) is a separate artwork for the Dock, the taskbar and launchers. It may use depth, light and
glass. Never use the app icon as a logo, and never add the app icon's effects to the logo.

| Use | File |
|---|---|
| Light background | `logo/prism-ui-horizontal.svg` · `png/prism-ui-horizontal-1200.png` |
| Dark background | `logo/prism-ui-horizontal-dark.svg` · `png/prism-ui-horizontal-dark-1200.png` |
| One colour | `logo/prism-ui-horizontal-black.svg` · `logo/prism-ui-horizontal-white.svg` |
| Stacked | `logo/prism-ui-vertical.svg` · `logo/prism-ui-vertical-dark.svg` |
| Symbol only | `logo/prism-ui-symbol.svg` (and `-dark`, `-black`, `-white`) |
| 16–24 px | `logo/prism-ui-symbol-small.svg` · `logo/prism-ui-symbol-small-dark.svg` · `web/favicon.svg` (adapts to dark mode) |
| Wordmark only | `logo/prism-ui-wordmark.svg` · `logo/prism-ui-wordmark-white.svg` |
| macOS | `app-icon/AppIcon.icns` |
| Windows | `app-icon/prism-ui.ico` |
| Linux | `app-icon/linux/<size>/apps/prism-ui.png` (hicolor) · `app-icon/linux/scalable/apps/prism-ui.svg` |
| Web | `web/favicon.svg` · `web/favicon.ico` · `web/apple-touch-icon.png` · `web/icon-192.png` · `web/icon-512.png` |
| Social | `social/github-social-preview.png` (1280×640) · `social/og-image.png` (1200×630) |

## Clear space and minimum size

- Clear space on every side: **one cap height** of the wordmark.
- Smallest horizontal logo: **24 px** tall on screen, **8 mm** in print. Below that, use the symbol.
- Smallest symbol: **16 px**, using `prism-ui-symbol-small.svg` where it exists.

## Colour

| Role | HEX | RGB | Use |
|---|---|---|---|
| Shade indigo | `#2B2F7A` | 43, 47, 122 | The shaded face. |
| Lit cyan | `#8FD3F5` | 143, 211, 245 | The lit face. |
| Mid blue | `#4C6FD6` | 76, 111, 214 | The third face. |
| Graphite | `#1A1C22` | 26, 28, 34 | Wordmark on light grounds. |
| Glass white | `#F2F4F7` | 242, 244, 247 | Wordmark on dark grounds. |

PRISM UI is the visual authority for components, tokens and materials; these colours identify the brand and are not UI tokens.

## Typography

The wordmark is **Archivo** (wdth 118 · wght 600 · tracking +100), outlined into paths. Archivo is licensed under the
[SIL Open Font License 1.1](https://openfontlicense.org/), which allows its use in a logo. Use Archivo (text cut, width 100)
for brand documents. Product interfaces use the system font through PRISM UI.

## Do not

- Do not fill the seams: without them it is a playing-card diamond.
- Do not add a spectrum gradient to the logo; light and depth belong to the app icon.
- Do not stretch the rhombus or straighten its off-centre edge.
- Do not stretch, rotate, outline or add effects to the logo, or place it on a ground with less than 3:1 contrast.

## Ecosystem

PRISM UI is one of four products that share a construction: one 100-unit grid, angles of 0/30/45/90°, solid shapes
with no strokes, Archivo wordmarks and one app-icon material. FORJEN, MOTIVE, AEGIS and PRISM UI each keep their
identity in their own repository.
