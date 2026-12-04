use crossterm::event::{self, Event, KeyCode, KeyEvent};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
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
} */ // Creates raw input

 /*
 MotorLF = Pin(21)
MotorRF = Pin(20)
MotorLB = Pin(16)
MotorRB = Pin(26)
 */ // Pins currently set

fn main() -> io::Result<()> {
    let motor_left = Motor::new(21, 16);
    let motor_right = Motor::new(20, 26);

    let servo = Servo::new(4);

    enable_raw_mode()?;

    loop{
        if event::poll(std::time::Duration::from_millis(50))? {
            if let Event::Key(key_event) = event::read()? {
                match key_event.code {
                    KeyCode::Char('q') => break,
                    _other => {}
                }
            }
        }
    }
    Ok(())
}

fn motor_controller(motor_left : Motor, motor_right : Motor, dir : &str) {

}
fn servo_controller(servo: Servo, dir : &str) {

}