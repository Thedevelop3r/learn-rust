use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    // display
    println!("Guess the number!");
    println!("Please input your guess.");
    let secret_number = rand::rng().random_range(1..=100);
    println!("Secret number is {secret_number}");
    let mut guess = String::new();
    // lets take input from the user!
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line!");
    // overshadowing 'guess' into unsigned 32 bit
    let guess: u32 = guess.trim().parse().expect("Please type a number!");
    // printing guess values!
    println!("You guessed: {guess}");
    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too Big!"),
        Ordering::Equal => println!("You win!"),
    }
}
