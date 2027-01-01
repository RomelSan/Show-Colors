mod ansi;
mod app;
mod canvas;
mod cli;
mod color_table;
mod console;
mod escape_table;
mod palette;
mod rate;
mod style_card;
mod theme;
mod views;

use std::process::ExitCode;

use cli::Command;

fn main() -> ExitCode {
    let command = match cli::parse(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("error: {error}\n\n{}", cli::USAGE);
            return ExitCode::from(2);
        }
    };

    let result = match command {
        Command::Help => {
            print!("{}", cli::help());
            Ok(())
        }
        Command::Version => {
            println!("show-colors {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::Palette => palette::print_live_palette(),
        Command::Styles => style_card::print_styles(),
        Command::Table { extended, compact } => {
            color_table::print_colortool_table(extended, compact)
        }
        Command::Codes { compact } => escape_table::print_escape_table(compact),
        Command::Rate { prompt, htop, mc } => {
            rate::print_rate(rate::RateSelection { prompt, htop, mc })
        }
        Command::Screen { kind, depth } => app::run_screen(kind, depth),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("show-colors: {error}");
            ExitCode::from(1)
        }
    }
}
