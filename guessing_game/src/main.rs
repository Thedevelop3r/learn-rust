use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    // print start-up
    println!("Guess the number!");
    println!("Please input your guess.");
    // one time declaration for the whole program
    let secret_number = rand::rng().random_range(1..=100);
    // lets take input from the user!
    loop {
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line!");
        // overshadowing 'guess' into unsigned 32 bit
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        // printing guess values!
        println!("You guessed: {guess}");
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too Big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
