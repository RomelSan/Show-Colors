# ai.md — working guide for AI assistants

This file is the maintainer handoff for `show-colors`. Read it before changing
code, adding a screen, or "improving" the colors. It records the product
decisions that are easy to break accidentally.

## Current state

- Version: `0.2.1`
- Binary: `show-colors.exe`
- Target: `x86_64-pc-windows-gnu` (configured in `.cargo/config.toml`)
- Dependencies: **none** (`crossterm` was deliberately removed)
- Source of truth for palette colors: whatever Windows Terminal applies to the
  currently active tab/profile. The `styles` card additionally resolves the
  active profile's scheme metadata (read-only) for foreground, selection,
  background and cursor style samples. `rate` resolves the full scheme
  (foreground, background, all 16 palette slots) and the profile's
  `intenseTextStyle` for its contrast checks. `-c`, `table`, and `codes` resolve
  the scheme name for their optional plain `Theme:` header. `table` also resolves
  background/foreground/selection/cursor metadata for its `Cur`/`Sel` legend
  swatches.
- Views: live palette (`-c`), style card (`styles`), color matrix (`table`),
  escape-code table (`codes`), readable-text rating (`rate`), htop-like,
  mc-like
- Color depths: 16 and 256 for htop/mc; `-c`, `styles`, `table`, and `codes`
  always show live 16. `rate` scores the 16-color htop/mc fixtures only.
- Evaluation: visual inspection by eye; the explicit `rate` command adds a
  text-contrast reference percentage. Visual views never display a score.
- Tests: 97 console-independent unit tests (`cargo test --offline`)
- Release artifact: `target/x86_64-pc-windows-gnu/release/show-colors.exe`;
  a convenience copy is kept at `dist/show-colors.exe` (ignored by Git)

## Product contract (do not silently change these)

1. **Palette colors come from the active terminal; chrome metadata is a
   read-only lookup.** `-c`, `table`, `codes`, htop, and mc use ANSI indexes only
   to paint palette cards/matrix cells. `-c` and `codes` read only the resolved
   scheme name; `table` also reads background/foreground/selectionBackground/
   cursorColor for its colored `Cur`/`Sel` legend. htop and mc never parse
   Windows Terminal settings. The `styles` card may resolve scheme metadata from
   `settings.json` and fragments for its foreground/selection/cursor style
   samples. `rate` may resolve the full scheme (plus embedded built-ins) for
   contrast calculation. None writes Windows Terminal configuration or loads
   arbitrary theme files. The card falls back to live ANSI samples if its
   metadata cannot be resolved; table prints plain legend labels if only chrome
   metadata is unavailable; `-c`/tables omit the `Theme:` line if the name cannot
   be resolved; `rate` reports that no rating was calculated rather than
   inventing one.
2. **Keep index-only rendering where it belongs.** `Style` and the Canvas views
   must not contain RGB. Palette cards, table matrix cells, codes, htop, and mc
   must emit only indexed colors. Allowed rendered truecolor is limited to:
   (a) `CardStyle::Rgb` in `style_card.rs` from resolved scheme metadata; and
   (b) the `Cur`/`Sel` legend labels in `color_table.rs`, using `ThemeMeta`
   cursor/selection/background/foreground values. Ribbon and swatch colors stay
   live ANSI indexes. `rate.rs` computes with theme `Rgb` values and prints hex
   text, but emits no ANSI color. The optional `Theme: <name>` lines in `-c`,
   `table`, and `codes` are plain default text, never RGB or ANSI-styled. Tests
   enforce both the fallback no-RGB path and the expected themed RGB SGR.
3. **Colors come from indexes, attributes, and default-color inheritance.**
   `None` foreground/background means "use the active theme's default
   foreground/background". Most htop surfaces and the mc hint/prompt/HUD rely on
   this.
4. **16-color views may only use indexes 0–15.** 256-color views may use 0–255.
   Tests enforce the 16-color upper bound for both pages and dialogs.
5. **Indexes 0–15 follow the theme; 16–255 do not.** A Windows Terminal scheme
   defines only the first 16 slots. Extended colors use the terminal's fixed
   xterm-compatible palette. The 256-color views are partly tests of that fixed
   palette, not pure theme previews.
6. **Scoring is explicit, text-only, and confined to `rate`.** The user wants
   to judge the visual views by eye, so never overlay scores, contrast badges,
   warnings, filtering, or blocking dialogs on them. Only the explicit `rate`
   command calculates a rating. Keep the base weights visible and fixed at
   prompt 40% / htop 40% / mc 20%. `--prompt`, `--htop`, and `--mc` select any
   non-empty subset; when areas are skipped, renormalize the selected base
   weights proportionally and print the effective weights. No flags means all
   three areas. Per-area scores are `100 × passes / checks`.
   Pass is `>= 4.5:1`; `3.00–4.49:1` is marginal and is **not** a pass; below
   `3.00:1` fails. Prompt has 13 checks, htop 11, mc 21, all text pairs based on
   the 16-color fixtures. The 256-color variants are excluded. The result is a
   reference readability estimate, not an accessibility certification.
7. **Zero third-party crates is intentional.** Console FFI, rendering, CLI, and
   color serialization are local. Adding a dependency should be a deliberate
   decision, not a convenience. The build currently works offline.
8. **Keep panic unwinding.** Terminal restoration relies on the `Session`
   `Drop` implementation and a panic hook. Do not add `panic = "abort"` to a
   Cargo profile without replacing that cleanup strategy.
9. **Style samples must use real metadata when available.** Resolved schemes
   paint `selection` with real `selectionBackground` + foreground and `cursor`
   with real `cursorColor` (or foreground when cursorColor is omitted). Only
   when metadata resolution fails should the card fall back to brightBlack
   reversed / default reversed samples. The card's note must reflect which path
   was used.
10. **Keep the card compact and the bold sample bold.** Card width is capped at
    80 columns so wide terminals do not stretch the blocks. `bold` intentionally
    uses the scheme foreground as RGB with SGR 1: Windows Terminal (1.25 here)
    renders RGB + SGR 1 as bold even when the profile's `intenseTextStyle` is
    `"bright"`, whereas classic-color SGR 1 would lose its bold face under that
    setting. Do not "simplify" this back to ANSI default foreground; the user
    explicitly reported that sample as not bold.
11. **The color matrix stays an ANSI-correct ColorTool layout, not a clone of
    ColorTool's console API.** The default legacy table must reproduce the
    local ColorTool 2019 geometry exactly where practical: 79 columns, labels
    left-aligned in the 8-column tab-stop field, `gYw` at columns
    10,18,…,74, and `40m`–`47m` headers at 18,26,…,74. Cell colors must come from
    the literal SGR codes in the labels, never from RGB or legacy
    `ConsoleColor` calls. The first header line also carries the requested
    `Cur`/`Sel`/`def` legend without shifting those positions. `--all`/`--bright`
    selects the 17×17 bright variant.
12. **Tables are width-guarded and offer compact mode explicitly.** `table` and
    `codes` are print-only and use live ANSI cells only. They may call
    `theme::load_scheme_name()` for an optional plain `Theme:` header. `table`
    may additionally call `theme::load_active_theme()` for the `Cur`/`Sel` legend
    truecolor swatches only; its matrix cells must never use metadata/RGB.
    Regular widths are 79 (legacy table), 143 (16×16 table), and 69 (codes).
    `--compact` widths are 50 (both table variants at their widest) and 45
    (codes). Do not auto-switch to compact: the default prints a short guidance
    message when the regular layout does not fit, suggesting `--compact` when
    it fits. Redirected output (`terminal_width() == None`) bypasses the guard.
13. **The CVD-friendly palette verdict is a separate binary gate.** Every
    resolved `rate` report prints `CVD-friendly rate` with the exact AA+ message
    when the default foreground and all 16 palette slots each reach `>= 4.5:1`
    on the default background (17 pairs); otherwise it prints the exact Below AA
    message. Both messages are defined in `CvdFriendlyRating::message()` and
    documented in the rating section. It is independent of
    `--prompt`/`--htop`/`--mc` and does not change the weighted overall
    percentage. Do not exclude ANSI slot 0/black or use the marginal threshold.
    This is a luminance-contrast gate, not a color-vision simulation.

## Data flow

```text
main.rs
  -> cli::parse(args)
       Palette
         -> palette::print_live_palette()
              -> console::terminal_width()
              -> theme::load_scheme_name() (read-only best effort)
              -> palette::render_palette(width, name.as_deref())
              -> ANSI cards + plain optional header on normal screen
       Styles
         -> style_card::print_styles()
              -> console::terminal_width()
              -> theme::load_active_theme() (read-only best effort)
              -> style_card::render_styles(width, theme.as_ref())
              -> ANSI text on normal screen
       Table { extended, compact }
         -> color_table::print_colortool_table(extended, compact)
              -> console::terminal_width() (Option)
              -> theme::load_scheme_name() (read-only best effort)
              -> theme::load_active_theme() (optional legend chrome)
              -> color_table::render_colortool_table(
                   width, variant, compact, name.as_deref(), theme.as_ref())
              -> ANSI matrix + plain theme line + Cur/Sel legend on normal screen
       Codes { compact }
         -> escape_table::print_escape_table(compact)
              -> console::terminal_width() (Option)
              -> theme::load_scheme_name() (read-only best effort)
              -> escape_table::render_escape_table(width, compact, name.as_deref())
              -> ANSI table + plain optional header on normal screen
       Rate { prompt, htop, mc }
         -> rate::print_rate(rate::RateSelection { prompt, htop, mc })
              -> theme::load_rating_theme() (read-only best effort)
              -> rate::rate_theme(&theme, selection) -> rate::render_report(&report)
              -> plain text on normal screen (or explicit unavailable message)
       Screen { kind, depth }
         -> app::run_screen()
              -> console::Session::enter() (raw input, VT output, alternate screen)
              -> loop:
                   session.size()
                   views::render_screen(kind, width, height, state)
                     -> htop::draw_page / mc::draw_page
                     -> optional htop::draw_dialog / mc::draw_dialog
                     -> draw_hud
                     -> Canvas
                   canvas.append_ansi(&mut String)
                   session.write_frame(...)
                   session.next_event() -> key or resize
```

There is one style model, one cell buffer, and one event loop for both
interactive views. htop and mc differ only in their fixtures and layout code.
The print-only views (`-c`, `styles`, `table`, `codes`, and `rate`) write directly
to the normal screen and never enter the alternate screen. `rate` emits plain
text with no ANSI styling; the other print-only views use ANSI for colors but
keep any `Theme:` header plain.

## File map

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Module list, argument parse, command dispatch, exit codes. |
| `src/cli.rs` | `ColorDepth`, `ScreenKind`, `Command`, parser, usage/help, CLI tests. |
| `src/ansi.rs` | `Style` (palette indices + modifiers), SGR serializer, ANSI role names. |
| `src/canvas.rs` | `Canvas` grid, `Cell`, borders, clipping text helpers, full-frame ANSI writer. |
| `src/console.rs` | All Windows-specific FFI: console modes, size, raw input, keys, alternate screen, panic/Drop restoration. |
| `src/palette.rs` | Non-interactive `-c` palette cards, optional plain theme-name header, and layout/tests. |
| `src/style_card.rs` | Non-interactive `styles` card: live ribbon/swatches, `CardStyle` samples, 80-column proportional layout, fallback/themed notes, tests. |
| `src/color_table.rs` | Non-interactive `table` ColorTool-style legacy/bright matrices, ANSI SGR cells, optional plain theme header, `Cur`/`Sel`/`def` header legend, width guards, and compact layout. |
| `src/escape_table.rs` | Non-interactive `codes` colortest-16b layout, regular/bold rows, optional plain theme header, width guards, and compact four-column halves. |
| `src/rate.rs` | `rate`: WCAG contrast math, prompt/htop/mc check definitions, `RateSelection` area-subset weights, binary `CvdFriendlyRating`, plain-text report, unavailable message. |
| `src/theme.rs` | Zero-dependency JSONC parser and read-only active-profile scheme lookup. Provides the name-only `load_scheme_name` for `-c`/`table`/`codes`, `ThemeMeta` (including background/cursor/selection chrome) for `styles` and the table legend, `RatingTheme` for `rate`, and built-in fallback. |
| `src/builtin_schemes.json` | Embedded Windows Terminal 1.25 built-in schemes: name, foreground/background, all 16 palette colors, and some selection/cursor colors. |
| `src/app.rs` | Interactive event loop and pure key-action logic. |
| `src/views/mod.rs` | `ScreenState`, minimum sizes, page/dialog/HUD composition, HUD text, small-terminal fallback. |
| `src/views/htop.rs` | htop-like palettes, meters, process fixture/table, function bar, sort dialog. |
| `src/views/mc.rs` | mc-like skins, file fixtures, two panels, menu/status/function bars, Copy dialog. |
| `README.md` | User-facing build/run/design documentation. |
| `ai.md` | This file. |

## Color model — the most important part

`src/ansi.rs` owns color semantics:

```rust
pub struct Style {
    pub fg: Option<u8>, // ANSI palette index 0–255; None = theme default fg
    pub bg: Option<u8>, // ANSI palette index 0–255; None = theme default bg
    pub modifiers: Modifiers, // bold, dim, underline, reverse
}
```

`Style::sgr()` (do not bypass it in views) emits:

- `0` first (reset), then modifier codes;
- foreground indexes 0–7 → SGR `30–37`;
- foreground indexes 8–15 → SGR `90–97`;
- background indexes 0–7 → SGR `40–47`;
- background indexes 8–15 → SGR `100–107`;
- indexes 16–255 → `38;5;n` (foreground) or `48;5;n` (background).

**Base/bright slots always use classic SGR codes, even in 256-color views.**
This is why an mc modarin256 panel can use fixed colors (`252;237`) while a
base-color hint line still follows the theme. It is not an accident.

Never write raw ANSI color escapes in a view. Build cells with `Style` and let
`Canvas::append_ansi` serialize. Tests scan the rendered style data and SGR
strings for RGB sequences in the Canvas views.

The terminal's bold handling is observable. htop's 16-color fixture emits bold
base colors where htop does, so the profile/terminal's own bold-to-bright
behavior is part of the result. Do not "correct" this unless mirroring the real
application requires it.

`style_card.rs` uses a separate private `CardStyle`/`Ink` type because its
samples may need RGB colors:

- `Ink::Default`, `Ink::Ansi(u8)` cover normal indexed styles.
- `Ink::Rgb(Rgb)` emits `38;2;r;g;b` / `48;2;r;g;b` and is used only for
  scheme metadata sampled into `bold`, `selection`, and `cursor`.
- Ribbon and swatch functions still use `ansi::Style`. Never replace them with
  RGB or a fixed rainbow.

The two active notes are:

- metadata resolved: `<Scheme> | bold/selection/cursor from profile metadata; palette live ANSI.`
- fallback: `Note: selection/cursor blocks are app samples, not terminal chrome.`

Tests assert both notes and the expected truecolor SGR for a sample theme.

## Canvas and frame rules

- `Canvas` is a fixed-width grid. The terminal's alternate screen is cleared
  and replaced every frame; there is no incremental diffing. Frames are
  event-driven, so this is cheap enough.
- **Only single-cell glyphs are allowed.** The project uses ASCII, box-drawing
  characters (`┌─│└...`), and block characters (`█`). It intentionally avoids
  emoji, combining marks, variation selectors, and ambiguous-width symbols.
  Adding a wide glyph breaks column positions because there is no width-aware
  cell model.
- `Canvas::put` / `text` clip to the canvas. `text_right` uses an **inclusive**
  right edge. `frame` overlays `" title "` on the top border.
- `Canvas::append_ansi` addresses each row absolutely, emits a style only when
  it changes, resets at the end of every row, and wraps the frame in
  synchronized-output markers (`CSI ?2026h/l`). Unsupported terminals ignore
  those markers.
- The last canvas row is always the tool HUD, not mock content. In
  `render_screen`, `area_height = height - 1` is passed to views. `draw_hud`
  runs last so the dialog and page cannot cover it.
- Below the per-screen minimum, `render_screen` draws a centered "needs a larger
  terminal" message and the HUD. There is no scrolling or compact fallback.
- Htop/mc reserve their bottom area internally:
  - htop: function bar is the last mock row; table rows stop before it.
  - mc: function bar, command prompt, and hint bar occupy the bottom three mock
    rows; panels fill the space above.
- Dialogs are centered overlays drawn **before** the HUD. They must repaint
  their complete rectangle with the dialog background so underlying page cells
  do not leak through.

## Theme metadata (`theme.rs`)

Why this module exists: a terminal application normally cannot ask its terminal
for selection/cursor chrome colors. Windows Terminal exposes only the active
profile ID as environment data. The `styles` card needs the scheme's real
foreground, `selectionBackground`, and `cursorColor` to fix two visual problems
the user reported: the ANSI-only selection approximation was wrong, and a
classic-color SGR 1 sample is not bold when the profile uses
`intenseTextStyle: "bright"`. The `rate` command additionally needs the complete
scheme (foreground, background, and all 16 ANSI colors) plus that profile's
`intenseTextStyle`. The `table` legend needs the same cursor/selection chrome
plus background (for the `Cur` label). `-c`, `table`, and `codes` need only the
matched scheme's name for their plain `Theme:` header.

There are three public entry points:

- `theme::load_active_theme() -> Option<ThemeMeta>` for `styles` and the `table`
  legend.
- `theme::load_rating_theme() -> Option<RatingTheme>` for `rate`.
- `theme::load_scheme_name() -> Option<String>` for `-c`, `table`, and `codes`.

All three use `load_with` and follow the same read-only lookup:

- They require `WT_SESSION` or `WT_PROFILE_ID` in the environment; outside
  Windows Terminal they return `None` without touching any files.
- They check Store stable/preview package settings locations
  (`%LOCALAPPDATA%\Packages\Microsoft.WindowsTerminal*\LocalState\settings.json`)
  and unpackaged `%LOCALAPPDATA%\Microsoft\Windows Terminal*\settings.json`
  (plus a `LocalState\settings.json` variant), in that order.
- For each candidate it parses the main settings file as JSONC, recursively
  collects `.json` files under a sibling `Fragments/` directory (depth ≤ 4), and
  tries to resolve the current profile's scheme.
- The first candidate that resolves wins. If none resolves, the card falls back
  to ANSI samples, `-c`/`table`/`codes` omit their theme header, and `rate`
  reports that no rating was calculated. If the scheme's name resolves but its
  chrome metadata is incomplete, the table still prints the plain `Cur`/`Sel`
  labels without swatch colors.

Shared resolution details (testable with parsed `Json` documents):

1. `documents[0]` is the main settings file. `profile_parts` accepts both the
   modern `profiles: { defaults, list }` form and the legacy `profiles: [...]`
   array.
2. When `WT_PROFILE_ID` is present, the profile is found by GUID. Braces and
   letter case are ignored. An unknown profile returns `None`; do not silently
   use another profile's scheme.
3. When no profile ID is present, the tool falls back to `defaultProfile`.
4. The scheme name is the profile's `colorScheme`, else
   `profiles.defaults.colorScheme`.
5. `lookup_scheme` is case-insensitive and checks `schemes` arrays in the main
   document, then all fragment documents. If no document defines the name it
   falls back to `builtin_scheme` from `builtin_schemes.json`. A scheme defined
   in settings/fragments wins over the built-in table, even if incomplete.

`locate_scheme` performs profile inheritance and lookup and returns
`(profile, defaults, scheme)`; all three resolvers use that same path so they
name the same scheme.

The three consumers require different fields:

- `resolve_scheme_name` (for `-c`/`table`/`codes`) requires only the resolved
  scheme's `name`. The scheme may lack `selectionBackground`, cursor, or palette
  entries and still be named.
- `resolve_theme` / `theme_from_scheme` (for `styles` and the `table` legend)
  require `name`, `foreground`, `background`, and `selectionBackground`.
  `cursorColor` defaults to `foreground` when omitted (matching Windows
  Terminal's scheme behavior); if a required field is absent we return `None` so
  callers can use their honest fallback rather than inventing chrome.
- `resolve_rating_theme` / `rating_theme_from_scheme` (for `rate`) require
  `name`, `foreground`, `background`, and all 16 palette keys. Selection and
  cursor colors are irrelevant to text-pair scoring.

`ThemeMeta` contains `scheme_name`, `foreground`, `background`,
`selection_background`, and `cursor_color` as `Rgb { r, g, b }`. `RatingTheme`
contains `scheme_name`, `foreground`, `background`, `palette: [Rgb; 16]`, and
`bold_bright`. `Rgb::from_hex` accepts `#RRGGBB` or `RRGGBB`; malformed
lengths/hex are rejected.

### Scheme-name header in `-c`, `table`, and `codes`

Those print functions resolve `theme::load_scheme_name()` and pass
`Option<&str>` into their renderer. A resolved name produces one plain line:

```text
Theme: <scheme name>
```

- Palette (`-c`): the plain line sits directly below the bold title and above
  the "Live swatches..." line. When unresolved, no line is printed.
- `table`: the line and a following blank line precede the matrix or any
  too-narrow guidance message. When resolved, it adds two lines before the
  table; the matrix geometry is unchanged.
- `codes`: the line and a following blank line precede the title/explanation or
  any too-narrow guidance message. Without a resolved name, the previous
  leading blank line is retained.

The `Theme:` line must emit no ANSI color and must never become an RGB swatch.
The renderers still paint every palette card/matrix cell from live ANSI indexes;
the table's `Cur`/`Sel` legend is a separate metadata-colored exception and is
covered in the color-table section. Tests cover resolved and unresolved headers,
plain `Theme:` styling, unchanged table geometry, and header presence with
width guidance.

`intense_brightens` resolves `intenseTextStyle` from the active profile, then
`profiles.defaults`, with `"bright"` as the fallback. `"bright"` and `"all"` set
`bold_bright = true`; `"bold"` and `"none"` set it false. The comparison is
case-insensitive.

`builtin_schemes.json` is an embedded copy of Windows Terminal
`v1.25.3551.0`'s 16 built-in schemes (Dimidium, Ottosson, Campbell, Campbell
Powershell, Vintage, One Half Dark/Light, Solarized Dark/Light, Tango Dark/Light,
Dark+, VSCode Dark/Light Modern, CGA, IBM 5153). All 16 have complete rating
palettes. The file is data, not a general theme-file loader; users cannot point
the tool at arbitrary theme files.

The JSONC reader is small and dependency-free:

- `parse_jsonc` strips an optional UTF-8 BOM, parses a complete value, rejects
  trailing data.
- `skip_ws` skips `//` and `/* */` comments outside strings.
- Objects and arrays allow trailing commas.
- Strings handle standard escapes, `\uXXXX`, and surrogate pairs; non-ASCII
  passes through. Numbers/true/false/null are consumed into `Json::Other`; only
  the string/array/object fields this module needs are retained.
- `Json::get` is case-insensitive on keys and last duplicate wins.

Tests in `theme.rs` cover RGB parsing, JSONC comments/trailing commas/escapes,
invalid input, active GUID lookup, brace/case normalization, defaults
inheritance, default-profile fallback, unknown-profile refusal, fragment
schemes, missing selection fallback, omitted cursorColor defaulting to
foreground, missing background fallback while still resolving the name, legacy
profile arrays, complete palettes for every embedded scheme, built-in Campbell
fallback, `intenseTextStyle` inheritance/defaults, and a name-only lookup that
succeeds for an incomplete scheme and uses the default-profile/built-in path. If
Windows Terminal changes its settings schema, update this module and add tests
before changing the card, table legend, or rating.

## Readability rating (`rate.rs`)

`show-colors.exe rate` (no aliases) prints a plain-text rating and returns to
the prompt. It optionally accepts `--prompt`, `--htop`, and `--mc`; no flags
means all three, while any flags select only that non-empty subset. It never
enters the alternate screen, emits no ANSI color, and has no width guard or
compact variant. `print_rate(selection)` resolves
`theme::load_rating_theme()`, calls `rate_theme(&theme, selection)`, and renders
the report; on resolution failure it prints `unavailable_message()` and returns
normally.

### Scoring contract

- Base weights: `PROMPT_WEIGHT = 0.40`, `HTOP_WEIGHT = 0.40`, `MC_WEIGHT = 0.20`.
- `RateSelection { prompt, htop, mc }` is carried in
  `RatingReport.selection`. With no flags all three are true. With flags, at
  least one is true; `cli::parse_rate_args` rejects unknown and repeated flags.
- Effective weights renormalize the selected subset: for each selected area,
  `base_weight / sum(selected base weights)`. All three gives 40/40/20;
  prompt+htop gives 50/50; prompt+mc or htop+mc gives 66.7/33.3; a single area
  gets 100%. Unselected areas get weight 0 and are omitted from the report.
- Per-app score: `100 × passed / total`; each check counts equally within its
  area. The overall score is the weighted sum of the *selected* area
  percentages using the effective weights, not a pooled pass count.
- Thresholds: pass at `>= 4.5:1`; marginal from `3.0` up to (not including)
  `4.5`; fail below `3.0`. Marginal checks are listed but never counted as
  passes.
- Ratios use WCAG 2.x sRGB relative luminance:
  `(lighter_luminance + 0.05) / (darker_luminance + 0.05)`. Threshold decisions
  use the unrounded `f64`; display rounds ratios to two decimals and percentages
  to one.
- Every check is a text pair and uses the same 4.5 target (bold labels/buttons
  get no large-text allowance). Non-text controls and boundaries are not scored.
- Only the 16-color prompt/htop/mc semantics are rated. `htop --colors 256` and
  `mc --colors 256` are excluded because they are not stock Ubuntu defaults.
- The CVD-friendly verdict is not an area score and is not weighted. It is always
  evaluated from the resolved scheme, regardless of `RateSelection`, and never
  changes `overall_percent`.

### Check definitions

`CheckDef` holds a static label, `fg`/`bg` as `Slot::{Default, Index(u8)}`, and a
`bold` flag. `CheckResult` records the resolved RGB pair, ratio, and status;
`AppResult` holds `name`, `passed`, `total`, and the checks. Labels are stable
identifiers in the report and tests.

- `PROMPT_CHECKS` (13): `Default text` (default fg/bg), then base and bright
  red/green/yellow/blue/purple/cyan accents on the default background. Neutral
  black/white/brightBlack/brightWhite are intentionally excluded. This is not
  the user's actual shell prompt.
- `HTOP_CHECKS` (11): default process text; header (black on green);
  selection/function bar (black on cyan); function-key labels (white on default,
  matching htop's `FUNCTION_KEY`); cyan meter labels/MB values; bold cyan
  values/process names; green run-state/GB values; bold green running
  tasks/thread names; red high-priority text; bold red error/D-state text;
  magenta kernel-thread names.
- `MC_CHECKS` (21): panel text and header; selection/inputs/buttons; top menu
  and menu hotkeys; dialog text, hotkeys/title, and hotkey focus; unchanged
  input; function-key labels; and file highlights for directories, documents,
  executables, archives, images, databases/broken links, temporary files,
  special files, media, source files, and core dumps.

These pairs must stay aligned with the 16-color fixtures in
`views/htop.rs` and `views/mc.rs` (they are not independent design choices).
For example, mc's `lightgray` panel text is ANSI white slot 7, not the theme's
default foreground. If a fixture role changes, update its check and the
expected ratios/tests rather than leaving `rate` to describe an old pair.

### Bold handling

`resolve_check` uses the base palette slot for a bold check when `bold_bright`
is false, and slot `index + 8` when it is true and the base slot is below 8.
This affects only the three bold htop checks (cyan 6→14, green 2→10, red 1→9).
`bold_bright` comes from the active profile's `intenseTextStyle` (falling back to
`profiles.defaults`, then `"bright"`), set for `"bright"` and `"all"` and unset
for `"bold"` and `"none"`. The report states the resolved handling so a reader
can see whether bold accents were modelled as bright. The mc checks are all
non-bold. Prompt accents are explicit base/bright pairs, so they are unaffected.

### CVD-friendly palette rate

`cvd_friendly_rating(theme)` produces
`CvdFriendlyRating::{PaletteContrastAaPlus, PaletteContrastBelowAa}`, stored in
`RatingReport.cvd_friendly`. It iterates `theme.foreground` plus all 16
`theme.palette` slots (17 values) against `theme.background`. Every pair must
have `contrast_ratio >= PASS_THRESHOLD` (4.5) for `PaletteContrastAaPlus`; any
pair below, including a marginal ratio, produces `PaletteContrastBelowAa`.

The exact messages live in `CvdFriendlyRating::message()`:

```text
Palette contrast AA+: default foreground and every supplied ANSI 0-15 on the background meet ≥ 4.5:1.
Palette contrast Below AA: at least one of default foreground or supplied ANSI 0-15 on the background is under 4.5:1.
```

The report prints them under a `CVD-friendly rate` heading, indented by two
spaces. It includes ANSI slot 0 (black), does not use bold brightening, does not
use `theme.palette` entries beyond index 15, and does not list a separate
failure detail for this verdict. Since slot 0 is often equal or close to the
background, many dark schemes report Below AA by design.

This is a luminance-contrast gate, not a simulation of color vision deficiency
or a hue-distinguishability audit. Do not change the verdict to a percentage or
fold it into the existing weights without an explicit user decision.

### Report and unavailable path

`RatingReport::selected_apps` filters the three app results by `selection`;
both the score block and failure list iterate only those areas.

`render_report` writes CRLF-separated plain text: scheme name, bold handling,
the effective weights of selected areas, overall percentage, each selected
area's percentage and pass count, the `CVD-friendly rate` heading and message,
then only selected checks below 4.5 with `[marginal]` or `[fail   ]`, area, label,
hex foreground/background, and ratio. The weights line is ordered
prompt/htop/mc and omits skipped areas. It formats whole percentages without
decimals (`40%`, `50%`, `100%`) and fractional weights to one decimal (`66.7%`,
`33.3%`). If no selected area pair is below 4.5 it says
`All checked area pairs meet the 4.5:1 target.`—the CVD-friendly verdict is
separate. The footer states the target/boundaries and that this is a reference
rating for opaque text pairs, not an accessibility certification.

If `theme::load_rating_theme()` returns `None`, `unavailable_message` explains
that the profile/scheme metadata could not be resolved and includes
`No rating was calculated.`; it must never show a fake percentage. This path is
normal completion, not an error exit.

`rate.rs` has unit tests with a synthetic Oceanic-Next `RatingTheme`, including
known contrast ratios and representative pass/marginal/fail checks, bold
resolution, base weights, every subset's effective weights (including
prompt+htop 50/50 and 66.7/33.3 splits), the 13/11/21 counts, report
fields/status spelling, omission of skipped areas and their failures, both
CVD-friendly verdicts, proof that the default foreground and all 16 palette
slots are required for AA+, the verdict in subset reports, and an unavailable
message with no score.

## Styles card (`style_card.rs`)

`show-colors.exe styles` (aliases: `style`, `--styles`, `-s`) prints a compact
card and returns to the prompt. It is not a `Canvas` view: normal-screen output
must scroll naturally, so the module builds a `String` of styled lines with
`Style::sgr()` / `CardStyle::sgr()`. `print_styles` gets
`console::terminal_width()` (fallback 100), loads `theme::load_active_theme()`,
calls `render_styles(width, theme.as_ref())`, enables VT output with the same
temporary guard as `-c`, and writes/flushes.

`render_styles` clamps its window width to at least 24 and caps the card at
`MAX_CARD_WIDTH = 80`. On wider terminals the card is left-aligned at 80
columns; it does not stretch blocks across the window. All line building, sample
wrapping, and notes use the capped `card_width`.

The renderer emits:

1. A ribbon spanning the card width, using `RIBBON_ORDER =
   [1, 3, 2, 6, 4, 5, 9, 11, 10, 14, 12, 13]` (red, yellow, green, cyan, blue,
   magenta, then bright variants). `ribbon_slots(width)` assigns one contiguous
   band per slot across the full card width. It uses foreground `█` cells. It is a
   **stepped theme ribbon**, not a truecolor gradient. Themes where base and
   bright slots duplicate (Oceanic-Next) produce wider bands, which is expected.
2. Two sets of eight swatches in `0..8` and `8..16`. `swatch_layout(card_width)`
   chooses:
   - 8 columns at width ≥ 64
   - 4 columns at width 32–63
   - 2 columns below 32
   Each swatch is a run of spaces with `Style::bg(slot)` and width
   `slot_width - 2` (clamped to at least 1). Numbers are centered under the
   colored block, not under the full slot. Rows are filled, then labels, then
   the next row. At the 80-column cap this is 8 columns × 10-cell slots, with
   8-cell colored blocks and 2-cell gaps — the reference proportions. Tests
   assert the card does not grow at window widths 100/140/170.
3. One or more style lines. At width ≥ 79 everything fits on one line:
   `Styles: bold   normal bright   normal bright   underline   selection   cursor▮`
   - `bold`: with metadata, the scheme's truecolor foreground + SGR 1. Without
     metadata, default foreground + SGR 1.
   - red and green pairs: `normal` uses base 1/2; `bright` uses bright 9/10.
     This separates palette brightness from the bold attribute.
   - `underline`: default foreground + SGR underline.
   - `selection`: with metadata, truecolor foreground + truecolor
     `selectionBackground` on the word. Fallback: `Style::fg(8).with_reverse()`.
   - `cursor`: with metadata, the block cell has a truecolor background of
     `cursorColor`. Fallback: a reversed default cell.
   `wrap_samples(&groups, width)` adds groups one at a time, separated by three
   spaces; continuation lines indent with eight spaces under the first sample.
   Widths below 79 wrap.
4. A blank line and a dynamic note:
   - metadata resolved:
     `<Scheme> | bold/selection/cursor from profile metadata; palette live ANSI.`
   - fallback:
     `Note: selection/cursor blocks are app samples, not terminal chrome.`

Tests in this module cover exact background SGR for all 16 slots, label
presence, the ribbon slot sequence, fallback style attributes, themed RGB SGR
for bold/selection/cursor, the two notes, one-line layout at 79/80 vs wrapping
at 78, the 80-column cap and proportional swatch geometry, line widths across
24–170 columns, fallback output containing no RGB or extended codes, and the
swatch-column thresholds. If you change ribbon order, sample spacing, the
layout cap, or a note, update these tests, README, and this section.

Do **not** turn the ribbon into a fixed RGB or 256-color rainbow here. A smooth
truecolor spectrum would be a separately labeled terminal-capability test and
would violate this module's live-theme contract.

## Color matrix (`color_table.rs`)

`table` (aliases `colortool`, `ct`) prints a foreground × background matrix
using only `ansi::Style` for its cells, with no RGB in the matrix. It calls
`theme::load_scheme_name()` for an optional plain theme header and
`theme::load_active_theme()` for the optional `Cur`/`Sel` legend swatches. It is
a separate module because it has two layout variants and stricter
geometry/width rules.

### Variants and data

- `Command::Table { extended, compact }`; `extended == false` is the default.
- `Variant::Legacy` rows (18): `m`, `1m`, then for each base 0–7 both
  `30+base` m (normal) and `1;30+base` m (bold). Columns (9): `def` for the
  default background, then `40m`–`47m`. Data cells use base foreground
  0–7 (+ SGR bold on the `1;3xm` rows, default fg for `m`/`1m`) on background
  None or 0–7.
- `Variant::Extended` rows (17): `39m` (default fg), then for each base 0–7:
  `30+base` m and `90+base` m. Columns (17): `49m` (default bg), then for each
  base 0–7: `40+base` m and `100+base` m. Foregrounds map to slots 0–15 and
  backgrounds to slots 0–15. This is the `--all` / `-a` / `--allcolors` /
  `--bright` variant.
- Every data cell shows `gYw`. Matrix header labels and row labels use no
  row/column styles and are written as plain text. The exception is the
  `Cur`/`Sel` legend at the start of the first header line: when
  `load_active_theme()` resolves, those labels are truecolor metadata swatches
  (see below). Every cell emits its own `Style::sgr()`, sample, and `RESET`, so
  no color can leak to the next cell or prompt.
- Keep labels exactly as printed in the references. They deliberately expose
  old and new SGR spellings (`1;30m` vs `90m`) rather than normalizing them.
- The `1;3xm` rows intentionally use classic base colors + SGR bold, so profile
  `intenseTextStyle` controls whether they brighten, become bold, or both. Do
  not switch these rows to explicit bright slots or the RGB bold workaround.

### `Cur`/`Sel`/`def` header legend

- The first header line of each table starts with the row-label field occupied
  by `Cur` and `Sel`. Regular mode gives each 4 cells (`Cur ` + `Sel `); compact
  mode gives each 3 cells (`CurSel`), so the existing 50-column width is
  unchanged. The `def` label is the first matrix column's label in the legacy
  variant; the extended variant keeps its explicit `49m` label.
- When `ThemeMeta` is available, `Cur` is drawn with `theme.background` as label
  foreground on `theme.cursor_color` background; `Sel` uses `theme.foreground` as
  label foreground on `theme.selection_background`. This is the only truecolor
  output in this module and is emitted as an explicit truecolor SGR only for
  those labels. The rest of the line begins after a `RESET`.
- If chrome metadata is unavailable, the same `Cur`/`Sel` labels are printed
  plain (no RGB). The `def` label is always plain.
- Only the first header section shows the legend. In compact extended mode the
  second (bright-background) header retains its blank leading field.
- Width guards run before the matrix is built, so a too-narrow `table` still
  returns only the plain theme heading (if resolved) plus guidance; there is no
  legend in that message.

### Geometry

`Layout::for_mode(compact)` holds `label_text_width`, `label_gap`, `cell_width`,
`cell_gap`; total width is
`label_text_width + label_gap + columns*cell_width + (columns-1)*cell_gap`.

| Mode | label field | cell width | gap | total |
| --- | --- | --- | --- | --- |
| Regular | 8, left-aligned (ColorTool tab-stop field) | 7 | 1 | legacy 79; extended 143 |
| Compact | 6, left-aligned | 4 | 1 | legacy 50; extended max 50 |

Regular legacy geometry is verified against the local `ColorTool.exe -c`
(expanded with 8-column tabs): `gYw` positions `[10, 18, 26, 34, 42, 50, 58,
66, 74]`, headers `40m`–`47m` at `[18, 26, …, 74]`, and lines 79 cells wide.
The `Cur`/`Sel` legend occupies cells 0–7 of the header line, `def` is centered
in the first matrix cell (columns 8–14), and none of the sample positions shift.
ColorTool paints via Win32 `ConsoleColor`; this tool uses the literal ANSI SGR
in each label. Matching geometry/labels is required; matching ColorTool's old
console color behavior is explicitly **not**. `tests` in `color_table.rs` lock
the geometry. A resolved theme inserts a plain `Theme: <name>` line plus a blank
line before the matrix, adding two lines without changing any matrix geometry.

### Width handling and compact sections

- `print_colortool_table` passes `console::terminal_width()` as an `Option`, the
  resolved scheme name, and `load_active_theme()` for the legend. `None` window
  width means redirected output: render the requested layout with no guard.
- `render_colortool_table(window_width, variant, compact, theme_name, theme_meta)`
  compares the window against `required_width(variant, compact)`:
  - Legacy regular 79; extended regular 143.
  - Compact legacy 50; compact extended uses 50 because its widest section
    (normal backgrounds) is 50.
- If it does not fit, the function returns guidance (no table), preceded by the
  plain theme heading when a name resolved:
  - if regular does not fit but compact would, it says "Retry with --compact"
    and gives the compact width;
  - if neither fits, it tells the user how wide the window must be and mentions
    `--compact`;
  - if already compact, it tells the user to widen.
- Regular extended uses one 17-column matrix. Compact extended is split into
  two stacked matrices: normal backgrounds (default + 40m–47m, 9 columns,
  width 50) and bright backgrounds (100m–107m, 8 columns, width 45), separated
  by one blank line. All 17 foreground rows repeat in both sections. This is
  what keeps four-character code headers readable while fitting ≤50 columns.
- Do not silently auto-select compact. The choice is an explicit flag; the
  user approved this after asking for compact mode.

Tests cover label sets/order, row counts, widths, exact ColorTool column
positions, per-cell SGR codes, the extended bright slots, compact sectioning,
fit/refusal messages, redirected output, optional plain theme headers, the
`Cur`/`Sel`/`def` legend, truecolor legend values, plain-label fallback, and the
absence of RGB/256-color codes in the matrix cells.

## Escape-code table (`escape_table.rs`)

`codes` (aliases `colortest`, `colortest-16b`, `16b`) is a clean-room ANSI
implementation of the `colortest-16b` / `colortable16.sh` layout. It uses only
`ansi::Style` for its cells, with no RGB; `theme::load_scheme_name()` supplies
only the optional plain theme header.

- `print_escape_table` → `render_escape_table(window_width: Option<usize>,
  compact, theme_name: Option<&str>)`.
- Header text (kept in the constants `TITLE_1`, `TITLE_2`, `HEADER`):
  with a resolved name, `Theme: <name>`, a blank line, then
  `Table for 16-color terminal escape sequences.`,
  `Replace ESC with \033 in bash.`, blank line,
  `Background | Foreground colors`, then a dashed rule. Without a name, keep
  the leading blank line before the title.
- Normal rows: for each background 40m–47m, print a regular row (`30m`–`37m`)
  and a bold row (`1;30m`–`1;37m`), each prefixed ` ESC[40m   | ` (with that
  group's background number). Cells contain the literal colored text:
  ` [30m  ` (regular, 7 cells) and ` [1;30m` (bold, 7 cells). After both rows
  print a dashed rule. End with a blank line. No default-background row and no
  bright backgrounds 100m–107m (unlike `table --all`).
- Cell colors are `Style::fg_bg(base, bg)` for regular rows and the same
  `.with_bold()` for bold rows. Every cell resets. Bold cells do **not** use
  RGB; profile `intenseTextStyle` behavior is intentionally visible here.
- Normal width is 69. Title 1 is 45 characters; header and dashes fit 69.
- Compact width is 45. Each background has four colored rows:
  regular 30–33, regular 34–37, bold 1;30–1;33, bold 1;34–1;37. Prefix stays
  ` ESC[40m   | ` (13 cells); each compact cell is 8 cells wide:
  ` [30m   ` (regular) and ` [1;30m ` (bold), four per line. 13 + 4×8 = 45.
  This avoids run-together bold labels and still fits the longest title.
- Width guard mirrors `table`: regular needs 69; compact needs 45.
  A too-narrow regular window says "Retry with --compact" when 45+ columns are
  available; otherwise it tells the user to widen. Compact says widen. `None`
  (redirected output) bypasses the guard. A resolved theme header still precedes
  any guidance message.
- The reference screenshot's article title ("VSCode Theme for Windows
  Terminal") and window title bar are not part of the command output. Only the
  explanatory terminal text and table are reproduced.

Tests cover text/cell sizes, exact title/header text, background groups,
regular/bold row counts, literal code labels, SGR pairing, resets, compact
45-column output, regular 69-column maximum, width guidance, optional plain
theme headers, and no RGB/256-color codes.

## htop-like view

### Palette

`HtopPalette::new(depth)` is the mapping from htop semantic roles to ANSI slots.

- 16-color mode follows the semantic roles in htop's default table: default
  text, black-on-cyan function bar, black-on-green header, black-on-cyan
  selection, cyan meter labels/values, bold accents, and gray.
- 256-color mode intentionally promotes bold accent roles to explicit bright
  slots (for example bold cyan uses 14 instead of bold base 6) and uses fixed
  xterm-256 gradient indexes for meter fills. This is an **illustrative
  stress-test variant**. Stock htop's default scheme is basically the 16-color
  fixture; do not describe the 256 variant as an exact htop screenshot.
- Most htop surfaces use `Style::default()` backgrounds, so the theme
  background is visible through the page.

### Layout and fixtures

- Top row: `Main`, `I/O`, `Setup` tabs.
- Summary: `draw_tasks`, `draw_load`, `draw_uptime`. At width ≥ 100 they share
  one row (tasks left, load near 40% width, uptime right-aligned); otherwise
  tasks are on row 1 and load/uptime on row 2.
- Four CPU fixtures live in `CPU_FIXTURES`; the rendered core count is 4 when
  there are two CPU columns or at least 23 rows of mock area, else 2.
- CPU meters become two columns at width ≥ 100. Memory and swap are
  full-width rows below.
- `draw_bar` paints only the filled part; unused trough is plain spaces inside
  the meter brackets. Filled cells use `█`, colored per CPU/memory category.
  In 256-color mode, `bar_style` picks from per-category xterm-256 shade ramps
  and uses a global intensity ramp across the filled part. Empty cells are not
  painted with a background color.
- Process table columns adapt by width in `columns_for_width`:
  - width < 88: PID, USER, S, CPU%, MEM%, TIME+, Command
  - 88 ≤ width < 112: add PRI, NI, VIRT, RES (no SHR)
  - width ≥ 112: full set including SHR
- `PROCESSES` contains invented fixture rows. `SELECTED_ROW = 2` selects the
  `ffmpeg` row. Do not make the fixture data look like real machine data.
- Process colors use theme slots: base names bold cyan, args default, kernel
  threads magenta, thread names bold green, run-state green, D-state bold red,
  high priority red, low priority green, RES values cyan/green, times cyan.
- The bottom bar and HUD are rendered separately. F-key labels are decorative;
  only the HUD keys (`c`, `d`, `Esc`, `q`) and `F10`/Ctrl+C do anything.
- The sort dialog is a static two-column palette test with `CPU%` selected. It
  exposes header, selection, cyan text, dim hint, and default background.
  `d` toggles it. It is not a real sort menu.

### If you change htop

- Keep the selected row visible at every supported size.
- If you add a column, update `columns_for_width`, `Process::value`, and the
  width-threshold tests.
- If you add cores, add fixture data and ensure CPU rows still leave room for
  the process table at 64×18.
- If you add a new meter category, add a `BarKind`, both style branches, and
  gradient (if 256 mode should use one).
- If you change gradient indexes, remember these are fixed palette colors, not
  theme-derived shades.

## mc-like view

### Skins

`McPalette::new(depth)` maps the two supported skins:

- 16-color `default.ini`: blue panels, cyan menu/selection bars, yellow headers,
  cyan input focus, blue hotkeys, file-type highlights, etc. Named mc colors in
  that skin map to ANSI slots (for example `lightgray` → 7, `white` → 15,
  `yellow` → 11, `brightgreen` → 10, `brown` → 3, `gray` → 8).
- 256-color `modarin256.ini`: fixed extended UI colors. Panels use 252 on 237,
  selection 253 on 23, menu/dialog 252 on 239, focused dialog controls 228 on
  23, inputs 187/144 on 235, buttons 253 on 236 with 214/238 hotkeys, and
  file-kind indexes listed in `file_style`.
- In 256 mode, the hint row, prompt, and HUD use the live theme defaults. That
  is deliberate and is also what modarin256 does for `hintbar`/command line.
  Do not switch those to fixed colors if you want to preserve that contrast
  with the 16-color mode.
- The 256 dialog uses double box borders; the 16 dialog uses single borders.

### Layout and fixtures

- Top row: `Left File Command Options Right Help`, with first-letter hotkeys in
  the hot style. The top menu is always the mc menu style, not the live theme
  defaults (except where the selected skin says so).
- Panels are equal-ish halves with a one-column gap:
  `left_width = (width - 1) / 2`, right starts at `left_width + 1`.
- `draw_panel` fills the panel with core colors, draws the frame, overlays the
  path title in header colors, then renders rows. Selection is filled from
  `x + 1` for `width - 2` cells so it never overwrites the frame.
- `LEFT_FILES` / `RIGHT_FILES` are invented listings. `LEFT_SELECTED = 1` selects
  `src/`. `LEFT_PATH` and `RIGHT_PATH` document the mocked locations.
- Metadata (size/date) only appears at panel width ≥ 38. Date field width is
  **12** (`DATE_WIDTH`), size width is 5. The name width is `width - 23` when
  metadata is visible. If dates are truncated again, this arithmetic is the
  first place to check; there is a regression test for a full date.
- File colors come from `FileKind` via `file_style`: directory, normal,
  document, executable, archive, graph, database, temp, special, media, source,
  symlink, broken link, and core. Missing fixture data should be added there,
  not painted ad hoc in `draw_panel`.
- Bottom three rows: hint (theme default), prompt (theme default), function
  bar (mc button styles). The function bar is decorative.
- The Copy dialog is a static color test: title, body, two input fields, a
  focused checkbox row, an unfocused second checkbox, and two buttons. It uses
  field/selection/hot/focus styles, not real file operations.

### If you change mc

- Update both skin branches together if you introduce a new palette field.
- Keep panel fills behind selection/dialog overlays; otherwise old frame cells
  show through when toggling depth.
- If you add a file kind, add it to `FileKind`, both `file_style` branches, and
  at least one fixture list.
- If you add a dialog row, increase `dialog_height` and keep the overlay inside
  the mock area (above the HUD). Remember the 18-row minimum screen.
- Do not "fix" poor contrast for a specific theme inside mc fixtures. The tool's
  job is to expose that interaction. See the theme assumption below.

## Dialog and HUD behavior

- `ScreenState { depth, dialog }` is the entire mutable screen state.
- `views::render_screen` composes page → dialog → HUD. Below-minimum screens
  skip the page/dialog and draw only the size message plus HUD.
- HUD uses default fg/bg (live theme) with the current depth label in bold.
  It includes `show-colors`, view label, depth, toggle/dialog keys, and quit.
  At narrow supported widths it falls back to compact text. Full dialog hint
  text needs at least 80 columns; htop's minimum is 64, where the compact form
  is used.
- If you add a new view, `ScreenKind::label()` is used in the HUD and CLI, and
  `render_screen` needs minimum sizes, page dispatch, optional dialog dispatch,
  and tests. See "Adding a screen".

## CLI and key handling

`cli::parse` accepts:

- `-c`, `--current`, `palette` → live palette; no extra arguments.
- `styles` / `style` / `--styles` / `-s` → live style card; no extra arguments.
- `table` / `colortool` / `ct` with optional `--compact` and the bright flag
  aliases `--all`, `-a`, `--allcolors`, `--bright`; default is the legacy
  ColorTool-style matrix, not bright.
- `codes` / `colortest` / `colortest-16b` / `16b` with optional `--compact`.
- `rate` with optional `--prompt`, `--htop`, and `--mc` area flags → readable
  text rating. No flags selects all three; flags select their non-empty subset.
  Repeated/unknown flags are rejected.
- `htop` / `mc` with optional `--colors 16|256` or `--colors=16|256`;
  default 16; duplicate flags are rejected.
- `-h`, `--help`, `help`, `-V`, `--version`, `version`.

To add a key:

1. Add a variant (or use `Char`) in `console::ConsoleKey`.
2. Map the Win32 virtual key / Unicode character in `console::decode_key`.
3. Handle it in `app::apply_key`. That function returns `true` only to quit.
4. Add pure tests in `app.rs` and key-decoding tests in `console.rs`.
5. Document it in the README controls table and help/usage if it is a
   command-level feature.

Current mapping:

- `c`/`C`: depth toggle; no dialog change.
- `d`/`D`: dialog toggle.
- `Esc`: force dialog closed; never exits.
- `q`/`Q`, `F10`, Ctrl+C: exit.
- Pressing/releasing other keys does not change state. The raw-input layer
  tracks pressed virtual keys to ignore auto-repeat down events, and it
  consumes key-up events internally.

## Console layer (`src/console.rs`) — handle with care

This module is intentionally small but unsafe/FFI-heavy. It links against
`kernel32` only:

`GetStdHandle`, `GetConsoleMode`, `SetConsoleMode`,
`GetConsoleScreenBufferInfo`, `ReadConsoleInputW`.

- `Session::enter` saves input/output modes, puts stdin into raw key-event mode
  (no echo, no line input, no processed input, no mouse/quick-edit, window
  events enabled, VT input cleared), enables VT processing on stdout, stores
  the original modes/handles in atomics for a panic hook, and enters the
  alternate screen with cursor hidden.
- `Session::next_event` reads single `INPUT_RECORD`s, returns window-size events
  as `Resize`, filters key-up events, ignores repeats while pressed, and
  returns only recognized keys. UI copy must not be added to this loop.
- `Session::size` reads the visible console window from
  `ConsoleScreenBufferInfo.srWindow`, not the scrollback buffer size. Fallback
  is 80×24.
- `Drop for Session` writes reset/show-cursor/leave-alternate-screen, restores
  both original modes, and clears the saved-handle atomics. The panic hook does
  the same restoration before the original panic hook prints. Both paths are
  intentional; keep them idempotent.
- `app::event_loop` reads the size at the top of every iteration. On a change,
  it calls `Session::clear()` and redraws. `ConsoleEvent::Resize` only wakes the
  loop. Do not use the raw event dimensions without also confirming via
  `Session::size`.
- htop/mc require an interactive console. If stdin/stdout is redirected or the
  process is outside a VT-capable console, `enter` returns a descriptive
  `io::Error`. `-c` works with redirected output by design, and
  `console::enable_vt_output` is a no-op guard in that case.
- `InputRecord`, `KeyEventRecord`, union size/alignment, and the `KEY_EVENT` /
  `WINDOW_BUFFER_SIZE_EVENT` values mirror the Win32 ABI. `KeyEventRecord` is
  16 bytes; `InputRecord` is 20 bytes on Windows (u16 event type, padding, then
  the 4-byte-aligned union). If you edit these structs, re-test in a real
  Windows Terminal. Unit tests cover key decoding, not the ABI.
- The module has no non-Windows fallback. If cross-platform support is ever
  requested, gate it with `#[cfg(windows)]` and provide an equivalent module;
  do not half-port the ANSI renderer.

The terminal path was verified interactively with Windows Terminal 1.25:
launching the palette, style card, and both interactive screens, toggling depth
and dialogs, quitting, restored prompt/cursor, and the printed cards. The styles
card was checked by eye under Oceanic-Next, including resolution of the active
scheme name and visibly bold, correctly colored selection/cursor samples.

## Theme assumptions and a real observation

At the most recent check, the default PowerShell profile uses **Oceanic-Next**:
background `#121B21`, foreground `#B3B8C3`, selectionBackground `#3E4953`, and
cursorColor `#B3B8C3`; its base/bright chromatic pairs are mostly duplicates.
That profile sets `"intenseTextStyle": "bright"`. Under that setting Windows
Terminal intentionally suppresses the bold face for classic-color SGR 1, which
is why the first implementation's `bold` sample looked normal. The current card
resolves the active scheme metadata and emits RGB + SGR 1 for the bold sample;
Windows Terminal 1.25 renders it as actual bold. The card was visually verified
with this theme: `bold` is bold, `selection` is `#B3B8C3` text on the real
`#3E4953` selectionBackground, and `cursor` is a `#B3B8C3` block (the real
cursorColor). The card's note showed `Oceanic-Next | ...`.

The reference image appears to come from a slightly different Oceanic-Next
variant (its selection block was around `#4F5B66` and its cursor around
`#C0C5CE`), so exact hex values can differ. The tool must follow the live
profile's scheme metadata, not match the reference image numerically.

An earlier observed theme, **Aurora Drift**, mapped `black` to `#aab7c8` (a
light gray) and `blue` to `#6ea8ff`. Because the htop default scheme paints
headers and selection text black on green/cyan, and the mc default skin paints
black on lightgray, both 16-color fixtures show visibly low-contrast text with
that theme.

That is **not a bug in the renderer**. It is the interaction the tool exists to
expose. Do not add fixture-specific compensation such as "if black is bright,
use white instead." If you want a different theme, switch the active Windows
Terminal profile from outside the tool.

## Testing, build, and release

```powershell
cargo test --offline
cargo build --release --offline
```

The GNU target and linker are set in `.cargo/config.toml`
(`x86_64-pc-windows-gnu`, `x86_64-w64-mingw32-gcc`). A MinGW-w64 linker must be
on `PATH` for the GNU build. No crates are fetched, so no registry access is
needed.

Formatting: use `rustfmt --edition 2021` on the Rust files. On the original
build host the default MSVC toolchain lacked the `rustfmt` component, while
`$HOME\.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin\rustfmt.exe` was
available. That is an environment quirk, not a project dependency.

After a release build, refresh the convenience copy:

```powershell
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\x86_64-pc-windows-gnu\release\show-colors.exe dist\show-colors.exe
```

Tests are unit tests compiled into the binary. They do not launch a TTY and do
not need Windows Terminal. When you add/remove tests, update the count in this
file and in README if it is still stated there.

The styles-card tests guard palette-only behavior for ribbon/swatches (classic
SGR backgrounds for all 16 slots, fallback no `38;5;` / `48;5;` / RGB,
attribute checks, wrapping, and the 80-column cap). Themed tests guard the
expected truecolor RGB for bold/selection/cursor and both note variants.
`theme.rs` tests guard JSONC parsing and active-profile metadata resolution.
`color_table.rs` and `escape_table.rs` tests guard their label/layout
geometry, ANSI-only SGR mapping, compact splitting, width guidance, and
redirected-output behavior. The palette/table/codes tests also guard the
optional plain `Theme:` header, including resolved vs unresolved names and
header presence with width guidance, and the table tests guard the `Cur`/`Sel`/
`def` legend, truecolor metadata values, and plain-label fallback. `rate.rs`
tests guard WCAG math, status
classification, base/effective weights for every area subset, counts, bold
resolution, subset report formatting/scope, both 17-pair CVD-friendly verdicts
(including one low palette slot and one low default foreground), and the
no-rating fallback;
`theme.rs` additionally guards embedded built-ins, `intenseTextStyle`, and the
name-only incomplete-scheme/default-profile path. README states the current test
count; update it when adding tests.

### Manual terminal checklist (after UI/console changes)

Run in a **new test tab** inside Windows Terminal with a known active scheme:

1. `show-colors.exe styles` — the card is 80 columns wide at most, with 8-cell
   swatches and 2-cell gaps (8 per row); labels are centered beneath, and the
   style line includes a visibly bold `bold`, both normal/bright pairs,
   underline, selection, a cursor block, and the note. Under Oceanic-Next the
   note should name that scheme, the selection block should use the actual
   slate `#3E4953` background with light text, and the cursor block should be
   the actual `#B3B8C3` cursorColor. This specifically guards against the two
   regressions reported by the user: non-bold bold text and the old brightBlack
   selection approximation. Check no color bleeds into the prompt. If the note
   says "app samples", metadata lookup failed; debug `theme.rs`/WT_PROFILE_ID.
2. `show-colors.exe -c` — 16 cards, readable labels, no color bleeding into
   the prompt; base/bright side by side at wide width. When a scheme name
   resolves, a plain `Theme: <name>` line appears below the title with no ANSI
   styling.
3. `show-colors.exe table` — 79-column legacy matrix: 18 foreground rows,
   default + 40m–47m columns, left-aligned labels, samples at columns
   10/18/…/74, default-colored matrix headers, and every cell resets. Run the local
   `ColorTool.exe -c` for label geometry; colors should be compared as
   ANSI-correct semantics, not ConsoleColor parity. A resolved name adds a plain
   `Theme: <name>` line plus a blank line above the matrix without shifting any
   column. The first matrix header must start with `Cur` and `Sel` swatches,
   followed by `def` over the default-background column; the swatches should
   use the active scheme's cursor and selection colors. With chrome metadata
   unavailable the labels remain but are plain.
4. `show-colors.exe table --all` on a window narrower than 143 columns should
   print guidance, not a broken table. On a wide window verify the 17×17
   default/30–97 × 40–47/100–107 labels and cell colors. `table --compact`
   (legacy) must fit 50 columns; `table --bright --compact` / `table -a
   --compact` must show two stacked sections at ≤50 columns. The extended
   variant keeps `49m` as the default-background header; compact mode uses
   3-cell `Cur`/`Sel` legend cells.
5. `show-colors.exe codes` — heading/explanation, header, eight background
   groups with regular and bold rows, literal ANSI-code labels, 69-column max,
   and clean resets. `codes --compact` must remain within 45 columns with four
   colored lines per background; check no labels run together. A resolved name
   adds a plain `Theme: <name>` line plus a blank line before the title.
6. `show-colors.exe htop` — complete header/meters/table/function bar/HUD;
   selected row visible; table columns not overlapping at 80-ish columns.
7. Press `c` — HUD changes to `256 colors`; gradients appear in meters; press
   again to return.
8. Press `d` — sort dialog appears with cyan border, header strip, selected
   `CPU%` cell, and dim preview note; `d`/`Esc` closes it.
9. Press `q` or `F10` — prompt returns, cursor is visible, colors are reset,
   and the previous normal screen is intact.
10. `show-colors.exe mc --colors 256` — two panels with complete dates, fixed
    dark skin colors, theme-colored hint/prompt/HUD; `d` shows the double-border
    Copy dialog; `c` swaps to the blue 16-color panels while keeping the dialog;
    close dialog and quit.
11. `show-colors.exe rate` — plain text, no ANSI color or alternate screen;
    the scheme name matches the `styles` note, weights read
    `prompt 40% | htop 40% | mc 20%`, category totals are 13/11/21 checks, and the
    overall percentage matches `0.4*prompt + 0.4*htop + 0.2*mc`. Every pair
    below 4.5:1 is listed with marginal/fail status and hex values. Under the
    profile's bold handling, bold htop accents should use base or bright slots
    accordingly. The `CVD-friendly rate` line must reflect the 17-pair rule:
    default foreground plus all 16 ANSI slots against the default background.
    It stays present for every area subset and never changes the overall
    percentage; with ANSI black near the background it is typically Below AA.
    Then check subsets: `rate --prompt` shows only prompt at 100%
    and equals the prompt percentage; `rate --prompt --htop` shows 50/50 and
    their mean; `rate --prompt --mc` shows 66.7/33.3. Skipped areas must not
    appear in the scores or failure list. Outside Windows Terminal (or with
    unresolvable metadata), run
    redirected output and confirm it says `No rating was calculated.` and shows
    no fake percentage.
12. Optionally shrink below the minimum to check the fallback; resize, then
    resize back. This path is not covered by automated tests.
13. Close only the test tab and leave other Windows Terminal tabs/windows as
    they were.

## Recipes

### Adding a screen

1. Add a `ScreenKind` variant and update `label()`.
2. Extend `cli::parse`, `USAGE`, `help()`, usage tests, and README commands.
3. Create `src/views/<name>.rs` with:
   - optional private palette(s);
   - `draw_page(canvas, state, mock_height)`;
   - optional `draw_dialog(canvas, state, mock_height)`;
   - fixture data and tests.
4. Declare it in `views/mod.rs`, choose minimum width/height, and add dispatch
   arms in `render_screen`. `draw_hud` already takes `ScreenKind`; its compact
   fallback may need adjusting for a longer name.
5. 16-color test: render page and dialog, assert every explicit fg/bg index is
   `< 16`. 256-color test: assert at least one `>= 16` if the fixture uses
   extended colors. Add layout tests across supported sizes and both depths and
   dialog states.
6. Keep the HUD row untouched by the view. Update README and, if the product
   shape changes, this file.

### Adding a color decision to a fixture

- Prefer an existing palette field or a `BarKind`/`FileKind` variant over an
  inline index.
- Ask: should this be theme-controlled (index 0–15, or `None` for defaults) or
  fixed extended (>= 16 only in 256 mode)?
- In 16-color mode never use > 15.
- Update both depth branches and tests. If the real application/skin doesn't
  use that color, don't pretend it does; add a clearly labeled test variant or
  keep it out.

### Changing the color tables

- `color_table.rs` owns `Layout`, `Variant::{Legacy, Extended}`, row/column
  specs, width checks, and the compact section split. If you change labels or
  rows, update the expected row/column sets, widths, and geometry tests. Keep
  the regular legacy geometry matching ColorTool's tab-expanded 79-column
  layout unless the user explicitly asks to diverge.
- Width constants are derived, not hardcoded in one place:
  regular legacy 79, regular extended 143, compact legacy/extended 50, codes
  regular 69, codes compact 45. Changing a cell width/label field changes all
  of these; rerun narrow-window tests and update README.
- Do not add automatic compact fallback. Regular too-narrow output must show
  guidance and suggest `--compact` when it would fit. Redirected
  (`window_width == None`) must always render the requested layout.
- `escape_table.rs` owns title/header text, background/foreground loops, regular
  vs bold labels, compact four-column row splitting, and width guidance. If you
  change compact splitting, ensure titles still fit the 45-column compact
  width and that every foreground code still appears once per background group.
- Both tables use `ansi::Style` cells and reset after every cell. `codes` may
  only call `load_scheme_name()` for the optional plain `Theme:` line. `table`
  may also call `load_active_theme()` for the `Cur`/`Sel` legend swatches, using
  `ThemeMeta`/`Rgb` only for those labels; its matrix cells, `def`, and code
  headers must stay indexed/plain. Never import `CardStyle` into either module.
  Keep geometry tests comparing the matrix body, optional theme lines, and the
  legend separately.
- The reference `codes` output is from `colortest-16b` /
  `colortable16.sh`; this is a clean-room layout reimplementation, not a copied
  script. Keep the terminal content, not the article's branding/window chrome.

### Adding a new color depth (for example, truecolor preview)

Do not treat this as a small `ColorDepth` variant. Truecolor would bypass the
active theme and belongs to a separately labeled simulator/preview mode with
its own theme-source interface. The current palette-backed views must remain
live/indexed, and the styles card's ribbon/swatches must stay inside the live
16-color palette. `theme.rs` already provides read-only active-scheme metadata
for style samples; do not repurpose it to paint the palette from RGB. If the
user asks for a truecolor simulator, plan how arbitrary theme files/inputs are
supplied and how the UI labels simulation versus live colors before touching
the existing path. A smooth rainbow ribbon belongs to such a mode, not to the
live `style_card.rs` palette path.

### Changing the styles card

- Ribbon color order and banding: edit `RIBBON_ORDER` / `ribbon_slots`, then
  update the ribbon test, README, and this file. Keep it 12 chromatic slots.
- Proportion and cap: edit `MAX_CARD_WIDTH` / `swatch_layout` /
  `append_swatch_grid`; keep all 16 slots. The intended wide layout is an
  80-column card, 8 columns × 10-cell slots, 8-cell blocks, 2-cell gaps, with
  labels centered under blocks. Check windows 24/32/64/80/100/170 columns.
  Wider windows must not stretch the card.
- Style samples: edit `sample_groups`, keeping each group's plain width in
  mind. The single-line layout is 79 cells within an 80-column card; if you add
  text, update wrapping thresholds/tests and README.
- Themed samples use `CardStyle::new().with_fg_rgb(...)` / `.with_bg_rgb(...)`.
  Do not replace the bold sample's RGB foreground with classic ANSI default:
  the profile setting `intenseTextStyle: "bright"` suppresses classic SGR bold.
  Do not replace selection/cursor RGB with the fallback approximations when
  metadata is resolved.
- Keep both notes accurate (metadata-resolved vs fallback). Keep
  `theme_from_scheme`'s completeness requirement: no invented foreground,
  background, or selectionBackground; cursorColor defaults to foreground.

### Extending theme metadata

- `theme.rs` reads the active scheme from Windows Terminal settings/fragments
  or the embedded Windows Terminal built-in table, and only when `WT_SESSION`
  or `WT_PROFILE_ID` is present. Keep it read-only and best-effort.
- If you add a field to `ThemeMeta`, parse it in `theme_from_scheme`, add a
  synthetic-scheme test, pass it through `sample_groups` where relevant, and
  update both note variants and README if the note text changes. `background`
  was added for the table `Cur` label; `ThemeMeta` resolution now requires it.
- If you add a field needed by `rate`, update `RatingTheme`,
  `rating_theme_from_scheme`, the check definitions, and the synthetic-theme
  tests. Do not make `styles` require the full palette; the consumers have
  separate completeness requirements.
- The name-only path (`locate_scheme` / `resolve_scheme_name` /
  `load_scheme_name`) must not require selection, cursor, or palette values.
  `-c`, `table`, and `codes` use it for the `Theme:` label; when that lookup
  returns `None`, they omit the header instead of inventing a name. `table`
  separately uses `load_active_theme()` for its legend, so an incomplete scheme
  may still be named while the legend falls back to plain labels. Keep the
  name-only tests for incomplete schemes and default-profile/built-in
  resolution.
- Theme-name headers are plain default text. Do not style them with ANSI or RGB,
  and do not let them participate in table geometry. Palette places the line
  under its title; tables/codes place it before a blank line and their body. The
  table legend is not a theme-name header and is the only place RGB is allowed
  in `color_table.rs`.
- Inline schemes in `settings.json` and fragment `schemes` arrays take priority.
  Built-ins are included in `builtin_schemes.json` and resolved by
  `lookup_scheme` only when no document defines that name. Keep all 16 palette
  keys plus foreground/background for every embedded scheme; a built-in without
  a `selectionBackground` may still rate, while `styles` keeps its ANSI
  fallback. Never hardcode built-in colors in `style_card.rs` or `rate.rs`.
- When updating the embedded table, cite the Windows Terminal release/tag, add
  or update the built-in palette/fallback tests, and update README/this file.
  Do not invent missing colors or silently merge an old scheme with new values.
- Resolve candidate settings paths in the order defined by
  `settings_candidates`. If the active profile GUID is not in a candidate,
  the resolver returns `None`; never guess a different profile's scheme.
- The JSONC parser is deliberately small. If Windows Terminal introduces a
  value type the parser rejects, extend `Parser` and add a test; do not add a
  crate unless the user approves revisiting the zero-dependency rule.

### Changing the readability rating

- `rate` is the only scoring surface. Do not add contrast badges, warnings, or
  gates to the visual views, and do not make the visual commands fail because
  of a low rating.
- Keep the weighting contract visible unless the user explicitly changes it:
  base weights prompt 40%, htop 40%, mc 20%; the base constants stay fixed and
  the report prints effective weights. For an area subset, renormalize selected
  base weights by their sum; never leave a subset's weights summing to less
  than 100% or include skipped areas in the overall score. Do not replace the
  app percentages with a pooled pass count.
- Keep the CVD-friendly verdict separate from the weights. It always uses the
  default foreground plus all 16 palette slots against the default background
  at 4.5:1, and is AA+ only when every pair passes. Do not drop slot 0, use a
  marginal threshold, hide it for area subsets, or include it in the overall
  percentage without an explicit user decision.
- A check must describe a text pair that the 16-color fixture/document default
  actually uses. If you add or change a fixture role, update its `CheckDef`,
  labels, counts, tests, and README. Marginal remains a listed non-pass.
- If the user requests extra scope (non-text boundaries, 256-color variants,
  selection text, actual shell prompt parsing), treat it as a product decision:
  explain the changed interpretation and update weights/docs/tests rather than
  quietly mixing it into today's 45 text checks.
- Keep `rate` ANSI-free. Its Rgb values are used for contrast and printed as hex,
  never emitted as terminal color escapes.

### Changing the toolbar or HUD

- HUD is tool chrome and uses live theme defaults. Keep the depth readable.
- Full and compact forms are in `draw_hud`, selected by available width. Check
  htop at 64 columns, mc at 70 columns, and both dialog states.
- The bottom function bars are mock content and should stay visually separate
  from the HUD. Only the HUD and F10/Ctrl+C are real controls.

### Adding a dialog state

- `ScreenState.dialog` is currently a bool. More states would need an enum and
  updates in `apply_key`, tests, and HUD text.
- Draw dialogs from the view module after the page and before the HUD. Fill the
  full dialog rectangle first, then border/title/content.
- Every dialog must fit min width/height. Existing dialogs return early if
  their computed rectangle is too short; keep that guard.

## Pitfalls checklist

- [ ] No RGB / `38;2` / `48;2` in `ansi.rs`, palette, htop, or mc.
      `CardStyle::Rgb` is allowed only in `style_card.rs` for scheme metadata
      style samples. `rate.rs` may compute with scheme `Rgb` values and print
      hex text, but must emit no ANSI color. `color_table.rs` may use truecolor
      only for the two `Cur`/`Sel` legend swatches.
- [ ] `color_table.rs` and `escape_table.rs` paint matrix cells only with ANSI
      slots, no RGB or `38;5;`/`48;5;`, and reset after every cell. `codes` uses
      only `load_scheme_name()` for its optional plain `Theme:` header; `table`
      also uses `load_active_theme()` for the legend. Matrix cells, `def`, and
      code headers stay indexed/plain.
- [ ] The table header shows `Cur`/`Sel` swatches and `def` over the legacy
      default-background column. Cursor label foreground = theme background on
      `cursorColor`; selection label foreground = theme foreground on
      `selectionBackground`. Without chrome metadata the labels remain plain,
      and in compact extended mode only the first section shows the legend.
- [ ] `-c`, `table`, and `codes` show `Theme: <name>` only when the name resolves;
      unresolved names leave no invented header. The header is uncolored, and
      table/codes geometry tests measure the matrix body separately. `-c` keeps
      its cards/samples live ANSI.
- [ ] No >15 indexes in 16-color mode.
- [ ] `styles` ribbon/swatches remain live ANSI; fallback output has no RGB or
      `38;5;`/`48;5;`; themed RGB comes only from `ThemeMeta`.
- [ ] The 80-column cap, 8-cell blocks / 2-cell gaps, style wrapping at 79/78,
      and dynamic note (scheme name vs fallback) still match tests/README.
- [ ] The bold sample still uses truecolor foreground + SGR 1, and selection/
      cursor still use real selectionBackground/cursorColor when resolved.
- [ ] New theme-controlled surfaces use `None` background when they should
      inherit the active theme.
- [ ] No raw ANSI color strings in Canvas view code; go through `Style`/`Canvas`.
- [ ] Single-width glyphs only.
- [ ] Each row's cells fit within the canvas; metadata arithmetic matches field
      widths (`DATE_WIDTH = 12`, size width 5).
- [ ] Dialog repaints its whole area; HUD drawn last.
- [ ] Session `Drop` and panic restoration paths remain intact; no `abort`
      panic profile.
- [ ] CLI help/USAGE, controls table in README, and tests stay in sync.
- [ ] README claims about htop/mc 256 fidelity remain honest (htop 256 is a
      stress variant; mc 256 is modarin256).
- [ ] Theme metadata lookup remains read-only, handles JSONC/fragments/profile
      inheritance, and falls back cleanly when the profile or scheme is missing.
      Name-only lookup still works for an incomplete scheme and shares the
      settings/fragments/built-in precedence.
      `ThemeMeta` includes background; missing required fields return `None`.
- [ ] `rate` stays a separate command; visual views remain score-free;
      base weights are prompt 40 / htop 40 / mc 20. No area flags means all;
      flags select a nonempty subset and selected base weights renormalize by
      their sum. The report shows only selected areas, their effective weights,
      and their failures. Repeated/unknown flags are rejected.
      Thresholds are pass >=4.5, marginal 3.0–<4.5 (not a pass), fail <3.0;
      check counts are 13/11/21 and only 16-color fixtures are scored.
- [ ] CVD-friendly verdict remains binary and unweighted: AA+ only when the
      default foreground and every ANSI slot 0–15 meet >=4.5 on the default
      background; otherwise Below AA. The exact messages are printed, and the
      verdict appears for all area subsets.
- [ ] Rate pairs still match `views/htop.rs` / `views/mc.rs`: mc panel text is
      slot 7 on blue, htop bold checks resolve 6→14 / 2→10 / 1→9 only when
      `intenseTextStyle` is `"bright"`/`"all"`, and function-key labels are
      white on default.
- [ ] Built-in fallback has complete palettes for all embedded schemes, never
      overrides a matching settings/fragment scheme, and the unavailable-rate
      path prints `No rating was calculated.` with no percentage.
- [ ] `table` default still matches ColorTool's 79-column label/cell geometry
      and label sets; extended `--all` covers 90–97/100–107; compact variants
      fit 50 columns and stack the extended sections without run-together
      headers.
- [ ] `codes` regular fits 69 columns and compact fits 45 columns; compact
      splits into four colored lines per background and never jams bold labels.
- [ ] Table width guards: no wrapped table on too-narrow interactive windows;
      guidance suggests `--compact`; redirected output has no guard; regular
      mode is never auto-switched to compact.
- [ ] Manual TUI changes rechecked in a real Windows Terminal tab, then close
      only the tab you opened.

## Upstream references for fixture fidelity

- ColorTool behavior (`-c` prints the currently applied color table):
  <https://github.com/microsoft/terminal/blob/main/src/tools/ColorTool/README.md>
- htop default color schemes (roles, bold usage, gray handling):
  <https://github.com/htop-dev/htop/blob/main/CRT.c>
- Windows Terminal maintainer note that schemes affect the first 16 colors, not
  the whole 256-color palette:
  <https://github.com/microsoft/terminal/issues/2953#issuecomment-971527101>
- Midnight Commander stock 16-color skin:
  <https://github.com/MidnightCommander/mc/blob/master/misc/skins/default.ini>
- Midnight Commander stock fixed-256 skin:
  <https://github.com/MidnightCommander/mc/blob/master/misc/skins/modarin256.ini>
- Windows Terminal profile GUID environment variable (`WT_PROFILE_ID`):
  <https://github.com/microsoft/terminal/pull/4852>
- Windows Terminal profile appearance documentation (`intenseTextStyle`
  values: `"all"`, `"bold"`, `"bright"`, `"none"`):
  <https://learn.microsoft.com/windows/terminal/customize-settings/profile-appearance>
- Windows Terminal change that renders SGR 1 as bold when used with RGB or
  256-index colors, even when intense text is configured as bright only:
  <https://github.com/microsoft/terminal/pull/18903>
- Windows Terminal v1.25.3551.0 built-in scheme definitions embedded in
  `builtin_schemes.json`:
  <https://raw.githubusercontent.com/microsoft/terminal/v1.25.3551.0/src/cascadia/TerminalSettingsModel/defaults.json>
- WCAG 2.2 contrast minimum and relative-luminance/contrast-ratio definitions
  used by `rate`:
  <https://www.w3.org/TR/WCAG22/#contrast-minimum>
- ColorTool 2019 layout / pre-#12089 legacy table shape (the local
  `ColorTool.exe` is version `1.0.1904.29002`):
  <https://github.com/microsoft/terminal/pull/12089>
- iTerm2-Color-Schemes screenshot renderer, source of the `Cur`/`Sel`/`def`
  header convention (`Cur` cursor swatch, `Sel` selection swatch, `def` default
  background column). This project adopts that legend but keeps ColorTool's row
  labels and `gYw` samples:
  <https://github.com/mbadolato/iTerm2-Color-Schemes/blob/master/tools/screenshot_gen/renderer.py>
- `colortest-16b` / `colortable16.sh` reference used for the `codes` layout:
  <https://sources.debian.org/data/main/c/colortest/20110624-6/colortable16.sh>
- The "VSCode Theme for Windows Terminal" reference article/screenshot:
  <https://github.com/adstep/vscode-windows-terminal-theme>

The README links the upstream files for users; this section records why the
fixture colors were chosen. If a fixture is updated to track a newer upstream
version, update the relevant comment at the top of the view and the README's
16/256 explanation where needed.
