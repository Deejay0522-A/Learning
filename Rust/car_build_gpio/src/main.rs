use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use rust_gpiozero::*;
use std::io::ErrorKind::Other;
use std::io::{Result, Stdout, stdout};
/*fn main() -> io::Result<()> {
    enable_raw_mode()?;

    loop {
        if event::poll(std::time::Duration::from_millis(50))? {
            if let Event::Key(key_event) = event::read()? {
                match key_event.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char(c) => println!("Pressed: '{}'", c),
                    _ => println!("Pressed: {:?}", key_event.code),
                }
            }
        }
    }

    disable_raw_mode()?;
    Ok(())
} */
// Creates raw input

/*
 MotorLF = Pin(21)
MotorRF = Pin(20)
MotorLB = Pin(16)
MotorRB = Pin(26)
 */
// Pins currently set

fn main() -> Result<()> {
    let mut motor_left = Motor::new(21, 16);
    let mut motor_right = Motor::new(20, 26);

    let mut servo = Servo::new(4);

    let mut throttle = 0.0;

    enable_raw_mode()?;

    let mut out = stdout();

    let enhanced = enable_key_types(&mut out).is_ok();

    loop {
        if let Event::Key(KeyEvent { code, kind, .. }) = event::read()? {
            match kind {
                KeyEventKind::Press => match code {
                    KeyCode::Char('w') => {
                        motor_left.forward();
                        motor_right.forward();
                    }
                    KeyCode::Char('a') => {}
                    KeyCode::Char('s') => {
                        motor_left.forward();
                        motor_right.forward();
                    }
                    KeyCode::Char('d') => {}
                    _other => {}
                },
                KeyEventKind::Repeat => match code {
                    _other => {}
                },
                KeyEventKind::Release => match code {
                    _other => {}
                },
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

fn enable_key_types(out: &mut Stdout) -> Result<()> {
    execute!(
        out,
        PushKeyboardEnhancementFlags(
            KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
        )
    )
}
/*
* loop {
    if event::poll(std::time::Duration::from_millis(50))? {
        if let Event::Key(key_event) = event::read()? {
            match key_event.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('w') => {
                    motorl.forward();
                    motorr.forward();
                }
                KeyCode::Char('s') => {
                    motorl.backward();
                    motorr.backward();
                }
                KeyCode::Up => {
                    if *speed >= 1.0 {
                        println!("Max throttle!")
                    } else {
                        *speed += 0.01
                    }
                }
                KeyCode::Down => {
                    if *speed <= 0.0 {
                        println!("Parked!")
                    } else {
                        *speed -= 0.01
                    }
                }
                KeyCode::Null => {
                    motorl.stop();
                    motorr.stop();
                }
                _other => {}
            }
        }
    }
}
Ok(())
*/
