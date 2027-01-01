//! Theme readability rating (`show-colors rate`).
//!
//! Text contrast is measured with the WCAG 2.x relative-luminance ratio.
//! Checks are grouped into three app scores and combined with fixed weights:
//! prompt 40%, htop-like 16-color mock 40%, mc-like 16-color mock 20%.
//! A check passes at >=4.5:1; 3.0–4.49:1 is reported as marginal and is not
//! counted as a pass; below 3.0:1 is reported as a failure.
//! A separate, unweighted CVD-friendly verdict checks the default foreground
//! and all 16 ANSI slots against the default background at the same 4.5:1
//! target.

use std::io::{self, Write};

use crate::theme::{self, RatingTheme, Rgb};

pub const PROMPT_WEIGHT: f64 = 0.40;
pub const HTOP_WEIGHT: f64 = 0.40;
pub const MC_WEIGHT: f64 = 0.20;
pub const PASS_THRESHOLD: f64 = 4.5;
pub const MARGINAL_THRESHOLD: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Default,
    Index(u8),
}

#[derive(Clone, Copy, Debug)]
struct CheckDef {
    label: &'static str,
    fg: Slot,
    bg: Slot,
    bold: bool,
}

use Slot::{Default as DefaultSlot, Index};

const PROMPT_CHECKS: &[CheckDef] = &[
    CheckDef {
        label: "Default text",
        fg: DefaultSlot,
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Red accent (31)",
        fg: Index(1),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Bright red accent (91)",
        fg: Index(9),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Green accent (32)",
        fg: Index(2),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Bright green accent (92)",
        fg: Index(10),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Yellow accent (33)",
        fg: Index(3),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Bright yellow accent (93)",
        fg: Index(11),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Blue accent (34)",
        fg: Index(4),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Bright blue accent (94)",
        fg: Index(12),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Purple accent (35)",
        fg: Index(5),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Bright purple accent (95)",
        fg: Index(13),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Cyan accent (36)",
        fg: Index(6),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Bright cyan accent (96)",
        fg: Index(14),
        bg: DefaultSlot,
        bold: false,
    },
];

const HTOP_CHECKS: &[CheckDef] = &[
    CheckDef {
        label: "Default process text",
        fg: DefaultSlot,
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Header (black on green)",
        fg: Index(0),
        bg: Index(2),
        bold: false,
    },
    CheckDef {
        label: "Selection/function bar (black on cyan)",
        fg: Index(0),
        bg: Index(6),
        bold: false,
    },
    CheckDef {
        label: "Function-key labels (white)",
        fg: Index(7),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Meter labels/MB values (cyan)",
        fg: Index(6),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Meter values/process names (bold cyan)",
        fg: Index(6),
        bg: DefaultSlot,
        bold: true,
    },
    CheckDef {
        label: "Run-state/GB values (green)",
        fg: Index(2),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Running tasks/threads (bold green)",
        fg: Index(2),
        bg: DefaultSlot,
        bold: true,
    },
    CheckDef {
        label: "High-priority text (red)",
        fg: Index(1),
        bg: DefaultSlot,
        bold: false,
    },
    CheckDef {
        label: "Error/D-state text (bold red)",
        fg: Index(1),
        bg: DefaultSlot,
        bold: true,
    },
    CheckDef {
        label: "Kernel-thread names (magenta)",
        fg: Index(5),
        bg: DefaultSlot,
        bold: false,
    },
];

const MC_CHECKS: &[CheckDef] = &[
    CheckDef {
        label: "Panel text",
        fg: Index(7),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Panel header",
        fg: Index(11),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Selection/inputs/buttons",
        fg: Index(0),
        bg: Index(6),
        bold: false,
    },
    CheckDef {
        label: "Top menu",
        fg: Index(15),
        bg: Index(6),
        bold: false,
    },
    CheckDef {
        label: "Menu hotkeys",
        fg: Index(11),
        bg: Index(6),
        bold: false,
    },
    CheckDef {
        label: "Dialog text",
        fg: Index(0),
        bg: Index(7),
        bold: false,
    },
    CheckDef {
        label: "Dialog hotkeys/title",
        fg: Index(4),
        bg: Index(7),
        bold: false,
    },
    CheckDef {
        label: "Dialog hotkey focus",
        fg: Index(4),
        bg: Index(6),
        bold: false,
    },
    CheckDef {
        label: "Unchanged input",
        fg: Index(8),
        bg: Index(6),
        bold: false,
    },
    CheckDef {
        label: "Function-key labels",
        fg: Index(15),
        bg: Index(0),
        bold: false,
    },
    CheckDef {
        label: "Directories",
        fg: Index(15),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Documents",
        fg: Index(3),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Executables",
        fg: Index(10),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Archives",
        fg: Index(13),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Images",
        fg: Index(14),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Databases/broken links",
        fg: Index(9),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Temporary files",
        fg: Index(8),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Special files",
        fg: Index(0),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Media files",
        fg: Index(2),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Source files",
        fg: Index(6),
        bg: Index(4),
        bold: false,
    },
    CheckDef {
        label: "Core dumps",
        fg: Index(1),
        bg: Index(4),
        bold: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Marginal,
    Fail,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Marginal => "marginal",
            Self::Fail => "fail",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CheckResult {
    pub label: &'static str,
    pub fg: Rgb,
    pub bg: Rgb,
    pub ratio: f64,
    pub status: Status,
}

#[derive(Clone, Debug)]
pub struct AppResult {
    pub name: &'static str,
    pub passed: usize,
    pub total: usize,
    pub checks: Vec<CheckResult>,
}

impl AppResult {
    pub fn percent(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            100.0 * self.passed as f64 / self.total as f64
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RateSelection {
    pub prompt: bool,
    pub htop: bool,
    pub mc: bool,
}

impl RateSelection {
    #[cfg(test)]
    pub const fn all() -> Self {
        Self {
            prompt: true,
            htop: true,
            mc: true,
        }
    }

    fn base_weight_total(&self) -> f64 {
        (if self.prompt { PROMPT_WEIGHT } else { 0.0 })
            + (if self.htop { HTOP_WEIGHT } else { 0.0 })
            + (if self.mc { MC_WEIGHT } else { 0.0 })
    }

    fn effective_weight(&self, selected: bool, base_weight: f64) -> f64 {
        if !selected {
            return 0.0;
        }
        let total = self.base_weight_total();
        if total == 0.0 {
            0.0
        } else {
            base_weight / total
        }
    }

    pub fn prompt_weight(&self) -> f64 {
        self.effective_weight(self.prompt, PROMPT_WEIGHT)
    }

    pub fn htop_weight(&self) -> f64 {
        self.effective_weight(self.htop, HTOP_WEIGHT)
    }

    pub fn mc_weight(&self) -> f64 {
        self.effective_weight(self.mc, MC_WEIGHT)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CvdFriendlyRating {
    PaletteContrastAaPlus,
    PaletteContrastBelowAa,
}

impl CvdFriendlyRating {
    pub fn message(self) -> &'static str {
        match self {
            Self::PaletteContrastAaPlus => {
                "Palette contrast AA+: default foreground and every supplied ANSI 0-15 on the background meet ≥ 4.5:1."
            }
            Self::PaletteContrastBelowAa => {
                "Palette contrast Below AA: at least one of default foreground or supplied ANSI 0-15 on the background is under 4.5:1."
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct RatingReport {
    pub scheme_name: String,
    pub bold_bright: bool,
    pub selection: RateSelection,
    pub cvd_friendly: CvdFriendlyRating,
    pub prompt: AppResult,
    pub htop: AppResult,
    pub mc: AppResult,
}

impl RatingReport {
    pub fn overall_percent(&self) -> f64 {
        self.selection.prompt_weight() * self.prompt.percent()
            + self.selection.htop_weight() * self.htop.percent()
            + self.selection.mc_weight() * self.mc.percent()
    }

    fn selected_apps(&self) -> Vec<&AppResult> {
        let mut apps = Vec::with_capacity(3);
        if self.selection.prompt {
            apps.push(&self.prompt);
        }
        if self.selection.htop {
            apps.push(&self.htop);
        }
        if self.selection.mc {
            apps.push(&self.mc);
        }
        apps
    }
}

fn srgb_channel_to_linear(value: u8) -> f64 {
    let channel = f64::from(value) / 255.0;
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(rgb: Rgb) -> f64 {
    0.2126 * srgb_channel_to_linear(rgb.r)
        + 0.7152 * srgb_channel_to_linear(rgb.g)
        + 0.0722 * srgb_channel_to_linear(rgb.b)
}

pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (lighter, darker) = {
        let la = relative_luminance(a);
        let lb = relative_luminance(b);
        if la >= lb {
            (la, lb)
        } else {
            (lb, la)
        }
    };
    (lighter + 0.05) / (darker + 0.05)
}

fn cvd_friendly_rating(theme: &RatingTheme) -> CvdFriendlyRating {
    let all_meet = std::iter::once(theme.foreground)
        .chain(theme.palette.iter().copied())
        .all(|foreground| contrast_ratio(foreground, theme.background) >= PASS_THRESHOLD);
    if all_meet {
        CvdFriendlyRating::PaletteContrastAaPlus
    } else {
        CvdFriendlyRating::PaletteContrastBelowAa
    }
}

fn resolve_check(theme: &RatingTheme, definition: &CheckDef) -> CheckResult {
    let fg = match definition.fg {
        Slot::Default => theme.foreground,
        Slot::Index(index) => {
            let mut effective = index;
            if definition.bold && theme.bold_bright && effective < 8 {
                effective += 8;
            }
            theme.palette[usize::from(effective)]
        }
    };
    let bg = match definition.bg {
        Slot::Default => theme.background,
        Slot::Index(index) => theme.palette[usize::from(index)],
    };
    let ratio = contrast_ratio(fg, bg);
    let status = if ratio >= PASS_THRESHOLD {
        Status::Pass
    } else if ratio >= MARGINAL_THRESHOLD {
        Status::Marginal
    } else {
        Status::Fail
    };
    CheckResult {
        label: definition.label,
        fg,
        bg,
        ratio,
        status,
    }
}

fn evaluate(name: &'static str, definitions: &[CheckDef], theme: &RatingTheme) -> AppResult {
    let checks: Vec<CheckResult> = definitions
        .iter()
        .map(|definition| resolve_check(theme, definition))
        .collect();
    let passed = checks
        .iter()
        .filter(|check| check.status == Status::Pass)
        .count();
    AppResult {
        name,
        passed,
        total: checks.len(),
        checks,
    }
}

pub fn rate_theme(theme: &RatingTheme, selection: RateSelection) -> RatingReport {
    RatingReport {
        scheme_name: theme.scheme_name.clone(),
        bold_bright: theme.bold_bright,
        selection,
        cvd_friendly: cvd_friendly_rating(theme),
        prompt: evaluate("prompt", PROMPT_CHECKS, theme),
        htop: evaluate("htop", HTOP_CHECKS, theme),
        mc: evaluate("mc", MC_CHECKS, theme),
    }
}

fn hex(rgb: Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb.r, rgb.g, rgb.b)
}

fn format_weight(weight: f64) -> String {
    let percent = weight * 100.0;
    if (percent - percent.round()).abs() < 0.05 {
        format!("{percent:.0}%")
    } else {
        format!("{percent:.1}%")
    }
}

fn weights_line(selection: &RateSelection) -> String {
    let mut parts = Vec::with_capacity(3);
    if selection.prompt {
        parts.push(format!(
            "prompt {}",
            format_weight(selection.prompt_weight())
        ));
    }
    if selection.htop {
        parts.push(format!("htop {}", format_weight(selection.htop_weight())));
    }
    if selection.mc {
        parts.push(format!("mc {}", format_weight(selection.mc_weight())));
    }
    format!("Weights: {}", parts.join(" | "))
}

pub fn render_report(report: &RatingReport) -> String {
    let mut out = String::new();
    let apps = report.selected_apps();
    out.push_str("Theme readability rating\r\n");
    out.push_str(&format!("Scheme: {}\r\n", report.scheme_name));
    out.push_str(&format!(
        "Bold handling: {}\r\n",
        if report.bold_bright {
            "base colors brighten on bold"
        } else {
            "base colors do not brighten on bold"
        }
    ));
    out.push_str(&weights_line(&report.selection));
    out.push_str("\r\n\r\n");
    out.push_str(&format!("Overall: {:.1}%\r\n", report.overall_percent()));
    for app in &apps {
        out.push_str(&format!(
            "  {:6} {:5.1}%  ({}/{} checks pass)\r\n",
            app.name,
            app.percent(),
            app.passed,
            app.total
        ));
    }
    out.push_str("\r\nCVD-friendly rate\r\n  ");
    out.push_str(report.cvd_friendly.message());
    out.push_str("\r\n");

    let mut has_below = false;
    for app in &apps {
        for check in &app.checks {
            if check.status == Status::Pass {
                continue;
            }
            if !has_below {
                out.push_str("\r\nBelow 4.5:1 (not counted as passes)\r\n");
                has_below = true;
            }
            out.push_str(&format!(
                "  [{:8}] {:6} {}: {} on {} = {:.2}:1\r\n",
                check.status.label(),
                app.name,
                check.label,
                hex(check.fg),
                hex(check.bg),
                check.ratio
            ));
        }
    }
    if !has_below {
        out.push_str("\r\nAll checked area pairs meet the 4.5:1 target.\r\n");
    }
    out.push_str("\r\nText target: 4.5:1. Marginal: 3.00-4.49:1; fail: below 3.00:1.\r\n");
    out.push_str("Reference rating for opaque text pairs; not an accessibility certification.\r\n");
    out
}

fn unavailable_message() -> String {
    [
        "Theme readability rating",
        "",
        "Could not resolve the active profile's color scheme metadata.",
        "Run inside Windows Terminal with an active profile whose scheme defines",
        "foreground, background, and all 16 ANSI colors.",
        "",
        "No rating was calculated.",
    ]
    .join("\r\n")
        + "\r\n"
}

pub fn print_rate(selection: RateSelection) -> io::Result<()> {
    let output = match theme::load_rating_theme() {
        Some(theme) => render_report(&rate_theme(&theme, selection)),
        None => unavailable_message(),
    };
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(output.as_bytes())?;
    lock.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    const OCEANIC_PALETTE: [Rgb; 16] = [
        Rgb {
            r: 0x12,
            g: 0x1C,
            b: 0x21,
        },
        Rgb {
            r: 0xE4,
            g: 0x47,
            b: 0x54,
        },
        Rgb {
            r: 0x89,
            g: 0xBD,
            b: 0x82,
        },
        Rgb {
            r: 0xF7,
            g: 0xBD,
            b: 0x51,
        },
        Rgb {
            r: 0x54,
            g: 0x86,
            b: 0xC0,
        },
        Rgb {
            r: 0xB7,
            g: 0x7E,
            b: 0xB8,
        },
        Rgb {
            r: 0x50,
            g: 0xA5,
            b: 0xA4,
        },
        Rgb {
            r: 0xFF,
            g: 0xFF,
            b: 0xFF,
        },
        Rgb {
            r: 0x52,
            g: 0x60,
            b: 0x6B,
        },
        Rgb {
            r: 0xE4,
            g: 0x47,
            b: 0x54,
        },
        Rgb {
            r: 0x89,
            g: 0xBD,
            b: 0x82,
        },
        Rgb {
            r: 0xF7,
            g: 0xBD,
            b: 0x51,
        },
        Rgb {
            r: 0x54,
            g: 0x86,
            b: 0xC0,
        },
        Rgb {
            r: 0xB7,
            g: 0x7E,
            b: 0xB8,
        },
        Rgb {
            r: 0x50,
            g: 0xA5,
            b: 0xA4,
        },
        Rgb {
            r: 0xFF,
            g: 0xFF,
            b: 0xFF,
        },
    ];

    fn oceanic(bold_bright: bool) -> RatingTheme {
        RatingTheme {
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
            palette: OCEANIC_PALETTE,
            bold_bright,
        }
    }

    fn find<'a>(app: &'a AppResult, label: &str) -> &'a CheckResult {
        app.checks
            .iter()
            .find(|check| check.label == label)
            .unwrap_or_else(|| panic!("missing check {label}"))
    }

    #[test]
    fn contrast_ratio_matches_known_luminance_extremes() {
        let white = Rgb {
            r: 255,
            g: 255,
            b: 255,
        };
        let black = Rgb { r: 0, g: 0, b: 0 };
        assert!((contrast_ratio(white, black) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(white, white) - 1.0).abs() < 1e-9);
        let bg = Rgb {
            r: 0x12,
            g: 0x1B,
            b: 0x21,
        };
        let fg = Rgb {
            r: 0xB3,
            g: 0xB8,
            b: 0xC3,
        };
        assert!((contrast_ratio(fg, bg) - 8.77).abs() < 0.01);
    }

    #[test]
    fn weights_are_prompt_40_htop_40_mc_20() {
        assert_eq!(PROMPT_WEIGHT, 0.40);
        assert_eq!(HTOP_WEIGHT, 0.40);
        assert_eq!(MC_WEIGHT, 0.20);
        assert!((PROMPT_WEIGHT + HTOP_WEIGHT + MC_WEIGHT - 1.0).abs() < 1e-12);
        assert!(PROMPT_WEIGHT + HTOP_WEIGHT >= 0.80);
    }

    #[test]
    fn prompt_checks_cover_default_and_six_accent_pairs_only() {
        assert_eq!(PROMPT_CHECKS.len(), 13);
        assert_eq!(
            PROMPT_CHECKS
                .iter()
                .filter(|check| check.fg == DefaultSlot)
                .count(),
            1
        );
        assert!(PROMPT_CHECKS.iter().all(|check| check.bg == DefaultSlot));
        for index in [1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14] {
            assert!(PROMPT_CHECKS.iter().any(|check| check.fg == Index(index)));
        }
        for excluded in [0, 7, 8, 15] {
            assert!(!PROMPT_CHECKS
                .iter()
                .any(|check| check.fg == Index(excluded)));
        }
    }

    #[test]
    fn oceanic_next_rating_identifies_expected_problem_pairs() {
        let report = rate_theme(&oceanic(true), RateSelection::all());
        let prompt_default = find(&report.prompt, "Default text");
        assert_eq!(prompt_default.status, Status::Pass);
        assert!((prompt_default.ratio - 8.77).abs() < 0.01);
        let red = find(&report.prompt, "Red accent (31)");
        assert_eq!(red.status, Status::Marginal);
        assert!((red.ratio - 4.42).abs() < 0.01);
        let htop_header = find(&report.htop, "Header (black on green)");
        assert_eq!(htop_header.status, Status::Pass);
        assert!((htop_header.ratio - 7.96).abs() < 0.01);
        let mc_panel = find(&report.mc, "Panel text");
        // mc's default "lightgray" maps to ANSI white (slot 7), not the theme's
        // default foreground. Under Oceanic-Next that is #FFFFFF on #5486C0.
        assert_eq!(mc_panel.status, Status::Marginal);
        assert!((mc_panel.ratio - 3.79).abs() < 0.01);
        let mc_menu = find(&report.mc, "Top menu");
        assert_eq!(mc_menu.status, Status::Fail);
        assert!((mc_menu.ratio - 2.89).abs() < 0.01);
        assert!(report.prompt.passed < report.prompt.total);
        assert!(report.htop.passed < report.htop.total);
        assert!(report.mc.passed < report.mc.total);
    }

    #[test]
    fn bold_base_colors_use_the_profile_intense_text_behavior() {
        let bright = oceanic(true);
        let not_bright = oceanic(false);
        let label = "Meter values/process names (bold cyan)";
        let bright_report = rate_theme(&bright, RateSelection::all());
        let not_bright_report = rate_theme(&not_bright, RateSelection::all());
        let a = find(&bright_report.htop, label);
        let b = find(&not_bright_report.htop, label);
        assert_eq!(a.fg, OCEANIC_PALETTE[14]);
        assert_eq!(b.fg, OCEANIC_PALETTE[6]);
    }

    #[test]
    fn overall_is_weighted_from_app_pass_rates_not_check_counts() {
        let report = rate_theme(&oceanic(true), RateSelection::all());
        let expected = 0.40 * report.prompt.percent()
            + 0.40 * report.htop.percent()
            + 0.20 * report.mc.percent();
        assert!((report.overall_percent() - expected).abs() < 1e-12);
        assert_eq!(report.prompt.total, 13);
        assert_eq!(report.htop.total, 11);
        assert_eq!(report.mc.total, 21);
    }

    #[test]
    fn report_lists_weighting_scores_failures_and_marginals() {
        let report = rate_theme(&oceanic(true), RateSelection::all());
        let text = render_report(&report);
        assert!(text.contains("Scheme: Oceanic-Next"));
        assert!(text.contains("Weights: prompt 40% | htop 40% | mc 20%"));
        assert!(text.contains("Overall: "));
        assert!(text.contains("\r\n  prompt "));
        assert!(text.contains("\r\n  htop   "));
        assert!(text.contains("\r\n  mc     "));
        assert!(text.contains("Below 4.5:1 (not counted as passes)"));
        assert!(text.contains("[marginal] prompt Red accent (31):"));
        assert!(text.contains("[fail    ] mc     Top menu:"));
        assert!(text.contains("[marginal] mc     Panel text:"));
        assert!(text.contains(
            "Reference rating for opaque text pairs; not an accessibility certification."
        ));
    }

    #[test]
    fn selected_areas_renormalize_remaining_weights() {
        let all = RateSelection::all();
        assert!((all.prompt_weight() - 0.40).abs() < 1e-12);
        assert!((all.htop_weight() - 0.40).abs() < 1e-12);
        assert!((all.mc_weight() - 0.20).abs() < 1e-12);
        assert_eq!(
            weights_line(&all),
            "Weights: prompt 40% | htop 40% | mc 20%"
        );

        let prompt = RateSelection {
            prompt: true,
            htop: false,
            mc: false,
        };
        assert_eq!(prompt.prompt_weight(), 1.0);
        assert_eq!(prompt.htop_weight(), 0.0);
        assert_eq!(prompt.mc_weight(), 0.0);
        assert_eq!(weights_line(&prompt), "Weights: prompt 100%");

        let prompt_htop = RateSelection {
            prompt: true,
            htop: true,
            mc: false,
        };
        assert!((prompt_htop.prompt_weight() - 0.50).abs() < 1e-12);
        assert!((prompt_htop.htop_weight() - 0.50).abs() < 1e-12);
        assert_eq!(weights_line(&prompt_htop), "Weights: prompt 50% | htop 50%");

        let prompt_mc = RateSelection {
            prompt: true,
            htop: false,
            mc: true,
        };
        assert!((prompt_mc.prompt_weight() - 2.0 / 3.0).abs() < 1e-12);
        assert!((prompt_mc.mc_weight() - 1.0 / 3.0).abs() < 1e-12);
        assert_eq!(weights_line(&prompt_mc), "Weights: prompt 66.7% | mc 33.3%");

        let htop_mc = RateSelection {
            prompt: false,
            htop: true,
            mc: true,
        };
        assert!((htop_mc.htop_weight() - 2.0 / 3.0).abs() < 1e-12);
        assert!((htop_mc.mc_weight() - 1.0 / 3.0).abs() < 1e-12);
        assert_eq!(weights_line(&htop_mc), "Weights: htop 66.7% | mc 33.3%");

        for (selection, expected) in [
            (
                RateSelection {
                    prompt: false,
                    htop: true,
                    mc: false,
                },
                "Weights: htop 100%",
            ),
            (
                RateSelection {
                    prompt: false,
                    htop: false,
                    mc: true,
                },
                "Weights: mc 100%",
            ),
        ] {
            assert_eq!(weights_line(&selection), expected);
        }
    }

    #[test]
    fn subset_report_uses_selected_weighting_and_omits_skipped_areas() {
        let theme = oceanic(true);

        let prompt_only = rate_theme(
            &theme,
            RateSelection {
                prompt: true,
                htop: false,
                mc: false,
            },
        );
        assert!((prompt_only.overall_percent() - prompt_only.prompt.percent()).abs() < 1e-12);
        let text = render_report(&prompt_only);
        assert!(text.contains("Weights: prompt 100%"));
        assert!(text
            .lines()
            .any(|line| line.trim_start().starts_with("prompt ")));
        assert!(!text
            .lines()
            .any(|line| line.trim_start().starts_with("htop ")));
        assert!(!text
            .lines()
            .any(|line| line.trim_start().starts_with("mc ")));
        assert!(!text.lines().any(|line| line.contains("] htop ")));
        assert!(!text.lines().any(|line| line.contains("] mc ")));

        let prompt_htop = rate_theme(
            &theme,
            RateSelection {
                prompt: true,
                htop: true,
                mc: false,
            },
        );
        let expected = 0.50 * prompt_htop.prompt.percent() + 0.50 * prompt_htop.htop.percent();
        assert!((prompt_htop.overall_percent() - expected).abs() < 1e-12);
        let text = render_report(&prompt_htop);
        assert!(text.contains("Weights: prompt 50% | htop 50%"));
        assert!(text
            .lines()
            .any(|line| line.trim_start().starts_with("prompt ")));
        assert!(text
            .lines()
            .any(|line| line.trim_start().starts_with("htop ")));
        assert!(!text
            .lines()
            .any(|line| line.trim_start().starts_with("mc ")));
        assert!(text.lines().any(|line| line.contains("] htop ")));
        assert!(!text.lines().any(|line| line.contains("] mc ")));
    }

    #[test]
    fn cvd_friendly_rating_requires_foreground_and_all_sixteen_palette_slots() {
        let white = Rgb {
            r: 255,
            g: 255,
            b: 255,
        };
        let mut all_white = oceanic(true);
        all_white.foreground = white;
        all_white.palette = [white; 16];
        assert_eq!(
            rate_theme(&all_white, RateSelection::all()).cvd_friendly,
            CvdFriendlyRating::PaletteContrastAaPlus
        );
        assert_eq!(
            rate_theme(&oceanic(true), RateSelection::all()).cvd_friendly,
            CvdFriendlyRating::PaletteContrastBelowAa
        );

        let mut low_palette_slot = all_white.clone();
        low_palette_slot.palette[8] = low_palette_slot.background;
        assert_eq!(
            rate_theme(&low_palette_slot, RateSelection::all()).cvd_friendly,
            CvdFriendlyRating::PaletteContrastBelowAa
        );

        let mut low_default_foreground = all_white;
        low_default_foreground.foreground = low_default_foreground.background;
        assert_eq!(
            rate_theme(&low_default_foreground, RateSelection::all()).cvd_friendly,
            CvdFriendlyRating::PaletteContrastBelowAa
        );
    }

    #[test]
    fn report_prints_cvd_friendly_verdict_for_all_and_subset_reports() {
        let white = Rgb {
            r: 255,
            g: 255,
            b: 255,
        };
        let mut all_white = oceanic(true);
        all_white.foreground = white;
        all_white.palette = [white; 16];
        let pass_text = render_report(&rate_theme(&all_white, RateSelection::all()));
        assert!(pass_text.contains(
            "\r\nCVD-friendly rate\r\n  Palette contrast AA+: default foreground and every supplied ANSI 0-15 on the background meet ≥ 4.5:1.\r\n"
        ));
        assert!(!pass_text.contains("Palette contrast Below AA:"));

        let fail_text = render_report(&rate_theme(&oceanic(true), RateSelection::all()));
        assert!(fail_text.contains(
            "\r\nCVD-friendly rate\r\n  Palette contrast Below AA: at least one of default foreground or supplied ANSI 0-15 on the background is under 4.5:1.\r\n"
        ));
        assert!(!fail_text.contains("Palette contrast AA+:"));

        let prompt_only = rate_theme(
            &oceanic(true),
            RateSelection {
                prompt: true,
                htop: false,
                mc: false,
            },
        );
        let subset_text = render_report(&prompt_only);
        assert!(subset_text.contains("CVD-friendly rate"));
        assert!(subset_text.contains(
            "Palette contrast Below AA: at least one of default foreground or supplied ANSI 0-15 on the background is under 4.5:1."
        ));
    }

    #[test]
    fn unavailable_message_is_explicit_and_has_no_fake_score() {
        let message = unavailable_message();
        assert!(message.contains("Could not resolve the active profile's color scheme metadata."));
        assert!(message.contains("No rating was calculated."));
        assert!(!message.contains("Overall:"));
    }
}
