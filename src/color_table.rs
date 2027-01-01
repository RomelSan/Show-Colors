//! ANSI-correct ColorTool-style foreground × background tables.
//!
//! Default layout mirrors the legacy 2019 ColorTool table shown in the
//! reference: default/newline styles plus eight normal backgrounds, with
//! separate regular and bold foreground rows. `extended` matches the newer
//! 16×16 bright table: foregrounds 30–37/90–97 and backgrounds 40–47/100–107,
//! plus default-foreground/default-background row and column.
//!
//! Unlike ColorTool.exe (which paints via Win32 ConsoleColor attributes), these
//! cells use the literal ANSI SGR codes printed in their labels. That is the
//! correct live preview for Windows Terminal color schemes. An optional plain
//! theme-name header comes from read-only metadata. The first header line also
//! labels the legacy default-background column `def` and shows `Cur`/`Sel`
//! cursor/selection swatches using truecolor metadata; matrix cells remain
//! indexed-only.

use std::io::{self, Write};

use crate::ansi::{Style, RESET};
use crate::console;
use crate::theme::{self, Rgb, ThemeMeta};

const SAMPLE: &str = "gYw";

#[derive(Clone, Copy)]
struct Layout {
    label_text_width: usize,
    label_gap: usize,
    cell_width: usize,
    cell_gap: usize,
}

impl Layout {
    fn for_mode(compact: bool) -> Self {
        if compact {
            Self {
                label_text_width: 6,
                label_gap: 0,
                cell_width: 4,
                cell_gap: 1,
            }
        } else {
            Self {
                label_text_width: 8, // ColorTool's tab-stop label field
                label_gap: 0,
                cell_width: 7,
                cell_gap: 1,
            }
        }
    }

    fn total_width(self, columns: usize) -> usize {
        self.label_text_width
            + self.label_gap
            + columns * self.cell_width
            + columns.saturating_sub(1) * self.cell_gap
    }
}

#[derive(Clone)]
struct RowSpec {
    label: String,
    foreground: Option<u8>,
    bold: bool,
}

#[derive(Clone)]
struct ColumnSpec {
    label: String,
    background: Option<u8>,
}

/// Names from the extension/mode selection in help and error messages.
#[derive(Clone, Copy)]
pub enum Variant {
    Legacy,
    Extended,
}

impl Variant {
    fn rows(self) -> Vec<RowSpec> {
        match self {
            Self::Legacy => {
                let mut rows = vec![
                    RowSpec {
                        label: "m".to_owned(),
                        foreground: None,
                        bold: false,
                    },
                    RowSpec {
                        label: "1m".to_owned(),
                        foreground: None,
                        bold: true,
                    },
                ];
                for base in 0..8u8 {
                    let code = 30 + base;
                    rows.push(RowSpec {
                        label: format!("{code}m"),
                        foreground: Some(base),
                        bold: false,
                    });
                    rows.push(RowSpec {
                        label: format!("1;{code}m"),
                        foreground: Some(base),
                        bold: true,
                    });
                }
                rows
            }
            Self::Extended => {
                let mut rows = vec![RowSpec {
                    label: "39m".to_owned(),
                    foreground: None,
                    bold: false,
                }];
                for base in 0..8u8 {
                    rows.push(RowSpec {
                        label: format!("{}m", 30 + base),
                        foreground: Some(base),
                        bold: false,
                    });
                    rows.push(RowSpec {
                        label: format!("{}m", 90 + base),
                        foreground: Some(base + 8),
                        bold: false,
                    });
                }
                rows
            }
        }
    }

    fn columns(self) -> Vec<ColumnSpec> {
        match self {
            Self::Legacy => {
                let mut columns = vec![ColumnSpec {
                    label: "def".to_owned(),
                    background: None,
                }];
                for base in 0..8u8 {
                    columns.push(ColumnSpec {
                        label: format!("{}m", 40 + base),
                        background: Some(base),
                    });
                }
                columns
            }
            Self::Extended => {
                let mut columns = vec![ColumnSpec {
                    label: "49m".to_owned(),
                    background: None,
                }];
                for base in 0..8u8 {
                    columns.push(ColumnSpec {
                        label: format!("{}m", 40 + base),
                        background: Some(base),
                    });
                    columns.push(ColumnSpec {
                        label: format!("{}m", 100 + base),
                        background: Some(base + 8),
                    });
                }
                columns
            }
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Legacy => "ColorTool-style",
            Self::Extended => "16x16",
        }
    }
}

pub fn print_colortool_table(extended: bool, compact: bool) -> io::Result<()> {
    let width = console::terminal_width();
    let variant = if extended {
        Variant::Extended
    } else {
        Variant::Legacy
    };
    let theme_name = theme::load_scheme_name();
    let theme_meta = theme::load_active_theme();
    let output = render_colortool_table(
        width,
        variant,
        compact,
        theme_name.as_deref(),
        theme_meta.as_ref(),
    );
    let _vt_guard = console::enable_vt_output()?;
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(output.as_bytes())?;
    lock.flush()
}

/// Render the table. `window_width` is `None` when stdout is redirected, in
/// which case the regular (or explicitly requested compact) table is emitted
/// without a width guard.
pub fn render_colortool_table(
    window_width: Option<usize>,
    variant: Variant,
    compact: bool,
    theme_name: Option<&str>,
    theme_meta: Option<&ThemeMeta>,
) -> String {
    let rows = variant.rows();
    let columns = variant.columns();
    let layout = Layout::for_mode(compact);
    let needed = required_width(variant, compact);
    let heading = theme_heading(theme_name);

    if let Some(available) = window_width {
        if available < needed {
            return format!(
                "{heading}{}",
                width_message(
                    variant,
                    compact,
                    available,
                    needed,
                    required_width(variant, true),
                )
            );
        }
    }

    let mut out = heading;
    let sections: Vec<Vec<&ColumnSpec>> = if compact && matches!(variant, Variant::Extended) {
        // A single compact 17-column matrix would be 90 columns wide and the
        // four-character bright codes would run together. Stack the normal-
        // and bright-background halves instead.
        vec![
            columns
                .iter()
                .filter(|column| column.background.is_none_or(|background| background < 8))
                .collect(),
            columns
                .iter()
                .filter(|column| column.background.is_some_and(|background| background >= 8))
                .collect(),
        ]
    } else {
        vec![columns.iter().collect()]
    };
    for (section_index, section) in sections.iter().enumerate() {
        if section_index > 0 {
            out.push_str("\r\n");
        }
        append_header_line(
            &mut out,
            section.iter().map(|column| column.label.as_str()),
            layout,
            section_index == 0,
            theme_meta,
        );
        for row in &rows {
            append_data_line(&mut out, row, section, layout);
        }
    }
    out
}

fn theme_heading(theme_name: Option<&str>) -> String {
    theme_name
        .map(|name| format!("Theme: {name}\r\n\r\n"))
        .unwrap_or_default()
}

fn required_width(variant: Variant, compact: bool) -> usize {
    let layout = Layout::for_mode(compact);
    match (variant, compact) {
        (Variant::Extended, false) => layout.total_width(17),
        (_, true) => layout.total_width(9), // widest compact section
        (Variant::Legacy, false) => layout.total_width(9),
    }
}

fn width_message(
    variant: Variant,
    compact: bool,
    available: usize,
    needed: usize,
    compact_width: usize,
) -> String {
    let name = variant.name();
    if compact {
        format!(
            "The compact {name} table needs {needed} columns; this window has {available}.\r\nWiden the window to continue.\r\n"
        )
    } else if compact_width <= available {
        format!(
            "The {name} table needs {needed} columns; this window has {available}.\r\nRetry with --compact to fit it in {compact_width} columns.\r\n"
        )
    } else {
        format!(
            "The {name} table needs {needed} columns; this window has {available}.\r\nWiden the window to at least {compact_width} columns, then use --compact.\r\n"
        )
    }
}

fn append_header_line<'a, I>(
    out: &mut String,
    cells: I,
    layout: Layout,
    show_swatches: bool,
    theme_meta: Option<&ThemeMeta>,
) where
    I: IntoIterator<Item = &'a str>,
{
    if show_swatches {
        append_swatch_labels(out, layout, theme_meta);
    } else {
        push_spaces(out, layout.label_text_width + layout.label_gap);
    }
    for (index, cell) in cells.into_iter().enumerate() {
        if index > 0 {
            push_spaces(out, layout.cell_gap);
        }
        out.push_str(&center(cell, layout.cell_width));
    }
    out.push_str("\r\n");
}

fn append_swatch_labels(out: &mut String, layout: Layout, theme_meta: Option<&ThemeMeta>) {
    let width = layout.label_text_width + layout.label_gap;
    let first_width = width / 2;
    let second_width = width - first_width;
    if let Some(theme) = theme_meta {
        push_truecolor_label(
            out,
            "Cur",
            first_width,
            theme.background,
            theme.cursor_color,
        );
        push_truecolor_label(
            out,
            "Sel",
            second_width,
            theme.foreground,
            theme.selection_background,
        );
    } else {
        push_label_cells(out, "Cur", first_width);
        push_label_cells(out, "Sel", second_width);
    }
}

fn push_truecolor_label(out: &mut String, label: &str, width: usize, fg: Rgb, bg: Rgb) {
    out.push_str(&format!(
        "\x1b[0;38;2;{};{};{};48;2;{};{};{}m",
        fg.r, fg.g, fg.b, bg.r, bg.g, bg.b
    ));
    push_label_cells(out, label, width);
    out.push_str(RESET);
}

fn push_label_cells(out: &mut String, label: &str, width: usize) {
    out.push_str(label);
    push_spaces(out, width.saturating_sub(label.chars().count()));
}

fn append_data_line(out: &mut String, row: &RowSpec, columns: &[&ColumnSpec], layout: Layout) {
    push_label_field(out, &row.label, layout);
    for (index, column) in columns.iter().enumerate() {
        if index > 0 {
            push_spaces(out, layout.cell_gap);
        }
        let mut style = Style::default();
        if let Some(foreground) = row.foreground {
            style.fg = Some(foreground);
        }
        if row.bold {
            style = style.with_bold();
        }
        if let Some(background) = column.background {
            style.bg = Some(background);
        }
        out.push_str(&style.sgr());
        out.push_str(&center(SAMPLE, layout.cell_width));
        out.push_str(RESET);
    }
    out.push_str("\r\n");
}

fn push_label_field(out: &mut String, label: &str, layout: Layout) {
    let label_width = label.chars().count();
    out.push_str(label);
    push_spaces(
        out,
        layout.label_text_width.saturating_sub(label_width) + layout.label_gap,
    );
}

fn push_spaces(out: &mut String, count: usize) {
    for _ in 0..count {
        out.push(' ');
    }
}

fn center(text: &str, width: usize) -> String {
    let length = text.chars().count();
    if length >= width {
        return text.chars().take(width).collect();
    }
    let remaining = width - length;
    let left = remaining / 2;
    let right = remaining - left;
    format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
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

    fn line_widths(text: &str) -> Vec<usize> {
        strip_ansi(text)
            .lines()
            .map(|line| line.chars().count())
            .collect()
    }

    fn sample_theme() -> ThemeMeta {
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
    fn legacy_layout_has_reference_labels_rows_and_columns() {
        let output = render_colortool_table(None, Variant::Legacy, false, None, None);
        let plain = strip_ansi(&output);
        let lines: Vec<&str> = plain.lines().collect();
        assert_eq!(lines.len(), 19); // header + 18 foreground rows
        let header = lines[0];
        assert!(header.starts_with("Cur Sel"));
        assert!(header.contains("def"));
        for background in 40..=47 {
            assert!(header.contains(&format!("{background}m")));
        }
        assert_eq!(lines[1].trim_start().split_whitespace().next(), Some("m"));
        assert_eq!(lines[2].trim_start().split_whitespace().next(), Some("1m"));
        for base in 30..=37 {
            let normal = format!("{base}m");
            let bold = format!("1;{base}m");
            assert!(lines
                .iter()
                .any(|line| line.split_whitespace().next() == Some(normal.as_str())));
            assert!(lines
                .iter()
                .any(|line| line.split_whitespace().next() == Some(bold.as_str())));
        }
        for line in line_widths(&output) {
            assert_eq!(line, 79);
        }
        // Match the tab-expanded geometry of the local ColorTool.exe -c:
        // label field at columns 0–7, then sample text at 10 + 8*n and
        // 40m–47m headers at 18 + 8*n.
        let positions: Vec<usize> = lines[1]
            .match_indices("gYw")
            .map(|(index, _)| index)
            .collect();
        assert_eq!(positions, vec![10, 18, 26, 34, 42, 50, 58, 66, 74]);
        for (offset, code) in (40..=47).enumerate() {
            assert_eq!(header.find(&format!("{code}m")), Some(18 + 8 * offset));
        }
    }

    #[test]
    fn legacy_cells_use_sgr_foreground_background_and_bold_codes() {
        let output = render_colortool_table(None, Variant::Legacy, false, None, None);
        // Row 1;30m (bold black) on 41m (red background).
        let style = Style::fg(0).with_bg(1).with_bold();
        assert!(output.contains(&format!("{}  gYw  {}", style.sgr(), RESET)));
        // Row 31m (red) on the default background column.
        let style = Style::fg(1);
        assert!(output.contains(&format!("{}  gYw  {}", style.sgr(), RESET)));
        // Header labels are not colored by row/column styles.
        let header = output.lines().next().expect("header line");
        assert!(!header.contains('\x1b'));
        assert!(header.contains("40m") && header.contains("47m"));
    }

    #[test]
    fn extended_layout_covers_16_foregrounds_and_16_backgrounds() {
        let output = render_colortool_table(None, Variant::Extended, false, None, None);
        let plain = strip_ansi(&output);
        let lines: Vec<&str> = plain.lines().collect();
        assert_eq!(lines.len(), 18); // header + default + 16 foregrounds
        let header = lines[0];
        for code in [
            40, 100, 41, 101, 42, 102, 43, 103, 44, 104, 45, 105, 46, 106, 47, 107,
        ] {
            assert!(
                header.contains(&format!("{code}m")),
                "missing header {code}m"
            );
        }
        assert_eq!(lines[1].trim_start().split_whitespace().next(), Some("39m"));
        for code in [
            30, 90, 31, 91, 32, 92, 33, 93, 34, 94, 35, 95, 36, 96, 37, 97,
        ] {
            let label = format!("{code}m");
            assert!(lines
                .iter()
                .any(|line| line.split_whitespace().next() == Some(label.as_str())));
        }
        for line in line_widths(&output) {
            assert_eq!(line, 143);
        }
        var_style_checks(&output);
    }

    fn var_style_checks(output: &str) {
        // 97m on 107m is bright white on bright white.
        assert!(output.contains(&format!(
            "{}  gYw  {}",
            Style::fg(15).with_bg(15).sgr(),
            RESET
        )));
        // 90m on 100m is bright black on bright black.
        assert!(output.contains(&format!(
            "{}  gYw  {}",
            Style::fg(8).with_bg(8).sgr(),
            RESET
        )));
    }

    #[test]
    fn matrix_without_swatches_never_uses_rgb_or_256_color_codes() {
        for variant in [Variant::Legacy, Variant::Extended] {
            for compact in [false, true] {
                let output = render_colortool_table(None, variant, compact, None, None);
                for forbidden in ["38;2;", "48;2;", "38;5;", "48;5;"] {
                    assert!(!output.contains(forbidden), "found {forbidden}");
                }
            }
        }
    }

    #[test]
    fn compact_layouts_fit_narrower_windows_and_keep_all_labels() {
        let legacy = render_colortool_table(None, Variant::Legacy, true, None, None);
        let plain = strip_ansi(&legacy);
        assert_eq!(plain.lines().count(), 19);
        assert!(plain.contains("1;30m") && plain.contains("1;37m"));
        assert!(line_widths(&legacy).iter().all(|width| *width == 50));
        assert!(plain
            .lines()
            .all(|line| line.contains("gYw") || line == plain.lines().next().unwrap()));

        let extended = render_colortool_table(None, Variant::Extended, true, None, None);
        let plain = strip_ansi(&extended);
        let lines: Vec<&str> = plain.lines().collect();
        // Header + 17 rows, a blank line, then header + 17 rows.
        assert_eq!(lines.len(), 37);
        assert!(lines[0].contains("49m") && lines[0].contains("40m") && lines[0].contains("47m"));
        assert_eq!(lines[18], "");
        assert!(lines[19].contains("100m") && lines[19].contains("107m"));
        assert!(!lines[19].contains("40m"));
        assert!(plain.contains("90m") && plain.contains("97m"));
        let widths = line_widths(&extended);
        assert!(widths.iter().all(|width| *width <= 50));
        assert_eq!(widths[0], 50);
        assert_eq!(widths[19], 45);
    }

    #[test]
    fn narrow_windows_get_actionable_messages_instead_of_broken_rows() {
        let legacy_regular_narrow =
            render_colortool_table(Some(60), Variant::Legacy, false, None, None);
        assert!(!legacy_regular_narrow.contains("gYw"));
        assert!(legacy_regular_narrow.contains("needs 79 columns"));
        assert!(legacy_regular_narrow.contains("this window has 60"));
        assert!(legacy_regular_narrow.contains("--compact"));
        assert!(legacy_regular_narrow.contains("50 columns"));

        let legacy_compact_too_narrow =
            render_colortool_table(Some(30), Variant::Legacy, true, None, None);
        assert!(legacy_compact_too_narrow.contains("needs 50 columns"));
        assert!(legacy_compact_too_narrow.contains("Widen the window"));

        let extended_regular_narrow =
            render_colortool_table(Some(80), Variant::Extended, false, None, None);
        assert!(extended_regular_narrow.contains("needs 143 columns"));
        assert!(extended_regular_narrow.contains("50 columns"));
        assert!(extended_regular_narrow.contains("--compact"));

        // A regular layout that fits is printed normally.
        let legacy_fits = render_colortool_table(Some(79), Variant::Legacy, false, None, None);
        assert!(legacy_fits.contains("gYw"));
        // Redirected output has no window width and is never replaced by a
        // size message, even for the 143-column extended table.
        let redirected = render_colortool_table(None, Variant::Extended, false, None, None);
        assert!(redirected.contains("gYw"));
        assert!(redirected.contains("107m"));
    }

    #[test]
    fn theme_name_is_a_plain_header_and_keeps_table_geometry() {
        let output =
            render_colortool_table(None, Variant::Legacy, false, Some("Oceanic-Next"), None);
        let plain = strip_ansi(&output);
        let lines: Vec<&str> = plain.lines().collect();
        assert_eq!(lines.len(), 21); // theme line + blank + header + 18 rows
        assert_eq!(lines[0], "Theme: Oceanic-Next");
        assert_eq!(lines[1], "");
        assert!(output.lines().next() == Some("Theme: Oceanic-Next"));
        for line in &lines[2..] {
            assert_eq!(line.chars().count(), 79);
        }
        assert!(output.contains("gYw"));
        assert!(!output.contains("38;2;") && !output.contains("48;2;"));

        let narrow =
            render_colortool_table(Some(60), Variant::Legacy, false, Some("Oceanic-Next"), None);
        assert!(narrow.starts_with("Theme: Oceanic-Next\r\n\r\n"));
        assert!(narrow.contains("needs 79 columns"));

        let without_name = render_colortool_table(None, Variant::Legacy, false, None, None);
        assert!(!strip_ansi(&without_name).contains("Theme:"));
    }

    #[test]
    fn cur_sel_swatches_use_theme_metadata_and_def_labels_default_background() {
        let theme = sample_theme();
        let output = render_colortool_table(
            None,
            Variant::Legacy,
            false,
            Some("Oceanic-Next"),
            Some(&theme),
        );
        let plain = strip_ansi(&output);
        let lines: Vec<&str> = plain.lines().collect();
        let header = lines[2];
        assert!(header.starts_with("Cur Sel"));
        assert!(header.contains("def"));
        assert_eq!(header.find("def"), Some(10));
        for line in &lines[2..] {
            assert_eq!(line.chars().count(), 79);
        }

        // Cur: background-colored text on the cursorColor swatch.
        assert!(output.contains("\x1b[0;38;2;18;27;33;48;2;179;184;195mCur "));
        // Sel: foreground-colored text on the selectionBackground swatch.
        assert!(output.contains("\x1b[0;38;2;179;184;195;48;2;62;73;83mSel "));
        // Swatch colors do not appear in any matrix cell.
        let cell_output = render_colortool_table(None, Variant::Legacy, false, None, None);
        assert!(!cell_output.contains("38;2;") && !cell_output.contains("48;2;"));

        // The compact layout keeps the same labels on its top row, split into
        // 3-cell swatches to stay within the 50-column table width.
        let compact = render_colortool_table(
            None,
            Variant::Legacy,
            true,
            Some("Oceanic-Next"),
            Some(&theme),
        );
        let compact_plain = strip_ansi(&compact);
        assert!(compact_plain.lines().nth(2).unwrap().starts_with("CurSel"));
        assert!(compact_plain.lines().nth(2).unwrap().contains("def"));
        assert!(line_widths(&compact)[2..].iter().all(|width| *width == 50));

        // Metadata fallback still shows the labels, without inventing a color.
        let fallback =
            render_colortool_table(None, Variant::Legacy, false, Some("Oceanic-Next"), None);
        let fallback_plain = strip_ansi(&fallback);
        assert!(fallback_plain
            .lines()
            .nth(2)
            .unwrap()
            .starts_with("Cur Sel"));
        assert!(!fallback.contains("38;2;") && !fallback.contains("48;2;"));
    }

    #[test]
    fn center_and_layout_arithmetic_are_consistent() {
        assert_eq!(center("gYw", 7), "  gYw  ");
        assert_eq!(center("gYw", 4), "gYw ");
        assert_eq!(center("100m", 4), "100m");
        assert_eq!(Layout::for_mode(false).total_width(9), 79);
        assert_eq!(Layout::for_mode(false).total_width(17), 143);
        assert_eq!(Layout::for_mode(true).total_width(9), 50);
        assert_eq!(Layout::for_mode(true).total_width(8), 45);
    }
}
