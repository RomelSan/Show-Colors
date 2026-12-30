//! A Midnight Commander-like color test screen.
//!
//! 16-color mode follows the stock `default.ini` skin (the two blue file
//! panels, cyan menu/selection bars, yellow headers, and file-type highlights).
//! 256-color mode follows the stock `modarin256.ini` skin, whose UI colors are
//! deliberately fixed xterm indexes and therefore do not follow the terminal
//! palette. The bottom hint/prompt and the tool HUD still use the live theme.

use crate::ansi::Style;
use crate::canvas::{BorderChars, Canvas, DOUBLE_BORDER, SINGLE_BORDER};
use crate::cli::ColorDepth;

use super::ScreenState;

const DATE_WIDTH: usize = 12;
const SIZE_WIDTH: usize = 5;

#[derive(Clone, Copy)]
struct McPalette {
    core: Style,
    frame: Style,
    header: Style,
    selected: Style,
    menu: Style,
    menu_hot: Style,
    dialog: Style,
    dialog_focus: Style,
    dialog_hot: Style,
    dialog_hot_focus: Style,
    dialog_title: Style,
    dialog_frame: Style,
    input: Style,
    input_unchanged: Style,
    button_hotkey: Style,
    button: Style,
    dialog_border: BorderChars,
    file_bg: u8,
}

impl McPalette {
    fn new(depth: ColorDepth) -> Self {
        match depth {
            ColorDepth::Colors16 => Self {
                core: Style::fg_bg(7, 4), // lightgray;blue
                frame: Style::fg_bg(7, 4),
                header: Style::fg_bg(11, 4),          // yellow;blue
                selected: Style::fg_bg(0, 6),         // black;cyan
                menu: Style::fg_bg(15, 6),            // white;cyan
                menu_hot: Style::fg_bg(11, 6),        // yellow;cyan
                dialog: Style::fg_bg(0, 7),           // black;lightgray
                dialog_focus: Style::fg_bg(0, 6),     // black;cyan
                dialog_hot: Style::fg_bg(4, 7),       // blue;lightgray
                dialog_hot_focus: Style::fg_bg(4, 6), // blue;cyan
                dialog_title: Style::fg_bg(4, 7),     // blue;lightgray
                dialog_frame: Style::fg_bg(0, 7),     // black;lightgray
                input: Style::fg_bg(0, 6),            // black;cyan
                input_unchanged: Style::fg_bg(8, 6),  // gray;cyan
                button_hotkey: Style::fg_bg(15, 0),   // white;black
                button: Style::fg_bg(0, 6),           // black;cyan
                dialog_border: SINGLE_BORDER,
                file_bg: 4,
            },
            ColorDepth::Colors256 => Self {
                core: Style::fg_bg(252, 237),
                frame: Style::fg_bg(252, 237),
                header: Style::fg_bg(180, 237).with_bold(),
                selected: Style::fg_bg(253, 23),
                menu: Style::fg_bg(252, 239),
                menu_hot: Style::fg_bg(214, 239),
                dialog: Style::fg_bg(252, 239),
                dialog_focus: Style::fg_bg(228, 23).with_bold(),
                dialog_hot: Style::fg_bg(214, 239),
                dialog_hot_focus: Style::fg_bg(214, 23),
                dialog_title: Style::fg_bg(180, 239).with_bold(),
                dialog_frame: Style::fg_bg(252, 239),
                input: Style::fg_bg(187, 235).with_bold(),
                input_unchanged: Style::fg_bg(144, 235).with_bold(),
                button_hotkey: Style::fg_bg(214, 238).with_bold(),
                button: Style::fg_bg(253, 236),
                dialog_border: DOUBLE_BORDER,
                file_bg: 237,
            },
        }
    }
}

#[derive(Clone, Copy)]
enum FileKind {
    Directory,
    Normal,
    Document,
    Executable,
    Archive,
    Graph,
    Database,
    Temp,
    Special,
    Media,
    Source,
    Symlink,
    BrokenLink,
    Core,
}

fn file_style(kind: FileKind, palette: &McPalette) -> Style {
    if palette.file_bg == 4 {
        let fg = match kind {
            FileKind::Directory => 15,  // white
            FileKind::Normal => 7,      // lightgray
            FileKind::Document => 3,    // brown
            FileKind::Executable => 10, // brightgreen
            FileKind::Archive => 13,    // brightmagenta
            FileKind::Graph => 14,      // brightcyan
            FileKind::Database => 9,    // brightred
            FileKind::Temp => 8,        // gray
            FileKind::Special => 0,     // black
            FileKind::Media => 2,       // green
            FileKind::Source => 6,      // cyan
            FileKind::Symlink => 7,     // lightgray
            FileKind::BrokenLink => 9,  // brightred
            FileKind::Core => 1,        // red
        };
        Style::fg_bg(fg, 4)
    } else {
        let fg = match kind {
            FileKind::Directory => 144,
            FileKind::Normal => 252,
            FileKind::Document => 153,
            FileKind::Executable => 114,
            FileKind::Archive => 172,
            FileKind::Graph => 216,
            FileKind::Database => 103,
            FileKind::Temp => 245,
            FileKind::Special => 142,
            FileKind::Media => 141,
            FileKind::Source => 109,
            FileKind::Symlink => 45,
            FileKind::BrokenLink => 203,
            FileKind::Core => 197,
        };
        let style = Style::fg_bg(fg, palette.file_bg);
        if matches!(kind, FileKind::Directory) {
            style.with_bold()
        } else {
            style
        }
    }
}

struct Entry {
    name: &'static str,
    kind: FileKind,
    size: &'static str,
    date: &'static str,
}

const LEFT_FILES: &[Entry] = &[
    Entry {
        name: "..",
        kind: FileKind::Directory,
        size: "",
        date: "",
    },
    Entry {
        name: "src/",
        kind: FileKind::Directory,
        size: "",
        date: "Dec 28 21:42",
    },
    Entry {
        name: "README.md",
        kind: FileKind::Document,
        size: "5.2K",
        date: "Dec 28 22:58",
    },
    Entry {
        name: "ai.md",
        kind: FileKind::Document,
        size: "8.7K",
        date: "Dec 28 23:01",
    },
    Entry {
        name: "build.sh",
        kind: FileKind::Executable,
        size: "1.4K",
        date: "Dec 28 22:30",
    },
    Entry {
        name: "release.tar.zst",
        kind: FileKind::Archive,
        size: "2.8M",
        date: "Dec 28 21:15",
    },
    Entry {
        name: "screenshot.png",
        kind: FileKind::Graph,
        size: "84K",
        date: "Dec 28 22:12",
    },
    Entry {
        name: "data.sqlite",
        kind: FileKind::Database,
        size: "1.1M",
        date: "Dec 28 20:54",
    },
    Entry {
        name: "firmware.bin",
        kind: FileKind::Special,
        size: "64K",
        date: "Dec 20 18:03",
    },
    Entry {
        name: "podcast.mp3",
        kind: FileKind::Media,
        size: "12M",
        date: "Dec 19 09:21",
    },
    Entry {
        name: "notes.tmp",
        kind: FileKind::Temp,
        size: "2.1K",
        date: "Dec 28 22:59",
    },
    Entry {
        name: "core.4821",
        kind: FileKind::Core,
        size: "128M",
        date: "Dec 27 16:18",
    },
    Entry {
        name: "old-link",
        kind: FileKind::Symlink,
        size: "18",
        date: "Dec 01 10:22",
    },
    Entry {
        name: "broken-link",
        kind: FileKind::BrokenLink,
        size: "24",
        date: "Dec 01 10:22",
    },
    Entry {
        name: "Cargo.toml",
        kind: FileKind::Normal,
        size: "612",
        date: "Dec 28 22:44",
    },
    Entry {
        name: "Cargo.lock",
        kind: FileKind::Normal,
        size: "18K",
        date: "Dec 28 22:45",
    },
    Entry {
        name: "docs/",
        kind: FileKind::Directory,
        size: "",
        date: "Dec 28 21:40",
    },
    Entry {
        name: "tools/",
        kind: FileKind::Directory,
        size: "",
        date: "Dec 27 14:09",
    },
];

const RIGHT_FILES: &[Entry] = &[
    Entry {
        name: "..",
        kind: FileKind::Directory,
        size: "",
        date: "",
    },
    Entry {
        name: "main.rs",
        kind: FileKind::Source,
        size: "3.1K",
        date: "Dec 28 22:50",
    },
    Entry {
        name: "ansi.rs",
        kind: FileKind::Source,
        size: "6.4K",
        date: "Dec 28 22:56",
    },
    Entry {
        name: "canvas.rs",
        kind: FileKind::Source,
        size: "11K",
        date: "Dec 28 22:51",
    },
    Entry {
        name: "cli.rs",
        kind: FileKind::Source,
        size: "5.8K",
        date: "Dec 28 22:44",
    },
    Entry {
        name: "palette.rs",
        kind: FileKind::Source,
        size: "4.3K",
        date: "Dec 28 22:48",
    },
    Entry {
        name: "views/",
        kind: FileKind::Directory,
        size: "",
        date: "Dec 28 22:52",
    },
    Entry {
        name: "README.md",
        kind: FileKind::Document,
        size: "2.0K",
        date: "Dec 28 21:42",
    },
    Entry {
        name: "logo.png",
        kind: FileKind::Graph,
        size: "21K",
        date: "Dec 20 11:05",
    },
    Entry {
        name: "data.sqlite",
        kind: FileKind::Database,
        size: "1.1M",
        date: "Dec 28 20:54",
    },
    Entry {
        name: "build.sh",
        kind: FileKind::Executable,
        size: "1.4K",
        date: "Dec 28 22:30",
    },
    Entry {
        name: "bundle.tar.zst",
        kind: FileKind::Archive,
        size: "420K",
        date: "Dec 27 17:16",
    },
    Entry {
        name: "sample.mp3",
        kind: FileKind::Media,
        size: "3.2M",
        date: "Dec 19 09:21",
    },
    Entry {
        name: "notes.tmp",
        kind: FileKind::Temp,
        size: "860",
        date: "Dec 28 22:59",
    },
    Entry {
        name: "old-link",
        kind: FileKind::Symlink,
        size: "18",
        date: "Dec 01 10:22",
    },
    Entry {
        name: "tools/",
        kind: FileKind::Directory,
        size: "",
        date: "Dec 27 14:09",
    },
];

const LEFT_SELECTED: usize = 1;
const LEFT_PATH: &str = "[<] /home/demo/project";
const RIGHT_PATH: &str = "/home/demo/project/src";

pub(super) fn draw_page(canvas: &mut Canvas, state: ScreenState, height: usize) {
    let width = canvas.width();
    let palette = McPalette::new(state.depth);
    draw_menu_bar(canvas, &palette);

    let function_y = height.saturating_sub(1);
    let prompt_y = function_y.saturating_sub(1);
    let hint_y = prompt_y.saturating_sub(1);
    let panel_y = 1usize;
    let panel_height = hint_y.saturating_sub(panel_y);

    let left_width = (width - 1) / 2;
    let right_x = left_width + 1;
    let right_width = width.saturating_sub(right_x);
    if panel_height >= 3 && left_width >= 4 && right_width >= 4 {
        draw_panel(
            canvas,
            0,
            panel_y,
            left_width,
            panel_height,
            LEFT_PATH,
            LEFT_FILES,
            Some(LEFT_SELECTED),
            &palette,
        );
        draw_panel(
            canvas,
            right_x as isize,
            panel_y,
            right_width,
            panel_height,
            RIGHT_PATH,
            RIGHT_FILES,
            None,
            &palette,
        );
    }

    draw_hint(canvas, hint_y, &palette);
    draw_prompt(canvas, prompt_y, &palette);
    draw_function_bar(canvas, function_y, &palette);
}

fn draw_menu_bar(canvas: &mut Canvas, palette: &McPalette) {
    let width = canvas.width();
    canvas.fill_bg(0, 0, width, 1, palette.menu);
    let items = ["Left", "File", "Command", "Options", "Right", "Help"];
    let mut x = 1usize;
    for label in items {
        let needed = label.chars().count() + 2;
        if x + needed > width {
            break;
        }
        x += draw_hot_label(canvas, x as isize, 0, label, palette.menu, palette.menu_hot);
        x += canvas.text(x as isize, 0, "  ", palette.menu);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_panel(
    canvas: &mut Canvas,
    x: isize,
    y: usize,
    width: usize,
    height: usize,
    title: &str,
    files: &[Entry],
    selected: Option<usize>,
    palette: &McPalette,
) {
    canvas.fill_bg(x, y as isize, width, height, palette.core);
    canvas.frame(
        x,
        y as isize,
        width,
        height,
        SINGLE_BORDER,
        palette.frame,
        Some((title, palette.header)),
    );
    let interior_height = height.saturating_sub(2);
    let has_metadata = width >= 38;
    let name_width = if has_metadata {
        width.saturating_sub(23)
    } else {
        width.saturating_sub(4)
    };

    for (row_index, entry) in files.iter().take(interior_height).enumerate() {
        let row_y = y as isize + 1 + row_index as isize;
        let is_selected = selected == Some(row_index);
        if is_selected {
            canvas.fill_bg(x + 1, row_y, width.saturating_sub(2), 1, palette.selected);
        }

        let name_style = if is_selected {
            palette.selected
        } else {
            file_style(entry.kind, palette)
        };
        let name = fit_text(entry.name, name_width);
        canvas.text(x + 2, row_y, &name, name_style);

        if has_metadata {
            let meta_style = if is_selected {
                palette.selected
            } else {
                palette.core
            };
            let date_right = x + width as isize - 3;
            let date_start = date_right - DATE_WIDTH as isize + 1;
            let size_right = date_start - 2;
            let date = fit_text(entry.date, DATE_WIDTH);
            let size = fit_text(entry.size, SIZE_WIDTH);
            canvas.text_right(size_right, row_y, &size, meta_style);
            canvas.text_right(date_right, row_y, &date, meta_style);
        }
    }
}

fn draw_hint(canvas: &mut Canvas, y: usize, _palette: &McPalette) {
    let width = canvas.width();
    canvas.fill_bg(0, y as isize, width, 1, Style::default());
    let hint = "Hint: src/ is a directory. Press Enter to open it.";
    canvas.text_within(0, y as isize, hint, Style::default(), width);
}

fn draw_prompt(canvas: &mut Canvas, y: usize, _palette: &McPalette) {
    let width = canvas.width();
    canvas.fill_bg(0, y as isize, width, 1, Style::default());
    let prompt = "demo@studio:~/project$ ";
    canvas.text_within(0, y as isize, prompt, Style::default(), width);
}

fn draw_function_bar(canvas: &mut Canvas, y: usize, palette: &McPalette) {
    let width = canvas.width();
    canvas.fill_bg(0, y as isize, width, 1, palette.button);
    let items = [
        ("1", "Help"),
        ("2", "Menu"),
        ("3", "View"),
        ("4", "Edit"),
        ("5", "Copy"),
        ("6", "RenMov"),
        ("7", "Mkdir"),
        ("8", "Delete"),
        ("9", "PullDn"),
        ("10", "Quit"),
    ];
    let mut x = 0usize;
    for (hotkey, label) in items {
        let needed = hotkey.chars().count() + label.chars().count() + 1;
        if x + needed > width {
            break;
        }
        x += canvas.text(x as isize, y as isize, hotkey, palette.button_hotkey);
        x += canvas.text(x as isize, y as isize, label, palette.button);
        x += canvas.text(x as isize, y as isize, " ", palette.button);
    }
}

fn draw_hot_label(
    canvas: &mut Canvas,
    x: isize,
    y: isize,
    text: &str,
    base: Style,
    hot: Style,
) -> usize {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return 0;
    }
    canvas.put(x, y, chars[0], hot);
    for (offset, ch) in chars.iter().enumerate().skip(1) {
        canvas.put(x + offset as isize, y, *ch, base);
    }
    chars.len()
}

fn fit_text(text: &str, width: usize) -> String {
    text.chars().take(width).collect()
}

pub(super) fn draw_dialog(canvas: &mut Canvas, state: ScreenState, area_height: usize) {
    let width = canvas.width();
    let palette = McPalette::new(state.depth);
    let dialog_width = 64usize.min(width.saturating_sub(6)).max(40);
    let dialog_height = 11usize.min(area_height.saturating_sub(2));
    if dialog_width < 40 || dialog_height < 11 {
        return;
    }
    let x = ((width - dialog_width) / 2) as isize;
    let y = ((area_height - dialog_height) / 2) as isize;

    canvas.fill_bg(x, y, dialog_width, dialog_height, palette.dialog);
    canvas.frame(
        x,
        y,
        dialog_width,
        dialog_height,
        palette.dialog_border,
        palette.dialog_frame,
        Some(("Copy", palette.dialog_title)),
    );

    let inner_width = dialog_width.saturating_sub(4);
    let body = "Copy the selected item to the destination below.";
    canvas.text_within(
        x + 2,
        y + 1,
        &fit_text(body, inner_width),
        palette.dialog,
        inner_width,
    );

    let label_x = x + 2;
    let field_x = x + 20;
    let field_width = dialog_width.saturating_sub(22);
    draw_hot_label(
        canvas,
        label_x,
        y + 3,
        "Source:",
        palette.dialog,
        palette.dialog_hot,
    );
    draw_field(
        canvas,
        field_x,
        y + 3,
        field_width,
        " /home/demo/project/src/",
        palette.input,
    );
    draw_hot_label(
        canvas,
        label_x,
        y + 4,
        "Destination:",
        palette.dialog,
        palette.dialog_hot,
    );
    draw_field(
        canvas,
        field_x,
        y + 4,
        field_width,
        " /home/demo/archive/",
        palette.input_unchanged,
    );

    let checkbox_y = y + 6;
    let checkbox_width = dialog_width.saturating_sub(4);
    canvas.fill_bg(x + 2, checkbox_y, checkbox_width, 1, palette.dialog_focus);
    let mut cursor = x + 3;
    cursor += canvas.text(cursor, checkbox_y, " [x] ", palette.dialog_focus) as isize;
    cursor += canvas.text(cursor, checkbox_y, "P", palette.dialog_hot_focus) as isize;
    canvas.text(
        cursor,
        checkbox_y,
        &fit_text("reserve file attributes", checkbox_width.saturating_sub(9)),
        palette.dialog_focus,
    );

    let second_y = y + 7;
    canvas.fill_bg(x + 2, second_y, checkbox_width, 1, palette.dialog);
    let mut cursor = x + 3;
    cursor += canvas.text(cursor, second_y, " [ ] ", palette.dialog) as isize;
    cursor += canvas.text(cursor, second_y, "F", palette.dialog_hot) as isize;
    canvas.text(
        cursor,
        second_y,
        &fit_text("ollow symbolic links", checkbox_width.saturating_sub(9)),
        palette.dialog,
    );

    let button_y = y + 9;
    let button_row = "[ < OK > ]   [ Cancel ]";
    let button_width = button_row.chars().count() as isize;
    let mut button_x = x + 1 + (dialog_width as isize - 2 - button_width) / 2;
    button_x += canvas.text(button_x, button_y, "[ < ", palette.dialog_focus) as isize;
    button_x += canvas.text(button_x, button_y, "O", palette.dialog_hot_focus) as isize;
    button_x += canvas.text(button_x, button_y, "K > ]", palette.dialog_focus) as isize;
    button_x += canvas.text(button_x, button_y, "   ", palette.dialog) as isize;
    button_x += canvas.text(button_x, button_y, "[ ", palette.dialog) as isize;
    button_x += canvas.text(button_x, button_y, "C", palette.dialog_hot) as isize;
    canvas.text(button_x, button_y, "ancel ]", palette.dialog);
}

fn draw_field(canvas: &mut Canvas, x: isize, y: isize, width: usize, text: &str, style: Style) {
    canvas.fill_bg(x, y, width, 1, style);
    canvas.text_within(x, y, &fit_text(text, width), style, width);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::ScreenKind;
    use crate::views::render_screen;

    fn indexes(canvas: &Canvas) -> Vec<u8> {
        let mut indexes = Vec::new();
        for cell in canvas.cells() {
            if let Some(index) = cell.style.fg {
                indexes.push(index);
            }
            if let Some(index) = cell.style.bg {
                indexes.push(index);
            }
        }
        indexes
    }

    fn plain(canvas: &Canvas) -> String {
        canvas.cells().iter().map(|cell| cell.ch).collect()
    }

    #[test]
    fn colors16_skin_stays_within_theme_slots() {
        for dialog in [false, true] {
            let state = ScreenState {
                depth: ColorDepth::Colors16,
                dialog,
            };
            let canvas = render_screen(ScreenKind::Mc, 100, 30, state);
            let used = indexes(&canvas);
            assert!(!used.is_empty());
            assert!(used.iter().all(|&index| index < 16), "{used:?}");
            assert!(used.contains(&4)); // blue panels
            assert!(used.contains(&6)); // cyan menu/selection
            assert!(used.contains(&11)); // yellow header/menu hotkeys
        }
    }

    #[test]
    fn colors256_skin_uses_fixed_extended_skin_colors() {
        let state = ScreenState {
            depth: ColorDepth::Colors256,
            dialog: false,
        };
        let canvas = render_screen(ScreenKind::Mc, 100, 30, state);
        let used = indexes(&canvas);
        assert!(used.contains(&237)); // panel background
        assert!(used.contains(&239)); // menu/dialog background
        assert!(used.contains(&23)); // selected-row background
        assert!(used.iter().any(|&index| index >= 240));
        // The tool HUD uses the live theme (no explicit color), so the screen
        // mixes fixed MC skin colors with the current terminal colors.
        let hud = (0..100)
            .map(|x| canvas.cell(x, 29).unwrap())
            .collect::<Vec<_>>();
        assert!(hud
            .iter()
            .all(|cell| cell.style.fg.is_none() && cell.style.bg.is_none()));
    }

    #[test]
    fn page_contains_panels_menu_and_file_highlights() {
        let canvas = render_screen(
            ScreenKind::Mc,
            100,
            30,
            ScreenState::new(ColorDepth::Colors16),
        );
        let text = plain(&canvas);
        assert!(text.contains("Left"));
        assert!(text.contains("src/"));
        assert!(text.contains("README.md"));
        assert!(text.contains("screenshot.png"));
        assert!(text.contains("data.sqlite"));
        assert!(text.contains("Dec 28 22:58"));
        assert!(text.contains("/home/demo/project"));
        assert!(text.contains("Hint:"));
        assert!(text.contains("RenMov"));
        let selected_row = 1 + 1 + LEFT_SELECTED;
        let selected_cell = canvas.cell(2, selected_row).unwrap();
        assert_eq!(selected_cell.style, Style::fg_bg(0, 6));
    }

    #[test]
    fn dialog_has_all_dialog_color_roles() {
        let state = ScreenState {
            depth: ColorDepth::Colors16,
            dialog: true,
        };
        let canvas = render_screen(ScreenKind::Mc, 100, 30, state);
        let text = plain(&canvas);
        assert!(text.contains("Copy"));
        assert!(text.contains("Source:"));
        assert!(text.contains("Destination:"));
        assert!(text.contains("[ < OK > ]"));
        assert!(text.contains("[ Cancel ]"));
        let used = indexes(&canvas);
        for index in [0, 4, 6, 7, 8] {
            assert!(used.contains(&index), "missing dialog ANSI slot {index}");
        }
    }

    #[test]
    fn dialog_uses_double_border_in_256_mode() {
        let state = ScreenState {
            depth: ColorDepth::Colors256,
            dialog: true,
        };
        let canvas = render_screen(ScreenKind::Mc, 100, 30, state);
        let text = plain(&canvas);
        assert!(
            text.contains('╔') && text.contains('╗') && text.contains('╚') && text.contains('╝')
        );
    }

    #[test]
    fn layout_renders_at_all_supported_sizes_and_depths() {
        for width in [70, 71, 79, 80, 99, 100, 140] {
            for height in [18, 19, 23, 24, 30, 40] {
                for depth in [ColorDepth::Colors16, ColorDepth::Colors256] {
                    for dialog in [false, true] {
                        let canvas = render_screen(
                            ScreenKind::Mc,
                            width,
                            height,
                            ScreenState { depth, dialog },
                        );
                        assert_eq!(canvas.width(), width);
                        assert_eq!(canvas.height(), height);
                    }
                }
            }
        }
    }
}
