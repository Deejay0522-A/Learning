use prompted::input;
use std::cmp::Ordering;

fn main() {
    println!(
        r"
        ____ _____  _  _____ ____  _   _ ___ _     ____  _____ ____
       / ___|_   _|/ \|_   _| __ )| | | |_ _| |   |  _ \| ____|  _ \
       \___ \ | | / _ \ | | |  _ \| | | || || |   | | | |  _| | |_) |
        ___) || |/ ___ \| | | |_) | |_| || || |___| |_| | |___|  _ <
       |____/ |_/_/   \_\_| |____/ \___/|___|_____|____/|_____|_| \_\
        "
    );
    let mut statpoints = input!("What is your recorded statpoints?\n");

    let mut pointsleft: i32 = statpoints.parse().unwrap();

    loop {}

    /*let secretnum = rand::rng().random_range(1..=100);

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
    }*/
}
