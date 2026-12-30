//! A tiny single-width-character screen buffer with an ANSI serializer.
//!
//! The views only need rectangles, lines, text, and border glyphs. Keeping the
//! renderer in this project makes the color intent explicit and testable.

use crate::ansi::{Style, RESET};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub style: Style,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            style: Style::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BorderChars {
    pub top_left: char,
    pub top_right: char,
    pub bottom_left: char,
    pub bottom_right: char,
    pub horizontal: char,
    pub vertical: char,
}

pub const SINGLE_BORDER: BorderChars = BorderChars {
    top_left: '┌',
    top_right: '┐',
    bottom_left: '└',
    bottom_right: '┘',
    horizontal: '─',
    vertical: '│',
};

pub const DOUBLE_BORDER: BorderChars = BorderChars {
    top_left: '╔',
    top_right: '╗',
    bottom_left: '╚',
    bottom_right: '╝',
    horizontal: '═',
    vertical: '║',
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canvas {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::default(); width.saturating_mul(height)],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    #[allow(dead_code)] // Used by tests and available to future views.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    #[allow(dead_code)] // Used by tests and available to future views.
    pub fn cell(&self, x: usize, y: usize) -> Option<&Cell> {
        if x < self.width && y < self.height {
            self.cells.get(y * self.width + x)
        } else {
            None
        }
    }

    pub fn put(&mut self, x: isize, y: isize, ch: char, style: Style) {
        if x < 0 || y < 0 || ch.is_control() {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            self.cells[index] = Cell { ch, style };
        }
    }

    /// Print text, replacing existing cells, clipped to the canvas. Returns the
    /// number of characters consumed from `text` (including clipped ones).
    pub fn text(&mut self, x: isize, y: isize, text: &str, style: Style) -> usize {
        self.text_within(x, y, text, style, usize::MAX)
    }

    /// Print at most `max_width` characters, additionally clipped to the canvas.
    pub fn text_within(
        &mut self,
        x: isize,
        y: isize,
        text: &str,
        style: Style,
        max_width: usize,
    ) -> usize {
        let mut consumed = 0;
        for (offset, ch) in text.chars().enumerate() {
            if offset >= max_width {
                break;
            }
            self.put(x + offset as isize, y, ch, style);
            consumed = offset + 1;
        }
        consumed
    }

    /// Right-align text so its final character is at `x_right` (inclusive).
    pub fn text_right(&mut self, x_right: isize, y: isize, text: &str, style: Style) -> usize {
        let width = text.chars().count() as isize;
        self.text(x_right - width + 1, y, text, style)
    }

    pub fn fill(
        &mut self,
        x: isize,
        y: isize,
        width: usize,
        height: usize,
        ch: char,
        style: Style,
    ) {
        for row in 0..height {
            for column in 0..width {
                self.put(x + column as isize, y + row as isize, ch, style);
            }
        }
    }

    /// Fill a rectangle with spaces carrying the given style (useful for backgrounds).
    pub fn fill_bg(&mut self, x: isize, y: isize, width: usize, height: usize, style: Style) {
        self.fill(x, y, width, height, ' ', style);
    }

    /// Draw a rectangular border. `title`, when present, overwrites part of the
    /// top border as `" title "`, keeping the title's background style.
    pub fn frame(
        &mut self,
        x: isize,
        y: isize,
        width: usize,
        height: usize,
        border: BorderChars,
        style: Style,
        title: Option<(&str, Style)>,
    ) {
        if width < 2 || height < 2 {
            return;
        }
        let right = x + width as isize - 1;
        let bottom = y + height as isize - 1;
        self.put(x, y, border.top_left, style);
        self.put(right, y, border.top_right, style);
        self.put(x, bottom, border.bottom_left, style);
        self.put(right, bottom, border.bottom_right, style);
        for column in 1..width - 1 {
            self.put(x + column as isize, y, border.horizontal, style);
            self.put(x + column as isize, bottom, border.horizontal, style);
        }
        for row in 1..height - 1 {
            self.put(x, y + row as isize, border.vertical, style);
            self.put(right, y + row as isize, border.vertical, style);
        }

        if let Some((title, title_style)) = title {
            let available = width.saturating_sub(4);
            if available >= 1 {
                let shown: String = title.chars().take(available).collect();
                self.text(x + 2, y, &format!(" {shown} "), title_style);
            }
        }
    }

    /// Serialize a complete frame for an alternate-screen TUI.
    ///
    /// Each row is addressed absolutely and ends with SGR reset, so writing a
    /// full-width row cannot accidentally wrap and corrupt the following row.
    /// Synchronized-update markers are used where supported; unsupported
    /// terminals simply ignore those private sequences.
    pub fn append_ansi(&self, out: &mut String) {
        out.push_str("\x1b[?2026h\x1b[H");
        for row in 0..self.height {
            if row > 0 {
                out.push_str(&format!("\x1b[{};1H", row + 1));
            }
            let mut active = Style::default();
            for column in 0..self.width {
                let cell = self.cells[row * self.width + column];
                if cell.style != active {
                    out.push_str(&cell.style.sgr());
                    active = cell.style;
                }
                out.push(cell.ch);
            }
            out.push_str(RESET);
        }
        out.push_str("\x1b[?2026l");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(canvas: &Canvas) -> Vec<String> {
        (0..canvas.height())
            .map(|row| {
                (0..canvas.width())
                    .map(|column| canvas.cell(column, row).unwrap().ch)
                    .collect()
            })
            .collect()
    }

    #[test]
    fn new_canvas_is_default_styled_spaces() {
        let canvas = Canvas::new(4, 2);
        assert_eq!(plain(&canvas), vec!["    ".to_owned(), "    ".to_owned()]);
        assert!(canvas
            .cells()
            .iter()
            .all(|cell| cell.style == Style::default()));
    }

    #[test]
    fn text_and_clipping_work() {
        let mut canvas = Canvas::new(5, 2);
        canvas.text(-2, 0, "abcdef", Style::fg(2));
        canvas.text(3, 1, "xyz", Style::fg(3));
        canvas.text(20, 1, "ignored", Style::fg(4));
        assert_eq!(plain(&canvas), vec!["cdef ".to_owned(), "   xy".to_owned()]);
        assert_eq!(canvas.cell(0, 0).unwrap().style, Style::fg(2));
        assert_eq!(canvas.cell(1, 1).unwrap().style, Style::default());
    }

    #[test]
    fn right_alignment_uses_inclusive_edge() {
        let mut canvas = Canvas::new(8, 1);
        canvas.text_right(7, 0, "abc", Style::default());
        assert_eq!(plain(&canvas), vec!["     abc".to_owned()]);
    }

    #[test]
    fn frame_draws_border_and_title() {
        let mut canvas = Canvas::new(9, 4);
        canvas.frame(
            0,
            0,
            9,
            4,
            SINGLE_BORDER,
            Style::fg(6),
            Some(("Hi", Style::fg_bg(0, 2))),
        );
        assert_eq!(
            plain(&canvas),
            vec![
                "┌─ Hi ──┐".to_owned(),
                "│       │".to_owned(),
                "│       │".to_owned(),
                "└───────┘".to_owned(),
            ]
        );
        assert_eq!(canvas.cell(3, 0).unwrap().style, Style::fg_bg(0, 2));
        assert_eq!(canvas.cell(2, 0).unwrap().ch, ' ');
    }

    #[test]
    fn double_border_is_supported() {
        let mut canvas = Canvas::new(4, 3);
        canvas.frame(0, 0, 4, 3, DOUBLE_BORDER, Style::default(), None);
        assert_eq!(
            plain(&canvas),
            vec!["╔══╗".to_owned(), "║  ║".to_owned(), "╚══╝".to_owned()]
        );
    }

    #[test]
    fn serialization_uses_indexed_colors_and_resets_each_row() {
        let mut canvas = Canvas::new(2, 1);
        canvas.put(0, 0, 'A', Style::fg(6).with_bg(0));
        canvas.put(1, 0, 'B', Style::fg(14).with_bg(0).with_bold());
        let mut output = String::new();
        canvas.append_ansi(&mut output);
        assert!(output.contains("\x1b[0;36;40mA"));
        assert!(output.contains("\x1b[0;1;96;40mB"));
        assert!(output.ends_with("\x1b[0m\x1b[?2026l"));
        assert!(!output.contains("38;2;") && !output.contains("48;2;"));
    }
}
