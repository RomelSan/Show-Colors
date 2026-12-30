//! Alternate-screen event loop and key handling.

use std::io;

use crate::cli::{ColorDepth, ScreenKind};
use crate::console::{ConsoleEvent, ConsoleKey, Session};
use crate::views::{render_screen, ScreenState};

pub fn run_screen(kind: ScreenKind, depth: ColorDepth) -> io::Result<()> {
    let mut session = Session::enter()?;
    let state = ScreenState::new(depth);
    let result = event_loop(&mut session, kind, state);
    // Restore input/output modes and leave the alternate screen on every exit
    // path, including read/write errors.
    drop(session);
    result
}

fn event_loop(session: &mut Session, kind: ScreenKind, mut state: ScreenState) -> io::Result<()> {
    let mut size = session.size();
    let mut clear_screen = true;

    loop {
        let latest_size = session.size();
        if latest_size != size {
            size = latest_size;
            clear_screen = true;
        }
        if clear_screen {
            session.clear()?;
            clear_screen = false;
        }

        let canvas = render_screen(kind, size.0, size.1, state);
        let mut frame = String::new();
        canvas.append_ansi(&mut frame);
        session.write_frame(&frame)?;

        match session.next_event()? {
            ConsoleEvent::Key(key) => {
                if apply_key(key, &mut state) {
                    break;
                }
            }
            ConsoleEvent::Resize => {
                // The next iteration reads the new dimensions and clears the
                // alternate screen before redrawing.
            }
        }
    }
    Ok(())
}

/// Apply a recognized key. Returns true when the event loop should exit.
/// Kept pure so key behavior can be unit-tested without a console.
fn apply_key(key: ConsoleKey, state: &mut ScreenState) -> bool {
    match key {
        ConsoleKey::Char('q' | 'Q') => true,
        ConsoleKey::Char('c' | 'C') => {
            state.depth = state.depth.other();
            false
        }
        ConsoleKey::Char('d' | 'D') => {
            state.dialog = !state.dialog;
            false
        }
        ConsoleKey::Escape => {
            state.dialog = false;
            false
        }
        ConsoleKey::F10 | ConsoleKey::CtrlC => true,
        ConsoleKey::Char(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_toggles_depth_and_d_toggles_dialog() {
        let mut state = ScreenState::new(ColorDepth::Colors16);
        assert!(!apply_key(ConsoleKey::Char('c'), &mut state));
        assert_eq!(state.depth, ColorDepth::Colors256);
        assert!(!apply_key(ConsoleKey::Char('C'), &mut state));
        assert_eq!(state.depth, ColorDepth::Colors16);

        assert!(!apply_key(ConsoleKey::Char('d'), &mut state));
        assert!(state.dialog);
        assert!(!apply_key(ConsoleKey::Char('D'), &mut state));
        assert!(!state.dialog);
    }

    #[test]
    fn escape_only_closes_the_dialog() {
        let mut state = ScreenState::new(ColorDepth::Colors16);
        state.dialog = true;
        assert!(!apply_key(ConsoleKey::Escape, &mut state));
        assert!(!state.dialog);
        assert!(!apply_key(ConsoleKey::Escape, &mut state));
    }

    #[test]
    fn quit_keys_exit_without_changing_state() {
        for key in [
            ConsoleKey::Char('q'),
            ConsoleKey::Char('Q'),
            ConsoleKey::F10,
            ConsoleKey::CtrlC,
        ] {
            let mut state = ScreenState::new(ColorDepth::Colors16);
            assert!(apply_key(key, &mut state));
            assert_eq!(state.depth, ColorDepth::Colors16);
            assert!(!state.dialog);
        }
    }
}
