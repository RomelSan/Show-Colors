# show-colors

`show-colors.exe` is a Windows Terminal **theme inspection tool**. It prints
colors as live ANSI palette indexes, renders a compact color/style card, and
draws two familiar application layouts with them. The palette and the two
application views never substitute RGB values, so what you see there is painted
by the Windows Terminal color scheme that is currently active in that window.

The `styles` card additionally reads the active profile's scheme metadata
(foreground, selection background, cursor color) so its style samples can show
those real values.

It is a visual tool, not a theme editor or a contrast linter. It does not change
the active theme, load arbitrary theme files, or grade a palette for you.

## What it shows

```text
show-colors.exe -c                  palette cards for the active theme
show-colors.exe styles              compact colors-and-styles card
show-colors.exe htop [--colors 16|256]
show-colors.exe mc   [--colors 16|256]
```

- **`-c`** is the equivalent of the old ColorTool color table: a compact view of
  the 16 live ANSI roles, with a background swatch and foreground text sample
  for each. Base and bright variants sit side by side when the window is at
  least 75 columns wide.
- **`styles`** is a screenshot-like sampler in the style of the reference
  `show-colors` card: a theme-color ribbon, two rows of numbered 0–15 swatches,
  and samples for bold, normal/bright colors, underline, selection, and cursor.
- **`htop`** draws an htop-like monitor with CPU/memory/swap meters, a process
  table, selection, function-key bar, and an optional sort dialog.
- **`mc`** draws a Midnight Commander-like two-panel file manager with file-type
  highlights, selection, menu and function-key bars, a hint/prompt area, and an
  optional Copy dialog.

The htop and mc views are static test fixtures, not wrappers for the real
programs. Their data is invented. Their purpose is to put the theme's colors
into the same kinds of foreground/background combinations those applications
use.

## Styles card

```powershell
.\dist\show-colors.exe styles
```

This is a non-interactive card printed above the next shell prompt:

1. **Theme ribbon** — twelve chromatic slots (red, yellow, green, cyan, blue,
   magenta, then their bright variants) spread across the card width. It is a
   stepped, theme-colored ribbon, not a smooth RGB gradient.
2. **Swatches 0–15** — solid blocks colored by each slot's background SGR code,
   with the numerical index centered beneath each block. On wide terminals the
   card is capped at **80 columns**, producing eight blocks per row that are
   **8 cells wide with 2-cell gaps**. It does not stretch with the window. As
   the card narrows below 64 columns it uses four swatches per row, and below
   32 it uses two.
3. **Style samples** — `bold`; `normal bright` pairs using red 1/9 and green
   2/10; `underline`; `selection`; and `cursor`.

At a card width of 79 columns and wider the style samples sit on one line.
Narrower outputs wrap at group boundaries under the `Styles:` label. The
renderer clamps extremely narrow windows to 24 columns, so the terminal may wrap
the card itself.

The palette ribbon and swatches always stay inside the live 16-color palette.
The style samples use live ANSI palette slots plus scheme metadata when it can
be resolved:

- **`bold`** uses the scheme's real foreground with SGR bold. It is emitted as a
  truecolor foreground so Windows Terminal renders actual bold weight even when
  the profile is set to "intense text = bright colors only"; under that setting
  a plain ANSI bold would silently lose its weight. Without resolved metadata,
  it falls back to SGR bold on the default foreground.
- **`normal` / `bright`** use the base and bright palette slots directly; the
  sample does not assume bold and brightness are equivalent.
- **`underline`** uses SGR underline on the default foreground.
- **`selection`** uses the scheme's real `selectionBackground` and foreground.
- **`cursor`** ends with a solid block in the scheme's real `cursorColor` (or the
  foreground when `cursorColor` is omitted).

### Active scheme metadata

For the style samples, the tool resolves the active Windows Terminal profile in
this order:

1. Use `WT_PROFILE_ID` to find the current profile, or `defaultProfile` if the
   profile ID is unavailable.
2. Read that profile's `colorScheme`, falling back to
   `profiles.defaults.colorScheme`.
3. Find the named scheme in `settings.json` or scheme files under `Fragments/`.
4. Read `foreground`, `selectionBackground`, and `cursorColor`.

It checks the Microsoft Store stable/preview settings locations and the
unpackaged Windows Terminal settings locations. The lookup is **read-only**.
No third-party JSON library is used. If the profile or scheme cannot be found,
or if the scheme lacks `selectionBackground`, the card falls back to live ANSI
approximations instead of inventing colors.

The small note under the card identifies which path was used:

```text
Oceanic-Next | bold/selection/cursor from profile metadata; palette live ANSI.
```

or the fallback:

```text
Note: selection/cursor blocks are app samples, not terminal chrome.
```

For example, under Oceanic-Next the ribbon is built from its red, yellow, green,
cyan, blue, and purple slots; `bold` is visibly bold; the selection block uses
the actual `#3E4953` selectionBackground with the scheme foreground; and the
cursor block uses the actual `#B3B8C3` cursorColor.

## 16 colors versus 256 colors

A Windows Terminal color scheme defines **ANSI slots 0–15**, plus optional
foreground, background, cursor, and selection colors. It does not define colors
16–255. Those come from the terminal's fixed extended 256-color palette.

Consequently:

- **16-color mode** is the pure test of the theme. Only slots 0–15 are used.
- **256-color mode** mixes the theme's 0–15 slots with fixed extended colors.
  It shows how much of the screen stops responding to the theme once an
  application uses 256-color design.

The two modes in this tool are:

| View | 16 colors | 256 colors |
| --- | --- | --- |
| htop-like | Follows the semantic roles of htop's default scheme: base colors, bold accents, and gray, with the meter colors it uses. | A **stress-test variant**, not an exact stock htop screenshot: bold accents move to explicit bright slots and meters use fixed xterm-256 shade ramps. Stock htop's default UI is much closer to the 16-color fixture. |
| mc-like | Follows the stock `default.ini` skin: blue panels, cyan menu/selection bars, file-type highlights, and light/dark dialog colors. | Follows the stock `modarin256.ini` skin. Most UI surfaces are fixed extended colors and deliberately ignore the theme's 16 colors. The hint, prompt, and tool HUD still use the live theme. |

The fixtures are based on upstream htop's default color table and the
Midnight Commander skins [`default.ini`](https://github.com/MidnightCommander/mc/blob/master/misc/skins/default.ini)
and [`modarin256.ini`](https://github.com/MidnightCommander/mc/blob/master/misc/skins/modarin256.ini).

## Controls

Key handling is the same in both interactive views:

| Key | Action |
| --- | --- |
| `c` | Toggle 16 ↔ 256 colors immediately |
| `d` | Open/close the test dialog |
| `Esc` | Close the dialog, if open |
| `q`, `F10`, or `Ctrl+C` | Exit and restore the console |
| `1`–`9`, other keys | This is a visual mock; they are intentionally inert |

The mode, current color depth, and key hints are always shown in the last line.
The htop-like bottom bar and mc-like button bar themselves are decorative test
content.

## Requirements and limitations

- Run it inside **Windows Terminal** (or another terminal that supports ANSI/VT
  colors). htop/mc need an interactive console; redirected input is rejected
  with a clear error.
- Minimum window size: **64×18** for htop-like and **70×18** for mc-like. Below
  that, the view asks you to enlarge the terminal instead of drawing a broken
  layout.
- `-c` and `styles` also write ANSI escape sequences when output is redirected,
  so a redirected file is not a plain-text report.
- Only the `styles` card reads scheme metadata. The palette, htop, and mc views
  still use live ANSI indexes only. If the active profile's scheme metadata
  cannot be resolved, the card uses its ANSI-only fallback samples and says so
  in the note. The cursor is hidden while an interactive htop/mc view is open.
- `-c`, htop, and mc follow the active theme by using ANSI indexes; they do not
  know the theme's name or hex values. If you switch themes while a view is
  open, rerun it (or force a redraw) to see the new colors. The `styles` card
  resolves the active profile's metadata only when the command runs.
- An unusual theme can expose the assumptions baked into the applications'
  skins. For example, htop and classic mc put **black** text on colored bars.
  If a theme defines its `black` slot as a light gray, those bars have low
  contrast. That is how the application would use the theme, so the tool
  intentionally shows it rather than silently substituting another color.

## Build

The workspace is configured for the GNU toolchain so an MSVC build tools
installation is not needed:

```toml
# .cargo/config.toml
[build]
target = "x86_64-pc-windows-gnu"

[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
```

Prerequisites:

1. Rust with the GNU target:

   ```powershell
   rustup target add x86_64-pc-windows-gnu
   ```

2. A MinGW-w64 linker on `PATH`, named `x86_64-w64-mingw32-gcc` (WinLibs and
   MSYS2 both provide one). If your linker has a different name or location,
   change `.cargo/config.toml`.

Build and test:

```powershell
cargo test --offline
cargo build --release --offline
```

The executable is written to:

```text
target\x86_64-pc-windows-gnu\release\show-colors.exe
```

This workspace also contains a convenience copy at `dist\show-colors.exe`.
`dist\` is ignored by Git; rebuild it with:

```powershell
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\x86_64-pc-windows-gnu\release\show-colors.exe dist\show-colors.exe
```

There are **no third-party crates**. The small amount of Windows-specific work
(console modes, raw key input, sizing, alternate screen, and restoration) lives
in `src/console.rs` and links only against the system `kernel32`. That keeps
the GNU build offline-friendly and reproducible.

## Run

From this folder in PowerShell:

```powershell
.\dist\show-colors.exe -c
.\dist\show-colors.exe styles
.\dist\show-colors.exe htop
.\dist\show-colors.exe htop --colors 256
.\dist\show-colors.exe mc --colors 16
.\dist\show-colors.exe mc --colors=256
```

`--colors` defaults to 16. Use the same binary in any Windows Terminal tab; the
theme comes from that tab's active profile scheme.

Other commands:

```powershell
.\dist\show-colors.exe --help
.\dist\show-colors.exe --version
```

## Tests

`cargo test --offline` runs 59 fast, console-independent tests. They cover:

- CLI parsing, aliases, defaults, and rejection of invalid combinations.
- SGR encoding for classic, bright, and extended indexed colors, including a
  guard that no 24-bit (`38;2` / `48;2`) sequence can be emitted.
- Canvas clipping, alignment, box drawing, per-row reset, and full-frame
  serialization.
- 16-color views using only slots 0–15, for both pages and dialogs.
- The styles card: all 16 swatch backgrounds and labels, its stepped ribbon,
  capped 80-column proportional layout, wrapping, fallback ANSI-only output,
  and truecolor rendering of the real bold/selection/cursor samples.
- Scheme metadata lookup: JSONC comments/trailing commas/escapes, profile GUID
  matching, defaults inheritance, fragments, missing metadata fallback, and
  selection/cursor field handling.
- 256-color fixtures actually reaching extended indexes.
- Layouts across widths from 64 to 140 columns and heights from 18 to 40 rows.
- Dialog content, the tool HUD, key actions, and key decoding.

The interactive terminal path was also exercised in Windows Terminal: launch,
depth toggle, dialog toggle, clean exit, console restoration, palette output,
both mc modes, and the styles card under Oceanic-Next (including the active
profile's metadata lookup and the rendered bold/selection/cursor samples).

## Source layout

```text
src/
  main.rs       entry point and command dispatch
  cli.rs        command-line parsing, help text, shared enums
  ansi.rs       indexed Style type and SGR serializer
  canvas.rs     cell buffer, drawing helpers, alternate-screen frame serializer
  console.rs    kernel32 FFI: console modes, sizing, raw input, restoration
  palette.rs    non-interactive `-c` palette cards
  style_card.rs non-interactive `styles` ribbon, swatches, style samples, layout
  theme.rs      read-only lookup of the active profile's scheme metadata
  app.rs        interactive event loop and key actions
  views/
    mod.rs      page/dialog/HUD composition, minimum sizes, HUD drawing
    htop.rs     htop-like fixture, palettes, meters, table, sort dialog
    mc.rs       mc-like fixture, skins, panels, file lists, Copy dialog
```

For maintainers and AI assistants, [ai.md](ai.md) documents the invariants,
color semantics, fixture provenance, and exact steps for adding screens,
features, or tests.
