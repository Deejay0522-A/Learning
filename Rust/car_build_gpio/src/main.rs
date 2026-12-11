use crossterm::{
    event::{
        self, Event, KeyCode, KeyEventKind, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
        PushKeyboardEnhancementFlags,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode},
};
use rust_gpiozero::*;
use std::io;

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

fn main() -> io::Result<()> {
    let mut motor_left = Motor::new(21, 16);
    let mut motor_right = Motor::new(20, 26);

    let mut servo = Servo::new(4);

    let mut throttle = 0.0;

    enable_raw_mode()?;

    let mut looping = running_loop(&mut motor_left, &mut motor_right, &mut servo, &mut throttle);
}

fn running_loop(
    motorl: &mut Motor,
    motorr: &mut Motor,
    servo: &mut Servo,
    speed: &mut f64,
) -> io::Result<()> {
    loop {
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
                    _other => {}
                }
            }
        }
    }
    Ok(())
}
