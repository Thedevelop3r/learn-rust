use std::io;

fn main() {
    // display
    println!("Guess the number!");
    println!("Please input your guess.");
    // we create a mutable variable 'guess' with type string
    // !Note: keep in mind that 'guess' will not allocate any initial buffer.
    // if you know the what the size of 'guess' variable should be, you should
    // give it that size to prevent excessive memory allocation later.
    let mut guess = String::new();
    // lets take input from the user!
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line!");
    // printing guess value!
    println!("You guessed: {guess}");
}
