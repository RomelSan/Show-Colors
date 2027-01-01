//! Compact, non-interactive theme style card (`show-colors styles`).
//!
//! The ribbon and 0–15 swatches are live ANSI-index output and never use RGB.
//! The style samples use the active profile scheme's foreground,
//! selectionBackground, and cursorColor when that metadata can be resolved
//! (see `theme.rs`). Those samples are truecolor SGR so:
//! - the bold sample still draws a bold face when the Windows Terminal profile
//!   has `intenseTextStyle: "bright"` (SGR 1 plus RGB is rendered bold by
//!   Windows Terminal);
//! - the selection sample uses the real selectionBackground and foreground;
//! - the cursor block uses the real cursorColor.
//! If metadata is unavailable, the card falls back to live ANSI-only samples
//! and says so in its note.

use std::io::{self, Write};

use crate::ansi::{Style, RESET};
use crate::console;
use crate::theme::{self, Rgb, ThemeMeta};

const MIN_WIDTH: usize = 24;
/// Keep blocks proportional and close to the compact reference card. Wider
/// terminals leave unused space to the right instead of stretching the card.
const MAX_CARD_WIDTH: usize = 80;
const SAMPLE_PREFIX: &str = "Styles:";
const SAMPLE_SEPARATOR: &str = "   ";
const SAMPLE_CONTINUATION: &str = "        "; // width of "Styles: "
const FALLBACK_NOTE: &str = "Note: selection/cursor blocks are app samples, not terminal chrome.";

/// Red, yellow, green, cyan, blue, magenta, then their bright variants.
const RIBBON_ORDER: [u8; 12] = [1, 3, 2, 6, 4, 5, 9, 11, 10, 14, 12, 13];

pub fn print_styles() -> io::Result<()> {
    let window_width = console::terminal_width().unwrap_or(100);
    let theme = theme::load_active_theme();
    let output = render_styles(window_width, theme.as_ref());
    // Restore the console mode only after the bytes above have been written.
    let _vt_guard = console::enable_vt_output()?;
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(output.as_bytes())?;
    lock.flush()
}

/// Render a complete card followed by a blank line and a short note.
///
/// The card is capped at 80 columns on wide terminals. Widths below 24 are
/// treated as 24 so swatch labels stay usable. `theme` is the active profile's
/// scheme metadata, if it could be resolved.
pub fn render_styles(window_width: usize, theme: Option<&ThemeMeta>) -> String {
    let window_width = window_width.max(MIN_WIDTH);
    let card_width = window_width.min(MAX_CARD_WIDTH);
    let mut out = String::new();

    append_ribbon(&mut out, card_width);
    append_swatch_grid(&mut out, card_width);
    let groups = sample_groups(theme);
    for line in wrap_samples(&groups, card_width) {
        append_runs(&mut out, &line);
    }
    out.push_str("\r\n");
    let note = match theme {
        Some(theme) => format!(
            "{} | bold/selection/cursor from profile metadata; palette live ANSI.",
            theme.scheme_name
        ),
        None => FALLBACK_NOTE.to_owned(),
    };
    for line in wrap_plain(&note, card_width) {
        out.push_str(&line);
        out.push_str("\r\n");
    }
    out
}

/// One ribbon band per chromatic slot, trimmed to exactly `width` cells.
fn ribbon_slots(width: usize) -> Vec<u8> {
    if width == 0 {
        return Vec::new();
    }
    let count = RIBBON_ORDER.len();
    (0..width)
        .map(|column| {
            let band = (column * count) / width;
            RIBBON_ORDER[band.min(count - 1)]
        })
        .collect()
}

fn append_ribbon(out: &mut String, width: usize) {
    let mut active = None;
    for slot in ribbon_slots(width) {
        if active != Some(slot) {
            out.push_str(&Style::fg(slot).sgr());
            active = Some(slot);
        }
        // A foreground block keeps the ribbon independent of the cell
        // background and avoids leaking color into the following line.
        out.push('█');
    }
    out.push_str(RESET);
    out.push_str("\r\n");
}

#[derive(Clone, Copy)]
struct SwatchLayout {
    columns: usize,
    slot_width: usize,
    block_width: usize,
}

fn swatch_layout(width: usize) -> SwatchLayout {
    let columns = if width >= 64 {
        8
    } else if width >= 32 {
        4
    } else {
        2
    };
    let slot_width = width / columns;
    let block_width = slot_width.saturating_sub(2).clamp(1, slot_width);
    SwatchLayout {
        columns,
        slot_width,
        block_width,
    }
}

fn append_swatch_grid(out: &mut String, width: usize) {
    let layout = swatch_layout(width);
    for group_start in [0u8, 8] {
        let mut offset = 0usize;
        while offset < 8 {
            let start = group_start + offset as u8;
            let slots: Vec<u8> = (start..start + layout.columns as u8).collect();
            append_swatch_row(out, &slots, layout);
            append_label_row(out, start, layout);
            offset += layout.columns;
        }
    }
}

fn append_swatch_row(out: &mut String, slots: &[u8], layout: SwatchLayout) {
    for &slot in slots {
        out.push_str(&Style::bg(slot).sgr());
        for _ in 0..layout.block_width {
            out.push(' ');
        }
        out.push_str(RESET);
        for _ in 0..layout.slot_width.saturating_sub(layout.block_width) {
            out.push(' ');
        }
    }
    out.push_str("\r\n");
}

fn append_label_row(out: &mut String, first: u8, layout: SwatchLayout) {
    let line_width = layout.slot_width * layout.columns;
    let mut line = vec![' '; line_width];
    for offset in 0..layout.columns {
        let label = (first + offset as u8).to_string();
        let label_width = label.chars().count();
        let left_padding = layout.block_width.saturating_sub(label_width) / 2;
        let start = offset * layout.slot_width + left_padding;
        for (index, ch) in label.chars().enumerate() {
            if let Some(cell) = line.get_mut(start + index) {
                *cell = ch;
            }
        }
    }
    out.push_str(&line.into_iter().collect::<String>());
    out.push_str("\r\n");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ink {
    Default,
    Ansi(u8),
    Rgb(Rgb),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CardStyle {
    fg: Ink,
    bg: Ink,
    bold: bool,
    underline: bool,
    reverse: bool,
}

impl CardStyle {
    const fn new() -> Self {
        Self {
            fg: Ink::Default,
            bg: Ink::Default,
            bold: false,
            underline: false,
            reverse: false,
        }
    }

    const fn with_fg_index(mut self, index: u8) -> Self {
        self.fg = Ink::Ansi(index);
        self
    }

    const fn with_fg_rgb(mut self, rgb: Rgb) -> Self {
        self.fg = Ink::Rgb(rgb);
        self
    }

    const fn with_bg_rgb(mut self, rgb: Rgb) -> Self {
        self.bg = Ink::Rgb(rgb);
        self
    }

    const fn with_bold(mut self) -> Self {
        self.bold = true;
        self
    }

    const fn with_underline(mut self) -> Self {
        self.underline = true;
        self
    }

    const fn with_reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    fn sgr(&self) -> String {
        let mut codes: Vec<String> = vec!["0".to_owned()];
        if self.bold {
            codes.push("1".to_owned());
        }
        if self.underline {
            codes.push("4".to_owned());
        }
        if self.reverse {
            codes.push("7".to_owned());
        }
        push_ink(&mut codes, self.fg, true);
        push_ink(&mut codes, self.bg, false);
        format!("\x1b[{}m", codes.join(";"))
    }
}

fn push_ink(codes: &mut Vec<String>, ink: Ink, foreground: bool) {
    match ink {
        Ink::Default => {}
        Ink::Ansi(index) => {
            let base = if foreground { 30u16 } else { 40u16 };
            let bright = if foreground { 90u16 } else { 100u16 };
            match index {
                0..=7 => codes.push((base + u16::from(index)).to_string()),
                8..=15 => codes.push((bright + u16::from(index - 8)).to_string()),
                _ => {
                    codes.push(if foreground { "38" } else { "48" }.to_owned());
                    codes.push("5".to_owned());
                    codes.push(index.to_string());
                }
            }
        }
        Ink::Rgb(rgb) => {
            codes.push(if foreground { "38" } else { "48" }.to_owned());
            codes.push("2".to_owned());
            codes.push(rgb.r.to_string());
            codes.push(rgb.g.to_string());
            codes.push(rgb.b.to_string());
        }
    }
}

fn sample_groups(theme: Option<&ThemeMeta>) -> Vec<Vec<(&'static str, CardStyle)>> {
    let normal = CardStyle::new();

    // Windows Terminal treats SGR 1 with RGB as bold even when the profile's
    // intense-text mode is "bright". Using the scheme foreground here therefore
    // makes the bold sample visible without altering the user's profile.
    let bold_style = match theme {
        Some(theme) => normal.with_fg_rgb(theme.foreground).with_bold(),
        None => normal.with_bold(),
    };
    let selection_style = match theme {
        Some(theme) => normal
            .with_fg_rgb(theme.foreground)
            .with_bg_rgb(theme.selection_background),
        None => normal.with_fg_index(8).with_reverse(),
    };
    let cursor_block_style = match theme {
        Some(theme) => normal.with_bg_rgb(theme.cursor_color),
        None => normal.with_reverse(),
    };

    vec![
        vec![("bold", bold_style)],
        vec![
            ("normal", normal.with_fg_index(1)),
            (" ", normal),
            ("bright", normal.with_fg_index(9)),
        ],
        vec![
            ("normal", normal.with_fg_index(2)),
            (" ", normal),
            ("bright", normal.with_fg_index(10)),
        ],
        vec![("underline", normal.with_underline())],
        vec![("selection", selection_style)],
        vec![("cursor", normal), (" ", normal), (" ", cursor_block_style)],
    ]
}

fn group_width(group: &[(&str, CardStyle)]) -> usize {
    group.iter().map(|(text, _)| text.chars().count()).sum()
}

/// Lay out the style sample as styled lines. At card width 79+ this is the
/// single line in the reference; narrower cards wrap at group boundaries and
/// indent continuation lines under the first sample.
fn wrap_samples(
    groups: &[Vec<(&'static str, CardStyle)>],
    width: usize,
) -> Vec<Vec<(String, CardStyle)>> {
    let normal = CardStyle::new();
    let indent_width = SAMPLE_CONTINUATION.len();
    let mut lines = Vec::new();
    let mut current = vec![(SAMPLE_PREFIX.to_owned(), normal), (" ".to_owned(), normal)];
    let mut current_width = SAMPLE_PREFIX.chars().count() + 1;

    for (index, group) in groups.iter().enumerate() {
        let width_of_group = group_width(group);
        let separator_width = if index > 0 {
            SAMPLE_SEPARATOR.chars().count()
        } else {
            0
        };
        if index > 0
            && current_width + separator_width + width_of_group > width
            && current_width > indent_width
        {
            lines.push(current);
            current = if indent_width + width_of_group <= width {
                vec![(SAMPLE_CONTINUATION.to_owned(), normal)]
            } else {
                Vec::new()
            };
            current_width = current.iter().map(|(text, _)| text.chars().count()).sum();
            for (text, style) in group {
                current.push(((*text).to_owned(), *style));
                current_width += text.chars().count();
            }
            continue;
        }

        if index > 0 {
            current.push((SAMPLE_SEPARATOR.to_owned(), normal));
            current_width += separator_width;
        }
        for (text, style) in group {
            current.push(((*text).to_owned(), *style));
            current_width += text.chars().count();
        }
    }
    lines.push(current);
    lines
}

fn append_runs(out: &mut String, runs: &[(String, CardStyle)]) {
    let mut active: Option<CardStyle> = None;
    for (text, style) in runs {
        if active != Some(*style) {
            out.push_str(&style.sgr());
            active = Some(*style);
        }
        out.push_str(text);
    }
    out.push_str(RESET);
    out.push_str("\r\n");
}

fn wrap_plain(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let word_width = word.chars().count();
        if line.is_empty() {
            line.push_str(word);
        } else if line.chars().count() + 1 + word_width <= width {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(std::mem::take(&mut line));
            line.push_str(word);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip_ansi(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' {
                if chars.peek() == Some(&'[') {
                    chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) && next != '[' {
                            break;
                        }
                    }
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    fn oceanic_theme() -> ThemeMeta {
        ThemeMeta {
            scheme_name: "Oceanic-Next".to_owned(),
            foreground: Rgb {
                r: 0xB3,
                g: 0xB8,
                b: 0xC3,
            },
            background: Rgb {
                r: 0x12,
                g: 0x1B,
                b: 0x21,
            },
            selection_background: Rgb {
                r: 0x3E,
                g: 0x49,
                b: 0x53,
            },
            cursor_color: Rgb {
                r: 0xB3,
                g: 0xB8,
                b: 0xC3,
            },
        }
    }

    #[test]
    fn card_contains_all_sixteen_swatch_backgrounds_and_labels() {
        let output = render_styles(80, None);
        for slot in 0..16u8 {
            let background = Style::bg(slot).sgr();
            assert!(
                output.contains(&background),
                "missing swatch background for slot {slot}"
            );
        }
        let plain = strip_ansi(&output);
        let tokens: Vec<&str> = plain.split_whitespace().collect();
        for slot in 0..16 {
            let label = slot.to_string();
            assert!(tokens.contains(&label.as_str()), "missing label {slot}");
        }
    }

    #[test]
    fn fallback_card_uses_only_classic_theme_slots_and_no_rgb_or_extended_codes() {
        for width in [24, 32, 40, 60, 80, 100, 120, 170] {
            let output = render_styles(width, None);
            for forbidden in ["38;2;", "48;2;", "38;5;", "48;5;"] {
                assert!(
                    !output.contains(forbidden),
                    "found {forbidden} in fallback styles card at width {width}"
                );
            }
        }
    }

    #[test]
    fn rgb_card_style_serializes_truecolor_and_modifiers() {
        let style = CardStyle::new()
            .with_fg_rgb(Rgb { r: 1, g: 2, b: 3 })
            .with_bg_rgb(Rgb { r: 4, g: 5, b: 6 })
            .with_bold()
            .with_underline()
            .with_reverse();
        assert_eq!(style.sgr(), "\x1b[0;1;4;7;38;2;1;2;3;48;2;4;5;6m");
        assert_eq!(
            CardStyle::new().with_fg_index(8).with_reverse().sgr(),
            "\x1b[0;7;90m"
        );
        assert_eq!(CardStyle::new().with_fg_index(1).sgr(), "\x1b[0;31m");
    }

    #[test]
    fn ribbon_is_a_stepped_sequence_of_chromatic_theme_slots() {
        let slots = ribbon_slots(80);
        assert_eq!(slots.len(), 80);
        assert!(slots.iter().all(|slot| RIBBON_ORDER.contains(slot)));
        assert_eq!(slots[0], RIBBON_ORDER[0]);
        assert_eq!(slots[79], RIBBON_ORDER[RIBBON_ORDER.len() - 1]);
        // Every band is contiguous and occurs in the declared order.
        let mut bands: Vec<u8> = Vec::new();
        for slot in slots {
            if bands.last() != Some(&slot) {
                bands.push(slot);
            }
        }
        assert_eq!(bands, RIBBON_ORDER);
        assert!(ribbon_slots(0).is_empty());
    }

    #[test]
    fn fallback_style_samples_use_the_intended_sgr_attributes() {
        let output = render_styles(80, None);
        assert!(output.contains(&CardStyle::new().with_bold().sgr()));
        assert!(output.contains(&CardStyle::new().with_fg_index(1).sgr()));
        assert!(output.contains(&CardStyle::new().with_fg_index(9).sgr()));
        assert!(output.contains(&CardStyle::new().with_fg_index(2).sgr()));
        assert!(output.contains(&CardStyle::new().with_fg_index(10).sgr()));
        assert!(output.contains(&CardStyle::new().with_underline().sgr()));
        assert!(output.contains(&CardStyle::new().with_fg_index(8).with_reverse().sgr()));
        assert!(output.contains(&CardStyle::new().with_reverse().sgr()));
        assert!(strip_ansi(&output).contains(FALLBACK_NOTE));
    }

    #[test]
    fn themed_samples_use_real_foreground_selection_and_cursor_metadata() {
        let theme = oceanic_theme();
        let output = render_styles(80, Some(&theme));
        let bold = CardStyle::new().with_fg_rgb(theme.foreground).with_bold();
        let selection = CardStyle::new()
            .with_fg_rgb(theme.foreground)
            .with_bg_rgb(theme.selection_background);
        let cursor = CardStyle::new().with_bg_rgb(theme.cursor_color);
        assert_eq!(bold.sgr(), "\x1b[0;1;38;2;179;184;195m");
        assert_eq!(selection.sgr(), "\x1b[0;38;2;179;184;195;48;2;62;73;83m");
        assert_eq!(cursor.sgr(), "\x1b[0;48;2;179;184;195m");
        assert!(output.contains(&bold.sgr()));
        assert!(output.contains(&selection.sgr()));
        assert!(output.contains(&cursor.sgr()));
        // The selection block no longer uses the fallback reverse trick.
        assert!(!output.contains(&CardStyle::new().with_fg_index(8).with_reverse().sgr()));
        // Palette swatches and ribbon still use live ANSI indexes only.
        for slot in 0..16u8 {
            assert!(output.contains(&Style::bg(slot).sgr()));
        }
        assert!(output.contains(
            "Oceanic-Next | bold/selection/cursor from profile metadata; palette live ANSI."
        ));
        assert!(!strip_ansi(&output).contains(FALLBACK_NOTE));
    }

    #[test]
    fn style_row_fits_one_line_at_80_and_wraps_below_reference_width() {
        let groups = sample_groups(None);
        assert_eq!(wrap_samples(&groups, 80).len(), 1);
        assert_eq!(wrap_samples(&groups, 79).len(), 1);
        assert!(wrap_samples(&groups, 78).len() > 1);
        let output = render_styles(80, None);
        let line = output
            .split("\r\n")
            .find(|line| strip_ansi(line).starts_with("Styles:"))
            .expect("style row");
        let plain = strip_ansi(line);
        for text in [
            "Styles:",
            "bold",
            "normal",
            "bright",
            "underline",
            "selection",
            "cursor",
        ] {
            assert!(plain.contains(text), "style row is missing {text}");
        }
        assert_eq!(plain.chars().count(), 79);
    }

    #[test]
    fn card_width_is_capped_so_blocks_stay_proportional_and_do_not_stretch() {
        for width in [80, 100, 140, 170] {
            let output = render_styles(width, None);
            let plain = strip_ansi(&output);
            let ribbon = plain.lines().next().expect("ribbon line");
            assert_eq!(ribbon.chars().count(), 80, "ribbon at window width {width}");
            assert_eq!(ribbon.chars().filter(|ch| *ch == '█').count(), 80);
            let style = plain
                .lines()
                .find(|line| line.starts_with("Styles:"))
                .expect("style row");
            assert_eq!(style.chars().count(), 79);
            assert!(strip_ansi(&output).contains(FALLBACK_NOTE));
        }
        // At exactly the cap the layout is the reference-like 8 x 10 cell grid
        // with 8-cell colored blocks and 2-cell gaps.
        let layout = swatch_layout(80);
        assert_eq!(
            (layout.columns, layout.slot_width, layout.block_width),
            (8, 10, 8)
        );
    }

    #[test]
    fn layouts_cover_supported_widths_without_exceeding_card_width() {
        for width in [24, 32, 40, 60, 79, 80, 100, 120, 170] {
            let output = render_styles(width, None);
            let plain = strip_ansi(&output);
            assert!(plain.contains("selection") && plain.contains("cursor"));
            assert!(plain.contains("10") && plain.contains("15"));
            let card_width = width.min(MAX_CARD_WIDTH);
            for line in plain.lines() {
                assert!(
                    line.chars().count() <= card_width,
                    "line of {} cells exceeds width {card_width} for window {width}: {line:?}",
                    line.chars().count()
                );
            }
        }
        // Widths below the supported minimum render at the 24-column minimum.
        assert!(!render_styles(0, None).is_empty());
    }

    #[test]
    fn swatch_layouts_switch_between_eight_four_and_two_columns() {
        assert_eq!(swatch_layout(80).columns, 8);
        assert_eq!(swatch_layout(64).columns, 8);
        assert_eq!(swatch_layout(63).columns, 4);
        assert_eq!(swatch_layout(32).columns, 4);
        assert_eq!(swatch_layout(31).columns, 2);
        assert_eq!(swatch_layout(24).columns, 2);
    }
}
