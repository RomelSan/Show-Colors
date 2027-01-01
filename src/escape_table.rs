//! `colortest-16b` / `colortable16.sh`-style escape-code table.
//!
//! This is a clean-room ANSI implementation of the classic 16-color test
//! layout: for each background 40m–47m, show a regular row (`30m`–`37m`) and a
//! bold row (`1;30m`–`1;37m`). The labels inside the cells are the actual text
//! being colored, and every color comes from the live terminal palette.
//! An optional plain theme-name header comes from read-only metadata.

use std::io::{self, Write};

use crate::ansi::{Style, RESET};
use crate::console;
use crate::theme;

const TITLE_1: &str = "Table for 16-color terminal escape sequences.";
const TITLE_2: &str = "Replace ESC with \\033 in bash.";
const HEADER: &str = "Background | Foreground colors";

const NORMAL_WIDTH: usize = 69;
const COMPACT_WIDTH: usize = 45;
const ROW_PREFIX_WIDTH: usize = 13;

pub fn print_escape_table(compact: bool) -> io::Result<()> {
    let width = console::terminal_width();
    let theme_name = theme::load_scheme_name();
    let output = render_escape_table(width, compact, theme_name.as_deref());
    let _vt_guard = console::enable_vt_output()?;
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(output.as_bytes())?;
    lock.flush()
}

/// Render the table. A `None` window width means output is redirected: emit
/// the full requested layout without a width guard.
pub fn render_escape_table(
    window_width: Option<usize>,
    compact: bool,
    theme_name: Option<&str>,
) -> String {
    let width = if compact { COMPACT_WIDTH } else { NORMAL_WIDTH };
    let heading = theme_name
        .map(|name| format!("Theme: {name}\r\n\r\n"))
        .unwrap_or_default();
    if let Some(available) = window_width {
        if available < width {
            return format!("{heading}{}", width_message(compact, available));
        }
    }
    let cells_per_row = if compact { 4 } else { 8 };
    debug_assert_eq!(
        ROW_PREFIX_WIDTH + cells_per_row * cell_width(compact),
        width
    );

    let mut out = String::new();
    if heading.is_empty() {
        out.push_str("\r\n");
    } else {
        out.push_str(&heading);
    }
    out.push_str(TITLE_1);
    out.push_str("\r\n");
    out.push_str(TITLE_2);
    out.push_str("\r\n\r\n");
    out.push_str(HEADER);
    out.push_str("\r\n");
    append_separator(&mut out, width);

    for background in 0..8u8 {
        let label = format!("ESC[{}m", 40 + background);
        let prefix = format!(" {label}   | ");
        debug_assert_eq!(prefix.chars().count(), ROW_PREFIX_WIDTH);

        for bold in [false, true] {
            // Full width: eight foreground columns. Compact: split the two
            // normal/bold rows into four-column halves so bold code labels have
            // room to breathe (and the table fits a 45-column pane).
            let starts: &[u8] = if compact { &[0, 4] } else { &[0] };
            let span = cells_per_row as u8;
            for start in starts {
                out.push_str(&prefix);
                for offset in 0..span {
                    let foreground = start + offset;
                    let mut style = Style::fg_bg(foreground, background);
                    if bold {
                        style = style.with_bold();
                    }
                    out.push_str(&style.sgr());
                    out.push_str(&cell_text(foreground, bold, compact));
                    out.push_str(RESET);
                }
                out.push_str("\r\n");
            }
        }
        append_separator(&mut out, width);
    }
    out.push_str("\r\n");
    out
}

fn width_message(compact: bool, available: usize) -> String {
    if compact {
        format!(
            "The compact escape-code table needs {COMPACT_WIDTH} columns; this window has {available}.\r\nWiden the window to continue.\r\n"
        )
    } else if COMPACT_WIDTH <= available {
        format!(
            "The escape-code table needs {NORMAL_WIDTH} columns; this window has {available}.\r\nRetry with --compact to fit it in {COMPACT_WIDTH} columns.\r\n"
        )
    } else {
        format!(
            "The escape-code table needs {NORMAL_WIDTH} columns; this window has {available}.\r\nWiden the window to at least {COMPACT_WIDTH} columns, then use --compact.\r\n"
        )
    }
}

fn append_separator(out: &mut String, width: usize) {
    for _ in 0..width {
        out.push('-');
    }
    out.push_str("\r\n");
}

fn cell_width(compact: bool) -> usize {
    if compact {
        8
    } else {
        7
    }
}

fn cell_text(foreground: u8, bold: bool, compact: bool) -> String {
    let code = 30 + foreground;
    match (compact, bold) {
        (false, false) => format!(" [{code}m  "),
        (false, true) => format!(" [1;{code}m"),
        (true, false) => format!(" [{code}m   "),
        (true, true) => format!(" [1;{code}m "),
    }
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
    fn cells_are_sized_and_texted_for_the_full_and_compact_layouts() {
        for compact in [false, true] {
            for bold in [false, true] {
                for foreground in 0..8u8 {
                    let text = cell_text(foreground, bold, compact);
                    assert_eq!(text.chars().count(), cell_width(compact));
                    assert!(text.starts_with(' '));
                }
            }
        }
        assert_eq!(cell_text(1, false, false), " [31m  ");
        assert_eq!(cell_text(1, true, false), " [1;31m");
        assert_eq!(cell_text(1, false, true), " [31m   ");
        assert_eq!(cell_text(1, true, true), " [1;31m ");
    }

    #[test]
    fn table_contains_explanations_header_and_eight_background_groups() {
        let output = render_escape_table(None, false, None);
        let plain = strip_ansi(&output);
        assert!(plain.contains(TITLE_1));
        assert!(plain.contains(TITLE_2));
        assert!(plain.contains(HEADER));
        assert_eq!(plain.matches("Background | Foreground colors").count(), 1);
        assert_eq!(
            plain.lines().filter(|line| line.starts_with("---")).count(),
            9 // header rule + one after each of the eight background groups
        );
        for background in 40..=47 {
            let label = format!("ESC[{background}m   |");
            assert_eq!(
                plain.matches(&label).count(),
                2,
                "expected regular and bold rows for {label}"
            );
        }
        for foreground in 30..=37 {
            let regular = format!("[{foreground}m");
            let bold = format!("[1;{foreground}m");
            assert_eq!(plain.matches(&regular).count(), 8);
            assert_eq!(plain.matches(&bold).count(), 8);
        }
        for line in strip_ansi(&output).lines() {
            assert!(line.chars().count() <= NORMAL_WIDTH);
        }
    }

    #[test]
    fn cell_colors_and_bold_rows_use_only_live_sgr_slots() {
        let output = render_escape_table(None, false, None);
        let style = Style::fg_bg(1, 0);
        assert!(output.contains(&format!("{} [31m  {}", style.sgr(), RESET)));
        let style = Style::fg(2).with_bg(7).with_bold();
        assert!(output.contains(&format!("{} [1;32m{}", style.sgr(), RESET)));
        for forbidden in ["38;2;", "48;2;", "38;5;", "48;5;"] {
            assert!(!output.contains(forbidden), "found {forbidden}");
        }
    }

    #[test]
    fn rows_are_reset_and_no_cell_reserves_space_between_columns() {
        let output = render_escape_table(None, false, None);
        for row in output.lines().filter(|line| line.contains("ESC[")) {
            assert!(row.ends_with(RESET));
            assert!(row.starts_with(' '));
            assert!(!row.contains("\x1b[0m "));
        }
        // The final group separator is plain/default-styled; no cell color may
        // survive to the end of the output.
        assert!(output.ends_with("\r\n\r\n"));
        assert!(!output.trim_end().ends_with(RESET));
    }

    #[test]
    fn compact_layout_is_narrower_and_preserves_every_label() {
        let regular = render_escape_table(None, false, None);
        let compact = render_escape_table(None, true, None);
        assert_eq!(
            strip_ansi(&regular)
                .lines()
                .map(|l| l.chars().count())
                .max(),
            Some(NORMAL_WIDTH)
        );
        assert_eq!(
            strip_ansi(&compact)
                .lines()
                .map(|l| l.chars().count())
                .max(),
            Some(COMPACT_WIDTH)
        );
        let compact_plain = strip_ansi(&compact);
        for background in 40..=47 {
            let label = format!("ESC[{background}m   |");
            assert_eq!(
                compact_plain.matches(&label).count(),
                4,
                "compact rows for background {background}: normal/bold x two halves"
            );
        }
        for foreground in 30..=37 {
            assert!(compact_plain.contains(&format!("[{foreground}m")));
            assert!(compact_plain.contains(&format!("[1;{foreground}m")));
        }
        assert!(compact_plain.matches("---").count() >= 9);
        for line in compact_plain.lines() {
            assert!(line.chars().count() <= COMPACT_WIDTH);
        }
        assert_eq!(
            compact_plain
                .lines()
                .filter(|line| line.starts_with(" ESC["))
                .count(),
            32 // 8 backgrounds x regular/bold x two four-column halves
        );
    }

    #[test]
    fn theme_name_is_a_plain_header_and_keeps_table_layout() {
        let output = render_escape_table(None, false, Some("Oceanic-Next"));
        let plain = strip_ansi(&output);
        let lines: Vec<&str> = plain.lines().collect();
        assert_eq!(lines[0], "Theme: Oceanic-Next");
        assert_eq!(lines[1], "");
        assert_eq!(lines[2], TITLE_1);
        assert!(output.lines().next() == Some("Theme: Oceanic-Next"));
        for line in strip_ansi(&output).lines() {
            assert!(line.chars().count() <= NORMAL_WIDTH);
        }
        assert!(!output.contains("38;2;") && !output.contains("48;2;"));

        let narrow = render_escape_table(Some(60), false, Some("Oceanic-Next"));
        assert!(narrow.starts_with("Theme: Oceanic-Next\r\n\r\n"));
        assert!(narrow.contains("needs 69 columns"));

        let without_name = render_escape_table(None, false, None);
        assert!(without_name.starts_with("\r\n"));
        assert!(!strip_ansi(&without_name).contains("Theme:"));
    }

    #[test]
    fn narrow_windows_get_actionable_messages_instead_of_wrapped_rows() {
        let regular_narrow = render_escape_table(Some(60), false, None);
        assert!(!regular_narrow.contains("Foreground colors"));
        assert!(regular_narrow.contains("needs 69 columns"));
        assert!(regular_narrow.contains("this window has 60"));
        assert!(regular_narrow.contains("--compact"));
        assert!(regular_narrow.contains("45 columns"));

        let compact_too_narrow = render_escape_table(Some(40), true, None);
        assert!(compact_too_narrow.contains("needs 45 columns"));
        assert!(compact_too_narrow.contains("Widen the window"));

        assert!(render_escape_table(Some(69), false, None).contains(TITLE_1));
        assert!(render_escape_table(Some(45), true, None).contains(TITLE_1));
        let too_narrow_for_both = render_escape_table(Some(44), false, None);
        assert!(too_narrow_for_both.contains("at least 45 columns"));
        assert!(too_narrow_for_both.contains("--compact"));
        // Redirected output (`None`) is never blocked by the width guard.
        assert!(render_escape_table(None, false, None).contains(TITLE_1));
    }
}
