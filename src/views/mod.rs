//! Screen composition: page + optional overlay dialog + tool hint line.

mod htop;
mod mc;

use crate::ansi::Style;
use crate::canvas::Canvas;
use crate::cli::{ColorDepth, ScreenKind};

pub const HTOP_MIN_WIDTH: usize = 64;
pub const HTOP_MIN_HEIGHT: usize = 18;
pub const MC_MIN_WIDTH: usize = 70;
pub const MC_MIN_HEIGHT: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenState {
    pub depth: ColorDepth,
    pub dialog: bool,
}

impl ScreenState {
    pub fn new(depth: ColorDepth) -> Self {
        Self {
            depth,
            dialog: false,
        }
    }
}

pub fn render_screen(kind: ScreenKind, width: usize, height: usize, state: ScreenState) -> Canvas {
    let mut canvas = Canvas::new(width, height);
    if width == 0 || height == 0 {
        return canvas;
    }

    let (minimum_width, minimum_height) = match kind {
        ScreenKind::Htop => (HTOP_MIN_WIDTH, HTOP_MIN_HEIGHT),
        ScreenKind::Mc => (MC_MIN_WIDTH, MC_MIN_HEIGHT),
    };
    let area_height = height - 1;

    if width < minimum_width || height < minimum_height {
        draw_too_small(
            &mut canvas,
            kind,
            minimum_width,
            minimum_height,
            area_height,
        );
    } else {
        match kind {
            ScreenKind::Htop => htop::draw_page(&mut canvas, state, area_height),
            ScreenKind::Mc => mc::draw_page(&mut canvas, state, area_height),
        }
        if state.dialog {
            match kind {
                ScreenKind::Htop => htop::draw_dialog(&mut canvas, state, area_height),
                ScreenKind::Mc => mc::draw_dialog(&mut canvas, state, area_height),
            }
        }
    }

    draw_hud(&mut canvas, kind, state, height - 1);
    canvas
}

fn draw_too_small(
    canvas: &mut Canvas,
    kind: ScreenKind,
    minimum_width: usize,
    minimum_height: usize,
    area_height: usize,
) {
    if area_height >= 3 {
        let title = format!("{} preview needs a larger terminal", kind.label());
        let detail =
            format!("Resize to at least {minimum_width} x {minimum_height}. Press q to quit.");
        let center_y = area_height / 2;
        draw_centered(
            canvas,
            center_y.saturating_sub(1),
            &title,
            Style::default().with_bold(),
        );
        draw_centered(canvas, center_y + 1, &detail, Style::default());
    } else if area_height >= 1 {
        draw_centered(
            canvas,
            0,
            "Terminal too small. Press q to quit.",
            Style::default(),
        );
    }
}

fn draw_centered(canvas: &mut Canvas, y: usize, text: &str, style: Style) {
    let width = text.chars().count();
    if width > canvas.width() {
        canvas.text_within(0, y as isize, text, style, canvas.width());
    } else {
        let x = (canvas.width() - width) / 2;
        canvas.text(x as isize, y as isize, text, style);
    }
}

fn draw_hud(canvas: &mut Canvas, kind: ScreenKind, state: ScreenState, y: usize) {
    let width = canvas.width();
    canvas.fill_bg(0, y as isize, width, 1, Style::default());

    let dialog_action = if state.dialog { "close" } else { "dialog" };
    let full_prefix = format!("show-colors | {} | ", kind.label());
    let depth = state.depth.label();
    let full_tail = format!(" | c=toggle depth  d={dialog_action}  q=quit");
    let full_width =
        full_prefix.chars().count() + depth.chars().count() + full_tail.chars().count();

    if full_width <= width {
        let x = 0isize;
        canvas.text(x, y as isize, &full_prefix, Style::default());
        let depth_x = x + full_prefix.chars().count() as isize;
        canvas.text(depth_x, y as isize, depth, Style::default().with_bold());
        let tail_x = depth_x + depth.chars().count() as isize;
        canvas.text(tail_x, y as isize, &full_tail, Style::default());
    } else {
        let prefix = format!("{} | ", kind.label());
        let tail = format!(" | c:depth  d:{dialog_action}  q:quit");
        canvas.text(0, y as isize, &prefix, Style::default());
        let depth_x = prefix.chars().count() as isize;
        canvas.text(depth_x, y as isize, depth, Style::default().with_bold());
        let tail_x = depth_x + depth.chars().count() as isize;
        canvas.text(tail_x, y as isize, &tail, Style::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn too_small_screen_is_safe_at_extreme_sizes() {
        for width in [0usize, 1, 10, 63] {
            for height in [0usize, 1, 2, 5] {
                let canvas = render_screen(
                    ScreenKind::Htop,
                    width,
                    height,
                    ScreenState::new(ColorDepth::Colors16),
                );
                assert_eq!(canvas.width(), width);
                assert_eq!(canvas.height(), height);
            }
        }
    }

    #[test]
    fn hud_shows_mode_and_depth_including_dialog_state() {
        let mut state = ScreenState::new(ColorDepth::Colors256);
        state.dialog = true;
        let canvas = render_screen(ScreenKind::Htop, 100, 30, state);
        let row: String = (0..100).map(|x| canvas.cell(x, 29).unwrap().ch).collect();
        assert!(row.contains("show-colors | htop-like | 256 colors"));
        assert!(row.contains("d=close"));
        assert!(row.contains("q=quit"));
    }

    #[test]
    fn hud_falls_back_to_compact_text_at_minimum_width() {
        let canvas = render_screen(
            ScreenKind::Htop,
            64,
            18,
            ScreenState::new(ColorDepth::Colors16),
        );
        let row: String = (0..64).map(|x| canvas.cell(x, 17).unwrap().ch).collect();
        assert!(row.starts_with("htop-like | 16 colors"));
        assert!(row.contains("c:depth"));
        assert!(row.contains("q:quit"));
    }
}
