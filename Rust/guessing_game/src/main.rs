use rand::prelude::*;
use std::cmp::Ordering;
use std::{io, string}; //import for reading lines

fn main() {
    //This Function is in main yet processes the guesses
    println!("Guess the number");

    let secretnum = rand::rng().random_range(1..=100);

    loop {
        let mut guess = String::new(); //This creates an empty and mutable string

        println!("Guess:");
        io::stdin()
            .read_line(&mut guess)
            .expect("fail to read line"); //this handles any errors among reading
        // Rust usually requires you to handle exceptions like these to avoid memory leaking or crashes

        let guess: u32 = match guess.trim().parse() {
            // Instead of .expect(), you can instead mark what to do whether the given input is good or not.
            Ok(num) => num,
            Err(_) => {
                print!("That is not a valid number.");
                continue;
            }
        };

        println!("You guessed: {guess}");
        match guess.cmp(&secretnum) {
            Ordering::Equal => {
                println!("Match. Secret Number: {secretnum}");
                break;
            }
            Ordering::Greater => println!("Too large. Try a little less."),
            Ordering::Less => println!("Too small. Try a little more."),
        }
    }
}
