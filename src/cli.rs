use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorDepth {
    Colors16,
    Colors256,
}

impl ColorDepth {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Colors16 => "16 colors",
            Self::Colors256 => "256 colors",
        }
    }

    pub const fn other(self) -> Self {
        match self {
            Self::Colors16 => Self::Colors256,
            Self::Colors256 => Self::Colors16,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenKind {
    Htop,
    Mc,
}

impl ScreenKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Htop => "htop-like",
            Self::Mc => "mc-like",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Palette,
    Styles,
    Screen { kind: ScreenKind, depth: ColorDepth },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliError(pub String);

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CliError {}

pub const USAGE: &str = "\
Usage:
  show-colors.exe -c                  Show the active terminal palette
  show-colors.exe styles              Show the compact theme/style card
  show-colors.exe htop [options]      Open the htop-like color view
  show-colors.exe mc [options]        Open the Midnight Commander-like color view

Options:
  --colors <16|256>                   Color depth for htop/mc (default: 16)
  -h, --help                          Show help
  -V, --version                       Show version

In htop/mc: c toggles depth, d toggles the dialog, q or F10 quits.";

pub fn help() -> String {
    format!(
        "show-colors {}\n\
         Live palette test screens for the active Windows Terminal color scheme.\n\n\
         {USAGE}\n\n\
         -c prints live ANSI palette cards. styles prints live palette swatches and\n\
         style samples; it reads the active profile's scheme metadata for bold,\n\
         selection, and cursor when available, and falls back to ANSI samples when not.\n\
         -c, htop, and mc never read theme files.\n\
         16-color views use ANSI slots 0-15. 256-color views add fixed extended colors\n\
         (16-255); Windows Terminal does not derive those from the active theme.\n",
        env!("CARGO_PKG_VERSION")
    )
}

pub fn parse<I, S>(args: I) -> Result<Command, CliError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_owned())
        .collect();
    if args.is_empty() {
        return Err(CliError(
            "missing command; use -c, styles, htop, or mc (or --help)".to_owned(),
        ));
    }

    let first = args[0].as_str();
    match first {
        "-h" | "--help" | "help" => {
            if args.len() == 1 {
                Ok(Command::Help)
            } else {
                Err(CliError(
                    "--help does not accept additional arguments".to_owned(),
                ))
            }
        }
        "-V" | "--version" | "version" => {
            if args.len() == 1 {
                Ok(Command::Version)
            } else {
                Err(CliError(
                    "--version does not accept additional arguments".to_owned(),
                ))
            }
        }
        "-c" | "--current" | "palette" => {
            if args.len() == 1 {
                Ok(Command::Palette)
            } else {
                Err(CliError(format!(
                    "'{first}' does not accept additional arguments; --colors is available for htop and mc"
                )))
            }
        }
        "-s" | "styles" | "--styles" | "style" => {
            if args.len() == 1 {
                Ok(Command::Styles)
            } else {
                Err(CliError(format!(
                    "'{first}' does not accept additional arguments"
                )))
            }
        }
        "htop" | "mc" => {
            let kind = if first == "htop" {
                ScreenKind::Htop
            } else {
                ScreenKind::Mc
            };
            parse_screen_args(kind, &args[1..])
        }
        other => Err(CliError(format!(
            "unknown command '{other}'; expected -c, styles, htop, or mc"
        ))),
    }
}

fn parse_screen_args(kind: ScreenKind, args: &[String]) -> Result<Command, CliError> {
    let mut depth = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        let value = if arg == "--colors" {
            index += 1;
            args.get(index)
                .map(String::as_str)
                .ok_or_else(|| CliError("--colors requires a value: 16 or 256".to_owned()))?
        } else if let Some(value) = arg.strip_prefix("--colors=") {
            value
        } else {
            return Err(CliError(format!(
                "unknown argument '{arg}' for {}",
                kind.label()
            )));
        };

        let parsed = match value {
            "16" => ColorDepth::Colors16,
            "256" => ColorDepth::Colors256,
            other => {
                return Err(CliError(format!(
                    "unsupported color depth '{other}'; use 16 or 256"
                )))
            }
        };
        if depth.replace(parsed).is_some() {
            return Err(CliError("--colors may only be specified once".to_owned()));
        }
        index += 1;
    }

    Ok(Command::Screen {
        kind,
        depth: depth.unwrap_or(ColorDepth::Colors16),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(args: &[&str]) -> Result<Command, CliError> {
        parse(args)
    }

    #[test]
    fn palette_aliases_work() {
        for command in ["-c", "--current", "palette"] {
            assert_eq!(parse_str(&[command]), Ok(Command::Palette));
        }
    }

    #[test]
    fn styles_aliases_work_and_reject_extra_arguments() {
        for command in ["styles", "style", "--styles", "-s"] {
            assert_eq!(parse_str(&[command]), Ok(Command::Styles));
            assert!(parse_str(&[command, "extra"]).is_err());
        }
    }

    #[test]
    fn screen_defaults_to_16_colors() {
        assert_eq!(
            parse_str(&["htop"]),
            Ok(Command::Screen {
                kind: ScreenKind::Htop,
                depth: ColorDepth::Colors16
            })
        );
        assert_eq!(
            parse_str(&["mc"]),
            Ok(Command::Screen {
                kind: ScreenKind::Mc,
                depth: ColorDepth::Colors16
            })
        );
    }

    #[test]
    fn screen_accepts_both_color_forms() {
        for args in [
            vec!["htop", "--colors", "256"],
            vec!["htop", "--colors=256"],
        ] {
            assert_eq!(
                parse_str(&args),
                Ok(Command::Screen {
                    kind: ScreenKind::Htop,
                    depth: ColorDepth::Colors256
                })
            );
        }
        assert_eq!(
            parse_str(&["mc", "--colors=16"]),
            Ok(Command::Screen {
                kind: ScreenKind::Mc,
                depth: ColorDepth::Colors16
            })
        );
    }

    #[test]
    fn invalid_arguments_are_errors() {
        for args in [
            vec![],
            vec!["nope"],
            vec!["htop", "--colors"],
            vec!["htop", "--colors", "88"],
            vec!["htop", "--colors", "16", "--colors", "256"],
            vec!["mc", "256"],
            vec!["-c", "--colors", "256"],
            vec!["--help", "extra"],
        ] {
            assert!(parse_str(&args).is_err(), "expected an error for {args:?}");
        }
    }
}
