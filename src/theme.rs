//! Read-only lookup of the active Windows Terminal profile's color metadata.
//!
//! The palette, htop, and mc views remain live ANSI-index renderers. The
//! `styles` card and the `table` header legend need values that a terminal
//! color scheme does not expose to an ordinary program: foreground, background,
//! selectionBackground, and cursorColor. Windows Terminal supplies the active
//! profile GUID as `WT_PROFILE_ID`; this module reads the matching scheme from
//! settings.json (plus any scheme fragments) purely to obtain those values.
//!
//! This is a best-effort read. If the environment variables, settings file,
//! profile, or scheme cannot be resolved, callers fall back to live ANSI
//! samples. Nothing is ever written to Windows Terminal's configuration.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub fn from_hex(value: &str) -> Option<Self> {
        let hex = value.trim();
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let r = u8::from_str_radix(hex.get(0..2)?, 16).ok()?;
        let g = u8::from_str_radix(hex.get(2..4)?, 16).ok()?;
        let b = u8::from_str_radix(hex.get(4..6)?, 16).ok()?;
        Some(Self { r, g, b })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeMeta {
    pub scheme_name: String,
    pub foreground: Rgb,
    pub background: Rgb,
    pub selection_background: Rgb,
    pub cursor_color: Rgb,
}

/// Full scheme data needed by the contrast rating. Unlike `ThemeMeta`, this
/// does not require selectionBackground/cursorColor, so built-in themes with
/// only a foreground, background, and 16-color palette can be rated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RatingTheme {
    pub scheme_name: String,
    pub foreground: Rgb,
    pub background: Rgb,
    pub palette: [Rgb; 16],
    /// True when the active profile's `intenseTextStyle` brightens base colors
    /// on SGR bold (`"bright"` or `"all"`; also the Windows Terminal default).
    pub bold_bright: bool,
}

const PALETTE_KEYS: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "purple",
    "cyan",
    "white",
    "brightBlack",
    "brightRed",
    "brightGreen",
    "brightYellow",
    "brightBlue",
    "brightPurple",
    "brightCyan",
    "brightWhite",
];

/// Resolve the active profile's scheme when running inside Windows Terminal.
/// Returns `None` outside Windows Terminal or when the scheme cannot be found
/// with the required metadata.
pub fn load_active_theme() -> Option<ThemeMeta> {
    load_with(resolve_theme)
}

/// Resolve the active scheme for the readability rating, including built-in
/// Windows Terminal schemes when no inline/fragment definition matches.
pub fn load_rating_theme() -> Option<RatingTheme> {
    load_with(resolve_rating_theme)
}

/// Resolve only the active scheme name. Unlike `ThemeMeta` and `RatingTheme`,
/// this works even when the scheme does not define all colors, so the live
/// palette views can label whatever scheme they can identify.
pub fn load_scheme_name() -> Option<String> {
    load_with(resolve_scheme_name)
}

fn load_with<T>(resolve: fn(&[Json], Option<&str>) -> Option<T>) -> Option<T> {
    let inside_terminal =
        env::var_os("WT_SESSION").is_some() || env::var_os("WT_PROFILE_ID").is_some();
    if !inside_terminal {
        return None;
    }

    let profile_id = env::var("WT_PROFILE_ID")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let local_app_data = PathBuf::from(env::var_os("LOCALAPPDATA")?);

    for settings_path in settings_candidates(&local_app_data) {
        let Ok(text) = fs::read_to_string(&settings_path) else {
            continue;
        };
        let Ok(settings) = parse_jsonc(&text) else {
            continue;
        };
        let mut documents = vec![settings];
        documents.extend(read_fragments(&settings_path));
        if let Some(value) = resolve(&documents, profile_id.as_deref()) {
            return Some(value);
        }
    }
    None
}

fn settings_candidates(local_app_data: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    for package in [
        "Microsoft.WindowsTerminal_8wekyb3d8bbwe",
        "Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe",
    ] {
        candidates.push(
            local_app_data
                .join("Packages")
                .join(package)
                .join("LocalState")
                .join("settings.json"),
        );
    }
    for directory in ["Windows Terminal", "Windows Terminal Preview"] {
        let root = local_app_data.join("Microsoft").join(directory);
        candidates.push(root.join("settings.json"));
        candidates.push(root.join("LocalState").join("settings.json"));
    }
    candidates
}

fn read_fragments(settings_path: &Path) -> Vec<Json> {
    let Some(parent) = settings_path.parent() else {
        return Vec::new();
    };
    let mut files = Vec::new();
    collect_json_files(&parent.join("Fragments"), &mut files, 4);
    files.sort();
    files
        .into_iter()
        .filter_map(|path| fs::read_to_string(path).ok())
        .filter_map(|text| parse_jsonc(&text).ok())
        .collect()
}

fn collect_json_files(directory: &Path, out: &mut Vec<PathBuf>, depth: u8) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_json_files(&path, out, depth - 1);
        } else if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        {
            out.push(path);
        }
    }
}

fn guid_eq(left: &str, right: &str) -> bool {
    fn trim(value: &str) -> &str {
        value.trim().trim_matches(|ch| ch == '{' || ch == '}')
    }
    trim(left).eq_ignore_ascii_case(trim(right))
}

fn profile_parts(settings: &Json) -> (Option<&Json>, Vec<&Json>) {
    let Some(profiles) = settings.get("profiles") else {
        return (None, Vec::new());
    };
    match profiles {
        Json::Array(list) => (None, list.iter().collect()),
        Json::Object(_) => {
            let defaults = profiles.get("defaults");
            let list = profiles
                .get("list")
                .and_then(Json::as_array)
                .map(|list| list.iter().collect())
                .unwrap_or_default();
            (defaults, list)
        }
        _ => (None, Vec::new()),
    }
}

fn find_profile<'a>(profiles: &[&'a Json], guid: &str) -> Option<&'a Json> {
    profiles.iter().copied().find(|profile| {
        profile
            .get("guid")
            .and_then(Json::as_str)
            .is_some_and(|candidate| guid_eq(candidate, guid))
    })
}

fn lookup_scheme(documents: &[Json], name: &str) -> Option<Json> {
    for document in documents {
        let Some(schemes) = document.get("schemes").and_then(Json::as_array) else {
            continue;
        };
        for scheme in schemes {
            if scheme
                .get("name")
                .and_then(Json::as_str)
                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(name))
            {
                return Some(scheme.clone());
            }
        }
    }
    builtin_scheme(name)
}

fn builtin_scheme(name: &str) -> Option<Json> {
    static BUILTINS: OnceLock<Vec<Json>> = OnceLock::new();
    let schemes = BUILTINS.get_or_init(|| {
        parse_jsonc(include_str!("builtin_schemes.json"))
            .ok()
            .and_then(|document| document.as_array().map(<[Json]>::to_vec))
            .unwrap_or_default()
    });
    schemes.iter().find_map(|scheme| {
        scheme
            .get("name")
            .and_then(Json::as_str)
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(name))
            .then(|| scheme.clone())
    })
}

fn theme_from_scheme(scheme: &Json) -> Option<ThemeMeta> {
    let scheme_name = scheme.get("name")?.as_str()?.to_owned();
    let foreground = scheme
        .get("foreground")
        .and_then(Json::as_str)
        .and_then(Rgb::from_hex)?;
    let background = scheme
        .get("background")
        .and_then(Json::as_str)
        .and_then(Rgb::from_hex)?;
    // The style/legend samples need a theme background and explicit selection
    // background. cursorColor defaults to foreground; missing required fields
    // fall back instead of inventing terminal chrome.
    let selection_background = scheme
        .get("selectionBackground")
        .and_then(Json::as_str)
        .and_then(Rgb::from_hex)?;
    let cursor_color = scheme
        .get("cursorColor")
        .and_then(Json::as_str)
        .and_then(Rgb::from_hex)
        .unwrap_or(foreground);
    Some(ThemeMeta {
        scheme_name,
        foreground,
        background,
        selection_background,
        cursor_color,
    })
}

/// Locate the active profile, its defaults, and the matching scheme definition.
/// `documents[0]` is the main settings file; further documents are fragments
/// that may contain schemes. `profile_id` is normally `WT_PROFILE_ID`; when
/// omitted, `defaultProfile` is used. Profile-level `colorScheme` inherits
/// `profiles.defaults.colorScheme`.
fn locate_scheme<'a>(
    documents: &'a [Json],
    profile_id: Option<&str>,
) -> Option<(Option<&'a Json>, Option<&'a Json>, Json)> {
    let settings = documents.first()?;
    let (defaults, profiles) = profile_parts(settings);

    let profile = match profile_id {
        Some(id) => {
            let profile = find_profile(&profiles, id)?;
            Some(profile)
        }
        None => settings
            .get("defaultProfile")
            .and_then(Json::as_str)
            .and_then(|id| find_profile(&profiles, id)),
    };

    let scheme_name = profile
        .and_then(|profile| profile.get("colorScheme"))
        .and_then(Json::as_str)
        .or_else(|| {
            defaults
                .and_then(|defaults| defaults.get("colorScheme"))
                .and_then(Json::as_str)
        })?;
    let scheme = lookup_scheme(documents, scheme_name)?;
    Some((profile, defaults, scheme))
}

fn resolve_theme(documents: &[Json], profile_id: Option<&str>) -> Option<ThemeMeta> {
    let (_, _, scheme) = locate_scheme(documents, profile_id)?;
    theme_from_scheme(&scheme)
}

fn resolve_scheme_name(documents: &[Json], profile_id: Option<&str>) -> Option<String> {
    let (_, _, scheme) = locate_scheme(documents, profile_id)?;
    scheme.get("name").and_then(Json::as_str).map(str::to_owned)
}

fn rating_theme_from_scheme(scheme: &Json, bold_bright: bool) -> Option<RatingTheme> {
    let scheme_name = scheme.get("name")?.as_str()?.to_owned();
    let foreground = scheme
        .get("foreground")
        .and_then(Json::as_str)
        .and_then(Rgb::from_hex)?;
    let background = scheme
        .get("background")
        .and_then(Json::as_str)
        .and_then(Rgb::from_hex)?;
    let mut palette = [Rgb { r: 0, g: 0, b: 0 }; 16];
    for (index, key) in PALETTE_KEYS.iter().enumerate() {
        palette[index] = scheme
            .get(key)
            .and_then(Json::as_str)
            .and_then(Rgb::from_hex)?;
    }
    Some(RatingTheme {
        scheme_name,
        foreground,
        background,
        palette,
        bold_bright,
    })
}

fn intense_brightens(profile: Option<&Json>, defaults: Option<&Json>) -> bool {
    let value = profile
        .and_then(|profile| profile.get("intenseTextStyle"))
        .and_then(Json::as_str)
        .or_else(|| {
            defaults
                .and_then(|defaults| defaults.get("intenseTextStyle"))
                .and_then(Json::as_str)
        })
        .unwrap_or("bright")
        .to_ascii_lowercase();
    matches!(value.as_str(), "bright" | "all")
}

fn resolve_rating_theme(documents: &[Json], profile_id: Option<&str>) -> Option<RatingTheme> {
    let (profile, defaults, scheme) = locate_scheme(documents, profile_id)?;
    let bold_bright = intense_brightens(profile, defaults);
    rating_theme_from_scheme(&scheme, bold_bright)
}

fn parse_hex4(parser: &mut Parser<'_>) -> Result<u16, String> {
    let slice = parser
        .bytes
        .get(parser.pos..parser.pos + 4)
        .ok_or_else(|| "incomplete \\u escape".to_owned())?;
    let text = std::str::from_utf8(slice).map_err(|_| "invalid \\u escape".to_owned())?;
    let value = u16::from_str_radix(text, 16).map_err(|_| "invalid \\u escape".to_owned())?;
    parser.pos += 4;
    Ok(value)
}

fn parse_jsonc(text: &str) -> Result<Json, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut parser = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let value = parser.parse_value()?;
    parser.skip_ws()?;
    if parser.pos != parser.bytes.len() {
        return Err(format!("trailing data at byte {}", parser.pos));
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) -> Result<(), String> {
        loop {
            while matches!(self.peek(), Some(byte) if byte.is_ascii_whitespace()) {
                self.pos += 1;
            }
            if self.peek() == Some(b'/') && self.bytes.get(self.pos + 1) == Some(&b'/') {
                self.pos += 2;
                while let Some(byte) = self.peek() {
                    if byte == b'\n' || byte == b'\r' {
                        break;
                    }
                    self.pos += 1;
                }
                continue;
            }
            if self.peek() == Some(b'/') && self.bytes.get(self.pos + 1) == Some(&b'*') {
                self.pos += 2;
                let mut closed = false;
                while self.pos + 1 < self.bytes.len() {
                    if self.bytes[self.pos] == b'*' && self.bytes[self.pos + 1] == b'/' {
                        self.pos += 2;
                        closed = true;
                        break;
                    }
                    self.pos += 1;
                }
                if !closed {
                    return Err("unterminated block comment".to_owned());
                }
                continue;
            }
            return Ok(());
        }
    }

    fn parse_value(&mut self) -> Result<Json, String> {
        self.skip_ws()?;
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => Ok(Json::String(self.parse_string()?)),
            Some(b't') => {
                self.expect_literal("true")?;
                Ok(Json::Other)
            }
            Some(b'f') => {
                self.expect_literal("false")?;
                Ok(Json::Other)
            }
            Some(b'n') => {
                self.expect_literal("null")?;
                Ok(Json::Other)
            }
            Some(b'-') | Some(b'0'..=b'9') => {
                self.parse_number()?;
                Ok(Json::Other)
            }
            Some(byte) => Err(format!(
                "unexpected character '{}' at byte {}",
                char::from(byte),
                self.pos
            )),
            None => Err("unexpected end of JSON".to_owned()),
        }
    }

    fn expect_literal(&mut self, literal: &str) -> Result<(), String> {
        let end = self.pos + literal.len();
        if self.bytes.get(self.pos..end) == Some(literal.as_bytes()) {
            self.pos = end;
            Ok(())
        } else {
            Err(format!("expected '{literal}' at byte {}", self.pos))
        }
    }

    fn parse_number(&mut self) -> Result<(), String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if self.pos == start {
            Err(format!("invalid number at byte {start}"))
        } else {
            Ok(())
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(format!("expected string at byte {}", self.pos));
        }
        self.pos += 1;
        let mut out = String::new();
        loop {
            match self.peek() {
                Some(b'"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    let escape = self
                        .peek()
                        .ok_or_else(|| "unterminated string escape".to_owned())?;
                    self.pos += 1;
                    match escape {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let first = parse_hex4(self)?;
                            let scalar = if (0xD800..=0xDBFF).contains(&first) {
                                if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                    return Err("missing low surrogate".to_owned());
                                }
                                self.pos += 2;
                                let second = parse_hex4(self)?;
                                if !(0xDC00..=0xDFFF).contains(&second) {
                                    return Err("invalid low surrogate".to_owned());
                                }
                                0x1_0000
                                    + ((u32::from(first) - 0xD800) << 10)
                                    + (u32::from(second) - 0xDC00)
                            } else {
                                u32::from(first)
                            };
                            out.push(char::from_u32(scalar).unwrap_or('\u{fffd}'));
                        }
                        other => {
                            return Err(format!("invalid string escape '\\{}'", char::from(other)))
                        }
                    }
                }
                Some(0x00..=0x1f) => return Err("control character in string".to_owned()),
                Some(_) => {
                    let remaining = std::str::from_utf8(&self.bytes[self.pos..])
                        .map_err(|_| "invalid UTF-8 in JSON string".to_owned())?;
                    let ch = remaining
                        .chars()
                        .next()
                        .ok_or_else(|| "unterminated string".to_owned())?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
                None => return Err("unterminated string".to_owned()),
            }
        }
    }

    fn parse_array(&mut self) -> Result<Json, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        loop {
            self.skip_ws()?;
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(Json::Array(items));
            }
            items.push(self.parse_value()?);
            self.skip_ws()?;
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                    self.skip_ws()?;
                    if self.peek() == Some(b']') {
                        self.pos += 1;
                        return Ok(Json::Array(items));
                    }
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Array(items));
                }
                _ => return Err(format!("expected ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, String> {
        self.pos += 1; // '{'
        let mut entries = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Object(entries));
                }
                Some(b'"') => {}
                _ => return Err(format!("expected object key at byte {}", self.pos)),
            }
            let key = self.parse_string()?;
            self.skip_ws()?;
            if self.peek() != Some(b':') {
                return Err(format!("expected ':' at byte {}", self.pos));
            }
            self.pos += 1;
            let value = self.parse_value()?;
            entries.push((key, value));
            self.skip_ws()?;
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                    self.skip_ws()?;
                    if self.peek() == Some(b'}') {
                        self.pos += 1;
                        return Ok(Json::Object(entries));
                    }
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Object(entries));
                }
                _ => return Err(format!("expected ',' or '}}' at byte {}", self.pos)),
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Json {
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
    Other,
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Self::Object(entries) => entries
                .iter()
                .rev()
                .find(|(name, _)| name.eq_ignore_ascii_case(key))
                .map(|(_, value)| value),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[Json]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_settings() -> Json {
        parse_jsonc(
            r##"{
                // Windows Terminal settings are JSONC.
                "defaultProfile": "{00000000-0000-0000-0000-000000000001}",
                "profiles": {
                    "defaults": { "colorScheme": "Fallback", },
                    "list": [
                        {
                            "guid": "{00000000-0000-0000-0000-000000000001}",
                            "name": "Default",
                            "colorScheme": "Fallback",
                        },
                        {
                            "guid": "{00000000-0000-0000-0000-000000000002}",
                            "name": "PowerShell",
                            "colorScheme": "Oceanic-Next",
                        },
                        {
                            "guid": "{00000000-0000-0000-0000-000000000003}",
                            "name": "Inherited",
                        },
                    ],
                },
                "schemes": [
                    {
                        "name": "Fallback",
                        "foreground": "#AAAAAA",
                        "background": "#000000",
                        "selectionBackground": "#333333",
                        "cursorColor": "#CCCCCC",
                    },
                    {
                        "name": "Oceanic-Next",
                        "foreground": "#B3B8C3",
                        "background": "#121B21",
                        "selectionBackground": "#3E4953",
                        "cursorColor": "#B3B8C3",
                    },
                ],
            }"##,
        )
        .expect("valid sample settings")
    }

    #[test]
    fn rgb_hex_parsing_is_strict_and_accepts_hash_or_no_hash() {
        assert_eq!(
            Rgb::from_hex("#B3B8C3"),
            Some(Rgb {
                r: 0xB3,
                g: 0xB8,
                b: 0xC3
            })
        );
        assert_eq!(
            Rgb::from_hex("3e4953"),
            Some(Rgb {
                r: 0x3e,
                g: 0x49,
                b: 0x53
            })
        );
        for invalid in ["", "#123", "#GGGGGG", "#1234567", "red"] {
            assert_eq!(Rgb::from_hex(invalid), None, "unexpected parse: {invalid}");
        }
    }

    #[test]
    fn jsonc_parser_handles_comments_trailing_commas_and_escapes() {
        let doc = parse_jsonc(
            "\u{feff}{\n // line comment\n \"a\": \"x\\u0020y\", /* block */\n \"quote\": \"\\\"\\\\\\/\\b\\f\\n\\r\\t\",\n \"array\": [1, true, null, \"v\",],\n \"emoji\": \"\\ud83d\\ude00\",\n}",
        )
        .expect("valid JSONC");
        assert_eq!(doc.get("a").and_then(Json::as_str), Some("x y"));
        assert_eq!(
            doc.get("quote").and_then(Json::as_str),
            Some("\"\\/\u{0008}\u{000c}\n\r\t")
        );
        assert_eq!(doc.get("emoji").and_then(Json::as_str), Some("😀"));
        assert_eq!(
            doc.get("array").and_then(Json::as_array).map(<[Json]>::len),
            Some(4)
        );
    }

    #[test]
    fn jsonc_parser_rejects_incomplete_or_trailing_content() {
        for invalid in [
            "",
            "{\"a\": 1",
            "{\"a\": }",
            "[1,,2]",
            "{\"a\": 1} trailing",
            "/* never closed",
            "\"bad escape \\q\"",
        ] {
            assert!(
                parse_jsonc(invalid).is_err(),
                "unexpectedly parsed {invalid:?}"
            );
        }
    }

    #[test]
    fn active_profile_guid_selects_its_scheme_and_metadata() {
        let docs = [sample_settings()];
        let theme = resolve_theme(&docs, Some("{00000000-0000-0000-0000-000000000002}"))
            .expect("Oceanic-Next scheme");
        assert_eq!(theme.scheme_name, "Oceanic-Next");
        assert_eq!(
            theme.foreground,
            Rgb {
                r: 0xB3,
                g: 0xB8,
                b: 0xC3
            }
        );
        assert_eq!(
            theme.selection_background,
            Rgb {
                r: 0x3E,
                g: 0x49,
                b: 0x53
            }
        );
        assert_eq!(theme.cursor_color, theme.foreground);
    }

    #[test]
    fn profile_id_is_case_insensitive_and_braces_are_optional() {
        let docs = [sample_settings()];
        let upper = resolve_theme(&docs, Some("00000000-0000-0000-0000-000000000002"))
            .expect("profile lookup ignores brace/case differences");
        assert_eq!(upper.scheme_name, "Oceanic-Next");
        let brace_only =
            resolve_theme(&docs, Some("{00000000-0000-0000-0000-000000000001}")).unwrap();
        assert_eq!(brace_only.scheme_name, "Fallback");
    }

    #[test]
    fn profiles_inherit_color_scheme_from_defaults() {
        let docs = [sample_settings()];
        let inherited = resolve_theme(&docs, Some("{00000000-0000-0000-0000-000000000003}"))
            .expect("inherited scheme");
        assert_eq!(inherited.scheme_name, "Fallback");
    }

    #[test]
    fn missing_profile_id_uses_default_profile() {
        let docs = [sample_settings()];
        let theme = resolve_theme(&docs, None).expect("default profile scheme");
        assert_eq!(theme.scheme_name, "Fallback");
    }

    #[test]
    fn unknown_profile_does_not_guess_a_different_scheme() {
        let docs = [sample_settings()];
        assert_eq!(
            resolve_theme(&docs, Some("{FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF}")),
            None
        );
    }

    #[test]
    fn scheme_can_come_from_a_fragment_document() {
        let main = parse_jsonc(
            r##"{
                "profiles": {
                    "list": [
                        { "guid": "{p}", "colorScheme": "Fragment Theme" }
                    ]
                },
                "schemes": []
            }"##,
        )
        .unwrap();
        let fragment = parse_jsonc(
            r##"{
                "schemes": [
                    {
                        "name": "Fragment Theme",
                        "foreground": "#010203",
                        "background": "#000000",
                        "selectionBackground": "#040506",
                        "cursorColor": "#070809"
                    }
                ]
            }"##,
        )
        .unwrap();
        let theme = resolve_theme(&[main, fragment], Some("{p}")).expect("fragment scheme");
        assert_eq!(theme.scheme_name, "Fragment Theme");
        assert_eq!(theme.foreground, Rgb { r: 1, g: 2, b: 3 });
        assert_eq!(theme.selection_background, Rgb { r: 4, g: 5, b: 6 });
        assert_eq!(theme.cursor_color, Rgb { r: 7, g: 8, b: 9 });
    }

    #[test]
    fn absent_selection_background_causes_fallback_instead_of_inventing_one() {
        let settings = parse_jsonc(
            r##"{
                "profiles": {
                    "list": [ { "guid": "{p}", "colorScheme": "Partial" } ]
                },
                "schemes": [
                    {
                        "name": "Partial",
                        "foreground": "#FFFFFF",
                        "background": "#000000"
                    }
                ]
            }"##,
        )
        .unwrap();
        assert_eq!(resolve_theme(&[settings], Some("{p}")), None);
    }

    #[test]
    fn absent_background_causes_fallback_but_name_still_resolves() {
        let settings = parse_jsonc(
            r##"{
                "profiles": {
                    "list": [ { "guid": "{p}", "colorScheme": "No Background" } ]
                },
                "schemes": [
                    {
                        "name": "No Background",
                        "foreground": "#FFFFFF",
                        "selectionBackground": "#123456"
                    }
                ]
            }"##,
        )
        .unwrap();
        assert_eq!(
            resolve_scheme_name(&[settings.clone()], Some("{p}")),
            Some("No Background".to_owned())
        );
        assert!(resolve_theme(&[settings.clone()], Some("{p}")).is_none());
        assert!(resolve_rating_theme(&[settings], Some("{p}")).is_none());
    }

    #[test]
    fn cursor_color_defaults_to_foreground_when_omitted() {
        let settings = parse_jsonc(
            r##"{
                "profiles": {
                    "list": [ { "guid": "{p}", "colorScheme": "No Cursor" } ]
                },
                "schemes": [
                    {
                        "name": "No Cursor",
                        "foreground": "#FFFFFF",
                        "background": "#000000",
                        "selectionBackground": "#123456"
                    }
                ]
            }"##,
        )
        .unwrap();
        let theme = resolve_theme(&[settings], Some("{p}")).unwrap();
        assert_eq!(theme.cursor_color, theme.foreground);
        assert_eq!(
            theme.cursor_color,
            Rgb {
                r: 255,
                g: 255,
                b: 255
            }
        );
    }

    #[test]
    fn legacy_profile_arrays_are_supported() {
        let settings = parse_jsonc(
            r##"{
                "profiles": [
                    { "guid": "{p}", "colorScheme": "Legacy" }
                ],
                "schemes": [
                    {
                        "name": "Legacy",
                        "foreground": "#AAAAAA",
                        "background": "#000000",
                        "selectionBackground": "#222222"
                    }
                ]
            }"##,
        )
        .unwrap();
        let theme = resolve_theme(&[settings], Some("{p}")).unwrap();
        assert_eq!(theme.scheme_name, "Legacy");
    }

    #[test]
    fn every_builtin_scheme_has_a_complete_rating_palette() {
        let names = [
            "Dimidium",
            "Ottosson",
            "Campbell",
            "Campbell Powershell",
            "Vintage",
            "One Half Dark",
            "One Half Light",
            "Solarized Dark",
            "Solarized Light",
            "Tango Dark",
            "Tango Light",
            "Dark+",
            "VSCode Dark Modern",
            "VSCode Light Modern",
            "CGA",
            "IBM 5153",
        ];
        for name in names {
            let scheme = lookup_scheme(&[], name).unwrap_or_else(|| panic!("missing {name}"));
            let theme = rating_theme_from_scheme(&scheme, true)
                .unwrap_or_else(|| panic!("incomplete builtin {name}"));
            assert_eq!(theme.scheme_name, name);
        }
    }

    #[test]
    fn builtin_campbell_is_used_when_not_present_in_settings() {
        let settings = parse_jsonc(
            r##"{
                "profiles": {
                    "list": [
                        { "guid": "{p}", "colorScheme": "Campbell" }
                    ]
                },
                "schemes": []
            }"##,
        )
        .unwrap();
        let theme = resolve_rating_theme(&[settings], Some("{p}")).expect("builtin Campbell");
        assert_eq!(theme.scheme_name, "Campbell");
        assert_eq!(
            theme.background,
            Rgb {
                r: 0x0C,
                g: 0x0C,
                b: 0x0C
            }
        );
        assert_eq!(
            theme.foreground,
            Rgb {
                r: 0xCC,
                g: 0xCC,
                b: 0xCC
            }
        );
        assert_eq!(
            theme.palette[1],
            Rgb {
                r: 0xC5,
                g: 0x0F,
                b: 0x1F
            }
        );
        assert_eq!(
            theme.palette[15],
            Rgb {
                r: 0xF2,
                g: 0xF2,
                b: 0xF2
            }
        );
        // Windows Terminal's default when the profile has no intenseTextStyle.
        assert!(theme.bold_bright);
    }

    #[test]
    fn profile_bold_brightening_follows_intense_text_style_and_defaults() {
        let base = |profile_extra: &str, defaults_extra: &str| {
            parse_jsonc(&format!(
                r##"{{
                    "profiles": {{
                        "defaults": {{ {defaults_extra} }},
                        "list": [ {{ "guid": "{{p}}", "colorScheme": "Campbell", {profile_extra} }} ]
                    }},
                    "schemes": []
                }}"##
            ))
            .unwrap()
        };

        let theme =
            resolve_rating_theme(&[base("", r#""intenseTextStyle":"none""#)], Some("{p}")).unwrap();
        assert!(!theme.bold_bright);
        let theme = resolve_rating_theme(
            &[base(
                r#""intenseTextStyle":"all""#,
                r#""intenseTextStyle":"none""#,
            )],
            Some("{p}"),
        )
        .unwrap();
        assert!(theme.bold_bright);
        let theme =
            resolve_rating_theme(&[base(r#""intenseTextStyle":"bold""#, "")], Some("{p}")).unwrap();
        assert!(!theme.bold_bright);
        let theme =
            resolve_rating_theme(&[base(r#""intenseTextStyle":"bright""#, "")], Some("{p}"))
                .unwrap();
        assert!(theme.bold_bright);
    }

    #[test]
    fn scheme_name_resolves_without_complete_color_metadata() {
        let settings = parse_jsonc(
            r##"{
                "profiles": {
                    "list": [ { "guid": "{p}", "colorScheme": "Name Only" } ]
                },
                "schemes": [ { "name": "Name Only" } ]
            }"##,
        )
        .unwrap();
        assert_eq!(
            resolve_scheme_name(&[settings.clone()], Some("{p}")),
            Some("Name Only".to_owned())
        );
        assert!(resolve_theme(&[settings.clone()], Some("{p}")).is_none());
        assert!(resolve_rating_theme(&[settings], Some("{p}")).is_none());
    }

    #[test]
    fn scheme_name_uses_default_profile_and_builtin_fallback() {
        let settings = parse_jsonc(
            r##"{
                "defaultProfile": "{p}",
                "profiles": {
                    "defaults": { "colorScheme": "Campbell" },
                    "list": [ { "guid": "{p}" } ]
                },
                "schemes": []
            }"##,
        )
        .unwrap();
        assert_eq!(
            resolve_scheme_name(&[settings], None),
            Some("Campbell".to_owned())
        );
    }
}
