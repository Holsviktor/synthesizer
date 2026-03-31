use crossterm::event::{KeyCode, PopKeyboardEnhancementFlags};
use crossterm::{
    event::{
        DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
        EnableFocusChange, EnableMouseCapture, Event, KeyboardEnhancementFlags,
        PushKeyboardEnhancementFlags, poll, read,
    },
    execute,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use std::sync::mpsc::Receiver;
use std::{io, time::Duration};

use std::collections::HashSet;
use std::io::{Write, stdout};

const EXIT_SIGNAL: KeyCode = KeyCode::Char('c');

pub fn read_one_event_blocking(
    pressed_keys: &mut HashSet<char>,
    event_receiver: &Receiver<Event>,
    is_alive: &mut bool,
) -> io::Result<()> {
    if let Ok(Event::Key(key_event)) = event_receiver.recv() {
        match key_event.code {
            KeyCode::Char(c) => {
                if key_event.is_press() {
                    pressed_keys.insert(c);
                } else if key_event.is_release() {
                    pressed_keys.remove(&c);
                }
            }
            KeyCode::Esc => *is_alive = false,
            _ => (),
        }
    }
    Ok(())
}
pub fn read_all_events_nonblocking(
    pressed_keys: &mut HashSet<char>,
    event_receiver: &Receiver<Event>,
    is_alive: &mut bool,
) -> io::Result<()> {
    while let Ok(Event::Key(key_event)) = event_receiver.try_recv() {
        match key_event.code {
            KeyCode::Char(c) => {
                if key_event.is_press() {
                    pressed_keys.insert(c);
                } else if key_event.is_release() {
                    pressed_keys.remove(&c);
                }
            }
            KeyCode::Esc => *is_alive = false,
            _ => (),
        }
    }
    Ok(())
}

pub fn block_and_read_all_events(
    pressed_keys: &mut HashSet<char>,
    event_receiver: &Receiver<Event>,
    is_alive: &mut bool,
) -> io::Result<()> {
    read_one_event_blocking(pressed_keys, &event_receiver, is_alive)?;
    read_all_events_nonblocking(pressed_keys, &event_receiver, is_alive)?;
    Ok(())
}
pub fn clear_screen() -> io::Result<()> {
    print!("\r");
    execute!(stdout(), Clear(ClearType::CurrentLine))?;
    stdout().flush()?;
    Ok(())
}

pub fn is_exit_signal(event: &Event) -> bool {
    if let Event::Key(key_event) = event
        && key_event.code == EXIT_SIGNAL
    {
        true
    } else {
        false
    }
}

pub fn init_event_capture() -> io::Result<()> {
    execute!(
        std::io::stdout(),
        EnableBracketedPaste,
        EnableFocusChange,
        EnableMouseCapture,
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
    )?;

    Ok(())
}
pub fn stop_event_capture() -> io::Result<()> {
    execute!(
        std::io::stdout(),
        DisableBracketedPaste,
        DisableFocusChange,
        DisableMouseCapture,
        PopKeyboardEnhancementFlags
    )?;
    Ok(())
}

pub fn poll_event() -> Option<Event> {
    let zero_duration = Duration::default();
    if poll(zero_duration).unwrap_or(false) {
        read().ok()
    } else {
        None
    }
}

pub struct InputMode;
impl InputMode {
    pub fn init() -> InputMode {
        enable_raw_mode().expect("Failed to enter raw mode.");
        init_event_capture().expect("Failed to init event capture.");
        InputMode
    }
}

impl Drop for InputMode {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        stop_event_capture().expect("Failed to init event capture.");
    }
}
