//! Minimal Windows console bindings.
//!
//! The project deliberately has no third-party dependencies: terminal sizing,
//! raw input, virtual-terminal output, and clean restoration are all handled
//! through a small set of kernel32 calls. Color output itself is plain ANSI.

use std::ffi::c_void;
use std::io::{self, Write};
use std::mem::zeroed;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::Once;

type Handle = *mut c_void;
type Bool = i32;

const STD_INPUT_HANDLE: u32 = (-10i32) as u32;
const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;

const ENABLE_PROCESSED_INPUT: u32 = 0x0001;
const ENABLE_LINE_INPUT: u32 = 0x0002;
const ENABLE_ECHO_INPUT: u32 = 0x0004;
const ENABLE_WINDOW_INPUT: u32 = 0x0008;
const ENABLE_MOUSE_INPUT: u32 = 0x0010;
const ENABLE_INSERT_MODE: u32 = 0x0020;
const ENABLE_QUICK_EDIT_MODE: u32 = 0x0040;
const ENABLE_EXTENDED_FLAGS: u32 = 0x0080;
const ENABLE_VIRTUAL_TERMINAL_INPUT: u32 = 0x0200;

const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

const KEY_EVENT: u16 = 0x0001;
const WINDOW_BUFFER_SIZE_EVENT: u16 = 0x0004;

const VK_ESCAPE: u16 = 0x1B;
const VK_C: u16 = 0x43;
const VK_F10: u16 = 0x79;
const LEFT_CTRL_PRESSED: u32 = 0x0008;
const RIGHT_CTRL_PRESSED: u32 = 0x0004;

const ENTER_SCREEN: &str = "\x1b[0m\x1b[?25l\x1b[?1049h\x1b[2J\x1b[H";
const EXIT_SCREEN: &str = "\x1b[0m\x1b[?25h\x1b[?1049l";
const CLEAR_SCREEN: &str = "\x1b[2J\x1b[H";

#[repr(C)]
#[derive(Clone, Copy)]
struct Coord {
    x: i16,
    y: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SmallRect {
    left: i16,
    top: i16,
    right: i16,
    bottom: i16,
}

#[repr(C)]
struct ConsoleScreenBufferInfo {
    size: Coord,
    cursor_position: Coord,
    attributes: u16,
    window: SmallRect,
    maximum_window_size: Coord,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct KeyEventRecord {
    key_down: Bool,
    repeat_count: u16,
    virtual_key_code: u16,
    virtual_scan_code: u16,
    unicode_char: u16,
    control_key_state: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
union InputEvent {
    key_event: KeyEventRecord,
    // Union alignment and size are determined by KeyEventRecord (4 / 16 bytes).
    _other: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InputRecord {
    event_type: u16,
    event: InputEvent,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetStdHandle(standard_handle: u32) -> Handle;
    fn GetConsoleMode(console_handle: Handle, mode: *mut u32) -> Bool;
    fn SetConsoleMode(console_handle: Handle, mode: u32) -> Bool;
    fn GetConsoleScreenBufferInfo(
        console_output: Handle,
        info: *mut ConsoleScreenBufferInfo,
    ) -> Bool;
    fn ReadConsoleInputW(
        console_input: Handle,
        records: *mut InputRecord,
        length: u32,
        read: *mut u32,
    ) -> Bool;
}

static SAVED_INPUT_HANDLE: AtomicIsize = AtomicIsize::new(0);
static SAVED_OUTPUT_HANDLE: AtomicIsize = AtomicIsize::new(0);
static SAVED_INPUT_MODE: AtomicU32 = AtomicU32::new(0);
static SAVED_OUTPUT_MODE: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleKey {
    Char(char),
    Escape,
    F10,
    CtrlC,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleEvent {
    Key(ConsoleKey),
    Resize,
}

fn handle_is_valid(handle: Handle) -> bool {
    !handle.is_null() && handle as isize != -1
}

fn last_error(message: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::Other,
        format!("{message}: {}", io::Error::last_os_error()),
    )
}

fn write_raw(text: &str) -> io::Result<()> {
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(text.as_bytes())?;
    lock.flush()
}

fn query_size(handle: Handle) -> Option<(usize, usize)> {
    if !handle_is_valid(handle) {
        return None;
    }
    let mut info: ConsoleScreenBufferInfo = unsafe { zeroed() };
    let success = unsafe { GetConsoleScreenBufferInfo(handle, &mut info) };
    if success == 0 {
        return None;
    }
    let width = i32::from(info.window.right) - i32::from(info.window.left) + 1;
    let height = i32::from(info.window.bottom) - i32::from(info.window.top) + 1;
    if width <= 0 || height <= 0 {
        return None;
    }
    Some((width as usize, height as usize))
}

/// Width of the visible console window, if stdout is attached to a console.
/// Used by the non-interactive palette table; redirected output gets a default.
pub fn terminal_width() -> Option<usize> {
    let output = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    query_size(output).map(|(width, _)| width)
}

/// Temporary guard that enables ANSI processing for console output. For a pipe
/// or file there is no console mode to change, so the guard is `None`.
pub struct OutputGuard {
    handle: Handle,
    original_mode: u32,
    restore: bool,
}

impl Drop for OutputGuard {
    fn drop(&mut self) {
        if self.restore {
            unsafe {
                let _ = SetConsoleMode(self.handle, self.original_mode);
            }
        }
    }
}

pub fn enable_vt_output() -> io::Result<Option<OutputGuard>> {
    let output = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    if !handle_is_valid(output) {
        return Ok(None);
    }
    let mut original_mode = 0u32;
    let has_mode = unsafe { GetConsoleMode(output, &mut original_mode) };
    if has_mode == 0 {
        // Redirected output has no console mode. ANSI bytes are still written.
        return Ok(None);
    }
    let target_mode = original_mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
    if target_mode == original_mode {
        return Ok(Some(OutputGuard {
            handle: output,
            original_mode,
            restore: false,
        }));
    }
    if unsafe { SetConsoleMode(output, target_mode) } == 0 {
        return Err(last_error(
            "could not enable ANSI/VT output; run inside Windows Terminal",
        ));
    }
    Ok(Some(OutputGuard {
        handle: output,
        original_mode,
        restore: true,
    }))
}

/// An active alternate-screen TUI session.
pub struct Session {
    input: Handle,
    output: Handle,
    original_input_mode: u32,
    original_output_mode: u32,
    pressed: [bool; 256],
}

impl Session {
    pub fn enter() -> io::Result<Self> {
        let input = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
        let output = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
        if !handle_is_valid(input) || !handle_is_valid(output) {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "htop/mc views need an interactive console; run inside Windows Terminal",
            ));
        }

        let mut original_input_mode = 0u32;
        let mut original_output_mode = 0u32;
        let input_ok = unsafe { GetConsoleMode(input, &mut original_input_mode) };
        let output_ok = unsafe { GetConsoleMode(output, &mut original_output_mode) };
        if input_ok == 0 || output_ok == 0 {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "htop/mc views need interactive console input and output; run inside Windows Terminal without redirected I/O",
            ));
        }

        let raw_input_mode = (original_input_mode
            & !(ENABLE_PROCESSED_INPUT
                | ENABLE_LINE_INPUT
                | ENABLE_ECHO_INPUT
                | ENABLE_MOUSE_INPUT
                | ENABLE_INSERT_MODE
                | ENABLE_QUICK_EDIT_MODE
                | ENABLE_VIRTUAL_TERMINAL_INPUT))
            | ENABLE_WINDOW_INPUT
            | ENABLE_EXTENDED_FLAGS;
        let raw_output_mode = original_output_mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING;

        if unsafe { SetConsoleMode(input, raw_input_mode) } == 0 {
            return Err(last_error("could not switch console input to raw mode"));
        }
        if unsafe { SetConsoleMode(output, raw_output_mode) } == 0 {
            unsafe {
                let _ = SetConsoleMode(input, original_input_mode);
            }
            return Err(last_error(
                "could not enable ANSI/VT output; run inside Windows Terminal",
            ));
        }

        SAVED_INPUT_MODE.store(original_input_mode, Ordering::Release);
        SAVED_OUTPUT_MODE.store(original_output_mode, Ordering::Release);
        SAVED_OUTPUT_HANDLE.store(output as isize, Ordering::Release);
        SAVED_INPUT_HANDLE.store(input as isize, Ordering::Release);
        install_panic_hook();

        let session = Self {
            input,
            output,
            original_input_mode,
            original_output_mode,
            pressed: [false; 256],
        };
        if let Err(error) = write_raw(ENTER_SCREEN) {
            drop(session);
            return Err(error);
        }
        Ok(session)
    }

    pub fn size(&self) -> (usize, usize) {
        query_size(self.output).unwrap_or((80, 24))
    }

    pub fn clear(&self) -> io::Result<()> {
        write_raw(CLEAR_SCREEN)
    }

    pub fn write_frame(&self, frame: &str) -> io::Result<()> {
        write_raw(frame)
    }

    /// Block until a relevant key press or resize event arrives. Repeated key
    /// downs while a key is held and all key-up events are consumed silently.
    pub fn next_event(&mut self) -> io::Result<ConsoleEvent> {
        loop {
            let mut record = InputRecord {
                event_type: 0,
                event: InputEvent { _other: [0; 16] },
            };
            let mut read = 0u32;
            let success = unsafe { ReadConsoleInputW(self.input, &mut record, 1, &mut read) };
            if success == 0 {
                return Err(last_error("could not read console input"));
            }
            if read == 0 {
                continue;
            }

            if record.event_type == WINDOW_BUFFER_SIZE_EVENT {
                return Ok(ConsoleEvent::Resize);
            }
            if record.event_type != KEY_EVENT {
                continue;
            }

            let key = unsafe { record.event.key_event };
            let virtual_key = usize::from(key.virtual_key_code);
            if key.key_down == 0 {
                if virtual_key < self.pressed.len() {
                    self.pressed[virtual_key] = false;
                }
                continue;
            }
            if virtual_key < self.pressed.len() {
                if self.pressed[virtual_key] {
                    continue;
                }
                self.pressed[virtual_key] = true;
            }

            if let Some(decoded) = decode_key(&key) {
                return Ok(ConsoleEvent::Key(decoded));
            }
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = write_raw(EXIT_SCREEN);
        unsafe {
            let _ = SetConsoleMode(self.output, self.original_output_mode);
            let _ = SetConsoleMode(self.input, self.original_input_mode);
        }
        SAVED_INPUT_HANDLE.store(0, Ordering::Release);
        SAVED_OUTPUT_HANDLE.store(0, Ordering::Release);
    }
}

fn decode_key(key: &KeyEventRecord) -> Option<ConsoleKey> {
    let control_state = key.control_key_state;
    let control = control_state & (LEFT_CTRL_PRESSED | RIGHT_CTRL_PRESSED) != 0;
    if key.virtual_key_code == VK_C && control {
        return Some(ConsoleKey::CtrlC);
    }
    if key.virtual_key_code == VK_F10 {
        return Some(ConsoleKey::F10);
    }
    if key.virtual_key_code == VK_ESCAPE {
        return Some(ConsoleKey::Escape);
    }

    let character = char::from_u32(u32::from(key.unicode_char))?;
    match character {
        'c' | 'C' | 'd' | 'D' | 'q' | 'Q' => Some(ConsoleKey::Char(character)),
        _ => None,
    }
}

fn install_panic_hook() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_saved_console();
            previous(info);
        }));
    });
}

fn restore_saved_console() {
    let input = SAVED_INPUT_HANDLE.load(Ordering::Acquire) as Handle;
    let output = SAVED_OUTPUT_HANDLE.load(Ordering::Acquire) as Handle;
    if !handle_is_valid(input) && !handle_is_valid(output) {
        return;
    }
    let _ = write_raw(EXIT_SCREEN);
    unsafe {
        if handle_is_valid(output) {
            let _ = SetConsoleMode(output, SAVED_OUTPUT_MODE.load(Ordering::Acquire));
        }
        if handle_is_valid(input) {
            let _ = SetConsoleMode(input, SAVED_INPUT_MODE.load(Ordering::Acquire));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(virtual_key_code: u16, unicode_char: u16, control_key_state: u32) -> KeyEventRecord {
        KeyEventRecord {
            key_down: 1,
            repeat_count: 1,
            virtual_key_code,
            virtual_scan_code: 0,
            unicode_char,
            control_key_state,
        }
    }

    #[test]
    fn relevant_keys_decode_to_tool_keys() {
        assert_eq!(
            decode_key(&key(vk('C'), u16::from(b'c'), LEFT_CTRL_PRESSED)),
            Some(ConsoleKey::CtrlC)
        );
        assert_eq!(decode_key(&key(VK_F10, 0, 0)), Some(ConsoleKey::F10));
        assert_eq!(
            decode_key(&key(VK_ESCAPE, 0x1B, 0)),
            Some(ConsoleKey::Escape)
        );
        assert_eq!(
            decode_key(&key(vk('D'), u16::from(b'd'), 0)),
            Some(ConsoleKey::Char('d'))
        );
        assert_eq!(
            decode_key(&key(vk('Q'), u16::from(b'q'), 0)),
            Some(ConsoleKey::Char('q'))
        );
        assert_eq!(decode_key(&key(vk('X'), u16::from(b'x'), 0)), None);
    }

    #[test]
    fn foreign_window_records_are_ignored_by_the_key_decoder() {
        // Non-key events are filtered by event type before decode_key is called.
        // This test documents that only recognized virtual keys/chars matter.
        assert_eq!(decode_key(&key(0, 0, 0)), None);
    }

    fn vk(character: char) -> u16 {
        u16::from(character.to_ascii_uppercase() as u8)
    }
}
