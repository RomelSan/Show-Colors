# show-colors

`show-colors.exe` is a Windows Terminal **theme inspection tool**. It prints
colors as live ANSI palette indexes, renders a compact color/style card, draws
two familiar application layouts with them, and can calculate a text-readability
rating for the active scheme. The palette and the two application views never
substitute RGB values, so what you see there is painted by the Windows Terminal
color scheme that is currently active in that window.

The `styles` card additionally reads the active profile's scheme metadata
(foreground, selection background, cursor color) so its style samples can show
those real values. The explicit `rate` command reads the same read-only metadata
to report WCAG-style text contrast ratios; the visual views never overlay a
grade. `-c`, `table`, and `codes` read only the resolved scheme name and show it
as a plain `Theme: <name>` header; their colors remain live ANSI.

It is not a theme editor: it never changes the active theme or loads arbitrary
theme files. Contrast scoring happens only when you run `rate`.

## What it shows

```text
show-colors.exe -c                  palette cards for the active theme
show-colors.exe styles              compact colors-and-styles card
show-colors.exe table [options]     ColorTool-style foreground × background matrix
show-colors.exe codes [options]     colortest-16b-style escape-code table
show-colors.exe rate [options]      text-readability rating for the active theme
show-colors.exe htop [--colors 16|256]
show-colors.exe mc   [--colors 16|256]
```

- **`-c`** is the equivalent of the old ColorTool color table: a compact view of
  the 16 live ANSI roles, with a background swatch and foreground text sample
  for each. Base and bright variants sit side by side when the window is at
  least 75 columns wide. When the active scheme can be resolved, `Theme: <name>`
  appears below the title.
- **`styles`** is a screenshot-like sampler in the style of the reference
  `show-colors` card: a theme-color ribbon, two rows of numbered 0–15 swatches,
  and samples for bold, normal/bright colors, underline, selection, and cursor.
- **`table`** prints a ColorTool-style foreground × background matrix. Each
  cell shows `gYw` in one foreground/background combination, making it easy to
  judge pairwise readability. Aliases: `colortool`, `ct`.
- **`codes`** prints the `colortest-16b` layout: for every background 40m–47m,
  regular and bold foreground rows whose cells contain the literal escape-code
  labels. Aliases: `colortest`, `colortest-16b`, `16b`.
- **`rate`** reads the active profile's scheme and reports a weighted
  text-contrast percentage for the terminal prompt, the htop-like fixture, and
  the mc-like fixture. Use `--prompt`, `--htop`, or `--mc` to score only selected
  areas. It never writes to the terminal's own display.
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

For the style samples and table legend, the tool resolves the active Windows
Terminal profile in this order:

1. Use `WT_PROFILE_ID` to find the current profile, or `defaultProfile` if the
   profile ID is unavailable.
2. Read that profile's `colorScheme`, falling back to
   `profiles.defaults.colorScheme`.
3. Find the named scheme in `settings.json`, scheme files under `Fragments/`, or
   the embedded Windows Terminal built-in table.
4. Read `foreground`, `background`, `selectionBackground`, and `cursorColor`.

It checks the Microsoft Store stable/preview settings locations and the
unpackaged Windows Terminal settings locations. The lookup is **read-only**.
No third-party JSON library is used. If the profile or scheme cannot be found in
those files, the lookup falls back to the embedded Windows Terminal built-in
scheme table. If the scheme still cannot be found, or if it lacks
`foreground`, `background`, or `selectionBackground`, the card falls back to
live ANSI approximations instead of inventing colors.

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

### Scheme name in `-c`, `table`, and `codes`

These three commands resolve the active profile's scheme name using the same
read-only lookup: settings, fragments, then the embedded Windows Terminal
built-ins. Only the name is needed, so a scheme can still be labeled when it
lacks selection/cursor or complete palette metadata.

When a name is resolved, the output includes a plain `Theme: <name>` line. If it
cannot be resolved, that line is omitted and the live ANSI output is unchanged.
The `Theme:` line is never colored and never changes how the palette or matrix
cells are painted. `table` additionally uses `background`, `foreground`,
`selectionBackground`, and `cursorColor` when available for its colored
`Cur`/`Sel` legend; those labels remain visible in plain text if that metadata
is unavailable.

## Color matrix (`table`)

```powershell
.\dist\show-colors.exe table
.\dist\show-colors.exe table --all
.\dist\show-colors.exe table --compact
.\dist\show-colors.exe table --all --compact
```

`table` is print-only and returns to the prompt. Its matrix cells use live ANSI
colors only. When the active scheme can be resolved, a plain `Theme: <name>` line
and a blank line precede the matrix. The first matrix header line labels the
legacy default-background column `def` and starts with `Cur`/`Sel` swatches that
use the scheme's cursor and selection colors when metadata resolves.

### Default: legacy ColorTool-style matrix

The default layout matches the tab-expanded geometry of the local 2019
`ColorTool.exe -c`:

- **9 columns:** default background (`def`), then `40m`–`47m`.
- **18 rows:** `m`, `1m`, then `30m`, `1;30m`, `31m`, `1;31m`, … `37m`, `1;37m`.
- The optional `Theme: <name>` header and its blank line add two lines; the
  matrix itself remains 19 lines (column header + 18 rows).
- **Header legend:** the top-left 8 cells are `Cur` and `Sel` (4 cells each),
  followed by `def` over the default-background column. `Cur` uses the cursor
  color as its background with the theme background as its label color; `Sel`
  uses `selectionBackground` with the theme foreground as its label color. With
  `--compact`, each swatch is 3 cells wide (`CurSel`) to keep the 50-column
  width. If theme chrome metadata is unavailable, the labels are printed plain.
- Row labels occupy columns 0–7; `gYw` samples begin at column 10 and advance
  by 8 columns. The regular table is **79 columns** wide.
- The `def`, `40m`–`47m`, and row labels use normal/default colors. Only the
  `Cur`/`Sel` legend uses truecolor metadata; the `gYw` cells use the ANSI SGR
  codes shown by their row and column.

This matches the layout and labels of the local ColorTool, but **not its legacy
color API**. ColorTool.exe paints cells through Win32 `ConsoleColor` attributes;
this tool emits the literal ANSI SGR codes in the labels. Under Windows
Terminal those can render differently, especially bold/bright rows. The ANSI
version is the correct live-theme preview.

### `--all` / `-a` / `--bright`: newer 16×16 bright matrix

`--all` (also accepted: `-a`, `--allcolors`, `--bright`) selects the extended
matrix:

- **17 columns:** default background (`49m`), then `40m`, `100m`, `41m`, `101m`,
  … `47m`, `107m`.
- **17 rows:** default foreground (`39m`), then `30m`, `90m`, `31m`, `91m`, …
  `37m`, `97m`.
- Each cell shows `gYw`.
- The `Cur`/`Sel` legend also starts the extended header; its default-background
  column heading remains the explicit `49m` code rather than `def`.
- The regular layout is **143 columns** wide, suitable for very wide terminals.

### `--compact`

The compact layout uses narrower cells and label fields:

- Default legacy matrix: **50 columns**, same 18 rows and 9 columns.
- 16×16 matrix: **50 columns** at its widest. To keep the four-character
  `100m`–`107m` headers readable, it splits into two stacked sections:
  1. default background plus `40m`–`47m` (9 columns, header and 17 rows);
  2. `100m`–`107m` (8 columns, header and 17 rows).
  A blank line separates the sections, for 37 matrix lines total. An optional
  `Theme: <name>` header adds two more lines before the matrix.
  The `Cur`/`Sel` legend appears only on the first section's header line.

Without `--compact`, `table` requires 79 columns for the legacy layout or 143
columns for `--all`. If the window is too narrow, the command prints a short
message instead of wrapping broken rows, and suggests `--compact` when it fits.
Redirected output has no width guard.

## Escape-code table (`codes`)

```powershell
.\dist\show-colors.exe codes
.\dist\show-colors.exe codes --compact
```

`codes` reproduces the layout of the classic `colortest-16b` test:

```text
Table for 16-color terminal escape sequences.
Replace ESC with \033 in bash.

Background | Foreground colors
---------------------------------------------------------------------
 ESC[40m   |  [30m   [31m   [32m   [33m   [34m   [35m   [36m   [37m
 ESC[40m   |  [1;30m [1;31m [1;32m [1;33m [1;34m [1;35m [1;36m [1;37m
---------------------------------------------------------------------
```

Every background 40m–47m gets two rows: regular foregrounds `30m`–`37m`, then
bold foregrounds `1;30m`–`1;37m`. The text inside each colored cell is the code
being demonstrated, so the table doubles as a reference for raw SGR sequences.
The regular layout is **69 columns** wide. It prints the explanatory heading and
table only—not the article title or window chrome from the reference. When the
active scheme can be resolved, a plain `Theme: <name>` line and a blank line
appear before the explanatory heading.

`codes --compact` is **45 columns** wide. It keeps the same background groups
and ordering but splits each 8-column foreground row into two 4-column halves.
Each background therefore has four colored rows: regular 30–33, regular 34–37,
bold 1;30–1;33, bold 1;34–1;37. The header, explanation lines, and separators
fit the same 45-column width.

Both tables rely only on ANSI slots 0–15. Their bold rows intentionally use SGR
bold on base colors, so the profile's `intenseTextStyle` behavior is visible:
with `"bright"` the base colors brighten without switching to a bold font;
with `"bold"` or `"all"` the weight changes. They do not apply the RGB workaround
used by the `styles` card.

## Readability rating (`rate`)

```powershell
.\dist\show-colors.exe rate
.\dist\show-colors.exe rate --prompt
.\dist\show-colors.exe rate --prompt --htop
.\dist\show-colors.exe rate --htop --mc
```

`rate` is print-only and returns to the prompt. It reads the active profile's
scheme using the same read-only lookup as `styles` (settings, fragments, then
the embedded Windows Terminal built-in schemes). It needs RGB values for the
foreground, background, and all 16 palette slots. It does not change how any
visual view is rendered.

With no area flags, all three areas are scored. `--prompt`, `--htop`, and `--mc`
select the areas to include; combine any flags to choose a subset. At least one
area is always included, and repeated or unknown flags are rejected.

The weighted area rating combines three text-only scores:

| Area | Base weight | Checks | Scope |
| --- | ---: | ---: | --- |
| Prompt | 40% | 13 | Default text plus the six chromatic ANSI accent pairs |
| htop | 40% | 11 | The 16-color htop-like fixture |
| mc | 20% | 21 | The 16-color `default.ini` mc-like fixture |

Each area scores `100 × passed checks / total checks`. The overall percentage is
the weighted sum of the selected areas. With all three areas selected, the
effective weights are the base weights:
`0.40 × prompt + 0.40 × htop + 0.20 × mc`. Extra checks in one fixture never
give that fixture more weight.

When you select a subset, the selected base weights are renormalized in
proportion: each effective weight is `base weight / sum of selected base
weights`. The report prints those effective weights and only the selected
areas—and only their failing/marginal pairs.

| Flags | Effective weights |
| --- | --- |
| none (all) or all three flags | prompt 40% / htop 40% / mc 20% |
| `--prompt` | prompt 100% |
| `--htop` | htop 100% |
| `--mc` | mc 100% |
| `--prompt --htop` | prompt 50% / htop 50% |
| `--prompt --mc` | prompt 66.7% / mc 33.3% |
| `--htop --mc` | htop 66.7% / mc 33.3% |

Contrast is the WCAG 2.x ratio computed from linearized sRGB values:

- **Pass:** at least **4.5:1**.
- **Marginal:** **3.00–4.49:1**. It is listed, but it is **not** counted as a
  pass.
- **Fail:** below **3.00:1**.

Every check is text and uses the 4.5:1 target; bold text does not receive a
large-text exemption. Interactive controls such as buttons and menu labels are
checked as text.

### What the checks cover

- **Prompt:** the generic default foreground and the red, green, yellow, blue,
  purple, and cyan accents (each base and bright variant) on the default
  background. Neutral black, white, bright black, and bright white accents are
  excluded. This is a theme rating, not an analysis of your actual prompt code.
- **htop:** default process text; the header; the selection and function bars;
  cyan meter labels and bold cyan values/process names; green run-state values
  and bold green running task/thread names; red priority and bold red error/
  D-state text; magenta kernel-thread names; and the function-key labels.
- **mc:** panel text and headers; selection, inputs, and buttons; the top menu
  and its hotkeys; dialog text, hotkeys, title, and focus; unchanged input;
  function-key labels; and the file-type highlights for directories, documents,
  executables, archives, images, databases/broken links, temporary files,
  special files, media, source files, and core dumps.

The htop score includes three bold role checks (cyan, green, and red). The
active profile's `intenseTextStyle` is read, inheriting from `profiles.defaults`
and defaulting to `"bright"` when unset. With `"bright"` or `"all"`, a bold base
color is scored using its bright counterpart; with `"bold"` or `"none"`, the
base slot is used. The report states which handling was applied. The mc
fixture has no bold role checks.

### CVD-friendly palette rate

`rate` also prints a palette-wide **CVD-friendly rate**. It always checks the
active scheme when metadata resolves, even if area flags select only the prompt,
htop, or mc. It is independent of the weights and does not change the overall
percentage.

It tests the default foreground and each of the 16 supplied ANSI colors (`0–15`)
against the default background—17 pairs in total. Each pair uses the same
4.5:1 target:

```text
CVD-friendly rate
  Palette contrast AA+: default foreground and every supplied ANSI 0-15 on the background meet ≥ 4.5:1.
```

or, when at least one of those 17 colors is below 4.5:1:

```text
CVD-friendly rate
  Palette contrast Below AA: at least one of default foreground or supplied ANSI 0-15 on the background is under 4.5:1.
```

This is a binary contrast gate, not a color-vision simulation. It uses the same
WCAG luminance contrast as the area rating and does not measure hue
distinguishability. Because ANSI slot 0 (black) is included, a scheme whose
black slot is the same as or close to its background will report **Below AA**.

### Output and limitations

The report prints the scheme name, bold handling, effective weights, the overall
percentage, each selected area's percentage and pass count, and every selected
pair below 4.5:1 with its marginal/fail status, foreground/background RGB values,
and ratio. It also prints the CVD-friendly palette verdict. Skipped areas do not
appear. If no metadata can be resolved, it prints **`No rating was calculated.`**
instead of a score and still exits normally.

The rating assumes opaque backgrounds and rates only the pairs listed above.
It does not read terminal opacity, acrylic/background images, fonts, terminal
color-blindness filtering, or non-text boundaries and state indicators. The
CVD-friendly rate is a luminance-contrast check, not a simulation of color
vision deficiency or a test of whether palette colors are distinguishable from
one another. Neither 256-color fixture is scored: the 256-color variants are
stress tests, not the stock Ubuntu defaults. This is a **reference readability
estimate, not an accessibility certification**.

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
- Metadata reads are read-only and best-effort. `styles` resolves style metadata,
  `rate` needs the full palette, `table` resolves the scheme name plus optional
  chrome metadata for its `Cur`/`Sel` legend, and `-c` and `codes` resolve only
  the scheme name. htop and mc use live ANSI only and never read Windows
  Terminal settings. If full style metadata cannot be resolved, the card uses
  its ANSI fallback samples and says so; the table prints its legend labels
  without swatch colors; if the name cannot be resolved, the palette/tables omit
  their `Theme:` line; `rate` reports that no rating was calculated. The cursor
  is hidden while an interactive htop/mc view is open.
- `-c`, `table`, `codes`, htop, and mc follow the active theme by using ANSI
  indexes; no RGB values paint palette or matrix cells. The table's colored
  `Cur`/`Sel` legend is the one RGB exception and uses scheme metadata. If you
  switch themes while a view is open, rerun it (or force a redraw) to see the
  new colors. Scheme names and metadata are resolved only when the command runs.
- `table` needs 79 columns in legacy mode, 143 with `--all`, and 50 with
  `--compact`. `codes` needs 69 columns, or 45 with `--compact`. Too-narrow
  interactive output prints guidance rather than wrapped tables; redirected
  output bypasses the window-width check.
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
.\dist\show-colors.exe table
.\dist\show-colors.exe table --all
.\dist\show-colors.exe table --compact
.\dist\show-colors.exe table --all --compact
.\dist\show-colors.exe codes
.\dist\show-colors.exe codes --compact
.\dist\show-colors.exe rate
.\dist\show-colors.exe rate --prompt
.\dist\show-colors.exe rate --prompt --htop
.\dist\show-colors.exe rate --prompt --mc
.\dist\show-colors.exe rate --htop --mc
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

`cargo test --offline` runs 97 fast, console-independent tests. They cover:

- CLI parsing, aliases, defaults, and rejection of invalid combinations.
- SGR encoding for classic, bright, and extended indexed colors, including a
  guard in the indexed `ansi.rs` serializer that no 24-bit (`38;2` / `48;2`)
  sequence can be emitted there.
- Canvas clipping, alignment, box drawing, per-row reset, and full-frame
  serialization.
- 16-color views using only slots 0–15, for both pages and dialogs.
- The styles card: all 16 swatch backgrounds and labels, its stepped ribbon,
  capped 80-column proportional layout, wrapping, fallback ANSI-only output,
  and truecolor rendering of the real bold/selection/cursor samples.
- Scheme metadata lookup: JSONC comments/trailing commas/escapes, profile GUID
  matching, defaults inheritance, fragments, missing metadata fallback,
  selection/cursor field handling, built-in fallback, `intenseTextStyle`, and a
  name-only lookup that works for incomplete schemes. Resolved metadata now
  includes the scheme background used by the table legend, and missing required
  fields fall back without inventing chrome.
- The ColorTool-style table: legacy 9×18 and bright 16×16 label sets, exact
  79-column ColorTool geometry, SGR pairing per cell, compact layouts, width
  guidance, optional plain theme headers, the `Cur`/`Sel`/`def` header legend,
  truecolor legend swatches, plain-label fallback, and indexed-only matrix
  cells.
- The colortest-16b table: headings, 8 background groups, regular/bold rows,
  literal code labels, compact four-column halves, per-cell SGR, resets, and
  width guidance, plus the optional plain theme header.
- The readability rating: WCAG contrast arithmetic, the 40/40/20 base and
  13/11/21 check counts, pass/marginal/fail classification, area-flag parsing,
  renormalized subset weighting, subset report scope, bold color resolution,
  built-in scheme fallback, report content, the 17-pair CVD-friendly verdict
  for both outcomes, and the explicit unavailable result.
- 256-color fixtures actually reaching extended indexes.
- Layouts across widths from 64 to 140 columns and heights from 18 to 40 rows.
- Dialog content, the tool HUD, key actions, and key decoding.

The interactive terminal path was also exercised in Windows Terminal: launch,
depth toggle, dialog toggle, clean exit, console restoration, palette output,
both mc modes, and the styles card under Oceanic-Next (including the active
profile's metadata lookup and the rendered bold/selection/cursor samples). The
`table` and `codes` commands were checked in Windows Terminal, and `table`'s
default label/column geometry was compared against the local `ColorTool.exe -c`
output. The `rate` report and its subset modes were also checked against the
active Windows Terminal profile's scheme. The `Theme:` headers in `-c`, `table`,
and `codes`, the table `Cur`/`Sel`/`def` header, and the CVD-friendly verdict
were checked in Windows Terminal as well.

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
  color_table.rs `table` ColorTool-style matrices and compact variants
  escape_table.rs `codes` colortest-16b-style escape-code table
  rate.rs       readability checks, WCAG contrast, weighted report
  theme.rs      read-only scheme lookup, name-only helper, full RGB palette, built-in schemes
  builtin_schemes.json  embedded Windows Terminal built-in scheme definitions
  app.rs        interactive event loop and key actions
  views/
    mod.rs      page/dialog/HUD composition, minimum sizes, HUD drawing
    htop.rs     htop-like fixture, palettes, meters, table, sort dialog
    mc.rs       mc-like fixture, skins, panels, file lists, Copy dialog
```

For maintainers and AI assistants, [ai.md](ai.md) documents the invariants,
color semantics, fixture provenance, and exact steps for adding screens,
features, or tests.
