//! Non-interactive `show-colors -c` output.
//!
//! This intentionally mirrors ColorTool's "current color table" purpose while
//! staying small: 16 live ANSI slots. An optional theme-name header comes from
//! read-only scheme metadata; no RGB values paint the cards.

use std::io::{self, Write};

use crate::ansi::{Style, ANSI_NAMES, RESET};
use crate::console;
use crate::theme;

const CARD_WIDTH: usize = 36;
const COLUMN_GAP: usize = 3;
const TWO_COLUMN_WIDTH: usize = CARD_WIDTH * 2 + COLUMN_GAP;
const SAMPLE_TEXT: &str = "Sample 0123";
const SWATCH_WIDTH: usize = 6;

pub fn print_live_palette() -> io::Result<()> {
    let width = console::terminal_width().unwrap_or(100);
    let theme_name = theme::load_scheme_name();
    let output = render_palette(width, theme_name.as_deref());
    // Restore the console mode only after the bytes above have been written.
    let _vt_guard = console::enable_vt_output()?;
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(output.as_bytes())?;
    lock.flush()
}

/// Render the live palette. When the available width is at least 75 columns,
/// base and bright variants are paired side by side.
pub fn render_palette(width: usize, theme_name: Option<&str>) -> String {
    let two_columns = width >= TWO_COLUMN_WIDTH;
    let mut out = String::new();

    out.push_str(&Style::default().with_bold().sgr());
    out.push_str("show-colors | Active Windows Terminal palette");
    out.push_str(RESET);
    out.push_str("\r\n");
    if let Some(name) = theme_name {
        out.push_str("Theme: ");
        out.push_str(name);
        out.push_str("\r\n");
    }
    out.push_str("Live swatches from the color scheme currently applied in this window.\r\n\r\n");

    if two_columns {
        out.push_str(&Style::default().with_bold().sgr());
        out.push_str(&format!(
            "{:<CARD_WIDTH$}{}{}",
            "Base (0-7)",
            " ".repeat(COLUMN_GAP),
            "Bright (8-15)"
        ));
        out.push_str(RESET);
        out.push_str("\r\n");
        for index in 0..8u8 {
            out.push_str(&color_card(index));
            out.push_str(&" ".repeat(COLUMN_GAP));
            out.push_str(&color_card(index + 8));
            out.push_str("\r\n");
        }
    } else {
        out.push_str(&section_heading("Base (0-7)"));
        for index in 0..8u8 {
            out.push_str(&color_card(index));
            out.push_str("\r\n");
        }
        out.push_str("\r\n");
        out.push_str(&section_heading("Bright (8-15)"));
        for index in 8..16u8 {
            out.push_str(&color_card(index));
            out.push_str("\r\n");
        }
    }

    out.push_str("\r\n");
    out.push_str(
        "Swatches and samples use live ANSI 0-15; names come from read-only metadata when available.\r\n",
    );
    out
}

fn section_heading(text: &str) -> String {
    format!("{}{text}{RESET}\r\n", Style::default().with_bold().sgr())
}

/// One fixed-width palette card: index + name, a background-color swatch, and a
/// foreground-color text sample. Both SGR foreground and background forms are
/// exercised for every palette slot.
fn color_card(index: u8) -> String {
    let label = format!("{index:>2} {:<13} ", ANSI_NAMES[usize::from(index)]);
    let swatch = " ".repeat(SWATCH_WIDTH);
    let sample_padding = " "
        .repeat(CARD_WIDTH.saturating_sub(
            label.chars().count() + SWATCH_WIDTH + 2 + SAMPLE_TEXT.chars().count(),
        ));

    let mut card = String::new();
    card.push_str(&label);
    card.push_str(&Style::bg(index).sgr());
    card.push_str(&swatch);
    card.push_str(RESET);
    card.push_str("  ");
    card.push_str(&Style::fg(index).sgr());
    card.push_str(SAMPLE_TEXT);
    card.push_str(RESET);
    card.push_str(&sample_padding);
    card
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

    #[test]
    fn every_theme_slot_appears_once_in_a_card() {
        let output = render_palette(100, None);
        let plain = strip_ansi(&output);
        for (index, name) in ANSI_NAMES.iter().enumerate() {
            let marker = format!("{index:>2} {name}");
            assert_eq!(
                plain.matches(&marker).count(),
                1,
                "expected exactly one card for {name}"
            );
        }
        assert_eq!(plain.matches(SAMPLE_TEXT).count(), 16);
    }

    #[test]
    fn two_columns_pair_base_and_bright_cards() {
        let output = render_palette(75, None);
        let plain = strip_ansi(&output);
        let first_row = plain
            .lines()
            .find(|line| line.starts_with(" 0 black"))
            .expect("first palette row");
        assert!(first_row.contains(" 8 brightBlack"));
        assert!(plain.contains("Base (0-7)"));
        assert!(plain.contains("Bright (8-15)"));
    }

    #[test]
    fn narrow_output_uses_single_column_sections() {
        let output = render_palette(74, None);
        let plain = strip_ansi(&output);
        let first_row = plain
            .lines()
            .find(|line| line.starts_with(" 0 black"))
            .expect("first palette row");
        assert!(!first_row.contains("brightBlack"));
        let base = plain.find("Base (0-7)").unwrap();
        let bright = plain.find("Bright (8-15)").unwrap();
        assert!(base < bright);
    }

    #[test]
    fn output_never_uses_rgb_sequences_and_resets_at_the_end() {
        for width in [40, 74, 75, 120] {
            let output = render_palette(width, None);
            assert!(!output.contains("38;2;"));
            assert!(!output.contains("48;2;"));
            assert!(!output.contains("\x1b[38;5;"));
            assert!(!output.contains("\x1b[48;5;"));
            assert!(output.ends_with("when available.\r\n"));
        }
        let output = render_palette(100, None);
        // Every swatch and sample closes its own style, so no card color can
        // bleed into the following card, the footer, or the user's prompt.
        assert_eq!(output.matches(RESET).count(), 16 * 2 + 2);
        assert_eq!(output.matches(SAMPLE_TEXT).count(), 16);
    }

    #[test]
    fn theme_name_is_a_plain_header_when_resolved() {
        let output = render_palette(100, Some("Oceanic-Next"));
        let plain = strip_ansi(&output);
        let lines: Vec<&str> = plain.lines().collect();
        assert_eq!(lines[0], "show-colors | Active Windows Terminal palette");
        assert_eq!(lines[1], "Theme: Oceanic-Next");
        assert!(output.lines().any(|line| line == "Theme: Oceanic-Next"));
        assert!(!output.contains("\x1b[38;2;"));
        assert!(!output.contains("\x1b[48;2;"));

        let without_name = render_palette(100, None);
        assert!(!strip_ansi(&without_name).contains("Theme:"));
    }
}
