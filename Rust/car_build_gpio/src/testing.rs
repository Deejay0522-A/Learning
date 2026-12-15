use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::{Stdout, stdout};

fn main() -> crossterm::Result<()> {
    enable_raw_mode()?;
    let mut out = stdout();
    let enhanced = enable_key_types(&mut out).is_ok();

    loop {
        if let Event::Key(KeyEvent { code, kind, .. }) = event::read()? {
            match kind {
                KeyEventKind::Press => match key_event.code {
                    KeyCode::Char('q') => break,
                },
                KeyEventKind::Repeat => println!("REPEATED {:?}\r", code),
                KeyEventKind::Release => println!("RELEASED {:?}\r", code),
            }

            if code == KeyCode::Esc && kind == KeyEventKind::Press {
                break;
            }
        }
    }

    if enhanced {
        let _ = execute!(out, PopKeyboardEnhancementFlags);
    }
    disable_raw_mode()?;
    Ok(())
}

fn enable_key_types(out: &mut Stdout) -> crossterm::Result<()> {
    execute!(
        out,
        PushKeyboardEnhancementFlags(
            KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
        )
    )
}
