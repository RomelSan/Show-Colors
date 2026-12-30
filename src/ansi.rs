//! ANSI Style primitives used by both the plain palette printer and the TUI.
//!
//! Every colored cell in this project carries an ANSI palette index. There is
//! deliberately no RGB color type: the active Windows Terminal theme is what
//! gives indexes 0-15 their visible colors.

use std::fmt::Write as _;

pub const RESET: &str = "\x1b[0m";

pub const ANSI_NAMES: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "brightBlack",
    "brightRed",
    "brightGreen",
    "brightYellow",
    "brightBlue",
    "brightMagenta",
    "brightCyan",
    "brightWhite",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub bold: bool,
    pub dim: bool,
    pub underline: bool,
    pub reverse: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    /// ANSI palette index 0-255. `None` means the terminal's default foreground.
    pub fg: Option<u8>,
    /// ANSI palette index 0-255. `None` means the terminal's default background.
    pub bg: Option<u8>,
    pub modifiers: Modifiers,
}

impl Style {
    pub const fn new() -> Self {
        Self {
            fg: None,
            bg: None,
            modifiers: Modifiers {
                bold: false,
                dim: false,
                underline: false,
                reverse: false,
            },
        }
    }

    pub const fn fg(index: u8) -> Self {
        Self {
            fg: Some(index),
            ..Self::new()
        }
    }

    pub const fn fg_bg(fg: u8, bg: u8) -> Self {
        Self {
            fg: Some(fg),
            bg: Some(bg),
            ..Self::new()
        }
    }

    pub const fn bg(index: u8) -> Self {
        Self {
            fg: None,
            bg: Some(index),
            ..Self::new()
        }
    }

    pub const fn with_bold(mut self) -> Self {
        self.modifiers.bold = true;
        self
    }

    #[allow(dead_code)] // Styling API exercised by tests and available to new views.
    pub const fn with_bg(mut self, index: u8) -> Self {
        self.bg = Some(index);
        self
    }

    pub const fn with_dim(mut self) -> Self {
        self.modifiers.dim = true;
        self
    }

    #[allow(dead_code)] // Styling API available to new views.
    pub const fn with_underline(mut self) -> Self {
        self.modifiers.underline = true;
        self
    }

    #[allow(dead_code)] // Styling API available to new views.
    pub const fn with_reverse(mut self) -> Self {
        self.modifiers.reverse = true;
        self
    }

    /// Return a complete SGR sequence (including a leading reset).
    ///
    /// Palette slots 0-15 always use the classic SGR foreground/background
    /// codes (30-37, 90-97, 40-47, 100-107). Indexes 16-255 use the indexed
    /// `38;5;n` / `48;5;n` forms. No 24-bit sequence is ever emitted.
    pub fn sgr(&self) -> String {
        let mut codes: Vec<u16> = vec![0];
        if self.modifiers.bold {
            codes.push(1);
        }
        if self.modifiers.dim {
            codes.push(2);
        }
        if self.modifiers.underline {
            codes.push(4);
        }
        if self.modifiers.reverse {
            codes.push(7);
        }
        if let Some(index) = self.fg {
            push_color(&mut codes, index, true);
        }
        if let Some(index) = self.bg {
            push_color(&mut codes, index, false);
        }

        let mut out = String::from("\x1b[");
        for (position, code) in codes.iter().enumerate() {
            if position > 0 {
                out.push(';');
            }
            let _ = write!(out, "{code}");
        }
        out.push('m');
        out
    }
}

fn push_color(codes: &mut Vec<u16>, index: u8, foreground: bool) {
    let base = if foreground { 30 } else { 40 };
    let bright = if foreground { 90 } else { 100 };
    match index {
        0..=7 => codes.push(base + u16::from(index)),
        8..=15 => codes.push(bright + u16::from(index - 8)),
        16..=255 => {
            codes.push(if foreground { 38 } else { 48 });
            codes.push(5);
            codes.push(u16::from(index));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_style_is_a_plain_reset() {
        assert_eq!(Style::default().sgr(), "\x1b[0m");
    }

    #[test]
    fn classic_and_bright_codes_match_ansi_slots() {
        assert_eq!(Style::fg(0).sgr(), "\x1b[0;30m");
        assert_eq!(Style::fg(7).sgr(), "\x1b[0;37m");
        assert_eq!(Style::fg(8).sgr(), "\x1b[0;90m");
        assert_eq!(Style::fg(15).sgr(), "\x1b[0;97m");
        assert_eq!(Style::bg(1).sgr(), "\x1b[0;41m");
        assert_eq!(Style::bg(9).sgr(), "\x1b[0;101m");
    }

    #[test]
    fn extended_codes_are_indexed_not_rgb() {
        assert_eq!(Style::fg(16).sgr(), "\x1b[0;38;5;16m");
        assert_eq!(Style::fg(237).sgr(), "\x1b[0;38;5;237m");
        assert_eq!(Style::bg(23).sgr(), "\x1b[0;48;5;23m");
        let styled = Style::fg(214).with_bg(238).with_bold();
        assert_eq!(styled.sgr(), "\x1b[0;1;38;5;214;48;5;238m");
        for index in 0..=255 {
            let sgr = Style::fg(index).with_bg(index).sgr();
            assert!(!sgr.contains("38;2;") && !sgr.contains("48;2;"));
        }
    }

    #[test]
    fn modifiers_are_combined_with_reset_first() {
        let style = Style::fg(0)
            .with_bg(6)
            .with_bold()
            .with_dim()
            .with_underline()
            .with_reverse();
        assert_eq!(style.sgr(), "\x1b[0;1;2;4;7;30;46m");
    }
}
