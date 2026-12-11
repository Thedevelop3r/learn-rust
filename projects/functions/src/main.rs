/*
 * FUNCTIONS
 * Meaningfull Representation of Functions in Rust
 */

use std::io;

// A small arthmatic calculator
fn calculator() {
    // nested functions
    fn print_to_screen(operation: &String) {
        println!("Type a number to be {operation} the stored number!");
    }
    fn take_input() -> i64 {
        loop {
            let mut input_value = String::with_capacity(24);
            io::stdin()
                .read_line(&mut input_value)
                .expect("Incorrect input!");
            let input_value: i64 = match input_value.trim().parse() {
                Ok(number) => number,
                Err(_) => {
                    println!("Incorrect input!");
                    continue;
                }
            };
            break input_value;
        }
    }
    fn perform_addition(x: &i64, y: &i64) -> i64 {
        return *x + *y;
    }
    fn perform_subtraction(x: &i64, y: &i64) -> i64 {
        return *x - *y;
    }
    fn perform_multiplication(x: &i64, y: &i64) -> i64 {
        return *x * *y;
    }
    fn perform_division(x: &i64, y: &i64) -> i64 {
        return *x / *y;
    }
    fn perform_calculation(op: char, stored_number: &mut i64) -> i64 {
        // a for addition, s for sabtraction, m for multiplication, d for division
        if op == 'a' {
            let formated_string = String::from("added into");
            print_to_screen(&formated_string);
            let user_input = take_input();
            *stored_number = perform_addition(&stored_number, &user_input);
        } else if op == 's' {
            let formated_string = String::from("subtracted from");
            print_to_screen(&formated_string);
            let user_input = take_input();
            *stored_number = perform_subtraction(&stored_number, &user_input);
        } else if op == 'm' {
            let formated_string = String::from("multiplied by");
            print_to_screen(&formated_string);
            let user_input = take_input();
            *stored_number = perform_multiplication(&stored_number, &user_input);
        } else if op == 'd' {
            let formated_string = String::from("divided by");
            print_to_screen(&formated_string);
            let user_input = take_input();
            // division by zero error
            if *stored_number == 0 || user_input == 0 {
                println!("Incorrect value, you cannot divide by zero");
                return *stored_number; // reseting the stored value back to what it was instead of overwriting!
            }
            *stored_number = perform_division(&stored_number, &user_input);
        }
        return *stored_number; // removing return and semicolon would have also worked but i just like to be expilicit, well atleast for now!
    }

    println!("Welcome to Calculator!");
    let mut stored_number: i64 = 0; // persistance across the loop
    loop {
        println!(
            "\n\t\t-----Stored Number-( {stored_number} )-----\n\nChoices:\n1:store a number\n2:addition\n3:subtraction\n4:multiplication\n5:division\n6:back to main menu"
        );
        let choice = take_input();
        if choice == 1 {
            println!("Type a number to store it");
            // store the value
            stored_number = take_input();
            continue; // next iteration
        } else if choice == 2 {
            stored_number = perform_calculation('a', &mut stored_number); // addition
        } else if choice == 3 {
            stored_number = perform_calculation('s', &mut stored_number); // subtraction
        } else if choice == 4 {
            stored_number = perform_calculation('m', &mut stored_number); // multiplication
        } else if choice == 5 {
            stored_number = perform_calculation('d', &mut stored_number); // multiplication
        } else if choice == 6 {
            break; // simply breakout of this function
        }
    }
}

// A function which uses slices
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i; // returning the first word which contains a space char
        }
    }
    s.len()
}

fn first_word_with_string_slices(s: &String) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i]; // returning the first word until space char
        }
    }
    &s[..]
}
fn first_word_with_string_slices_string_litrals(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i]; // returning the first word until space char
        }
    }
    &s[..]
}

fn main() {
    // calculator();
    // let mut s = String::from("hello world");
    // let size: usize = first_word(&s);
    // println!("First Word: {}", size);
    // s.clear(); // first word is out of scope and already dropped
    // the refrence leads to a value or memory location which is already out
    // of the scope
    // let slice_size: &str = first_word_with_string_slices(&s);
    // println!("First Word: {}", slice_size);

    let my_string = String::from("hello world");
    // `first_word` works on slices of `String`s, whether partial or whole.
    let word = first_word_with_string_slices_string_litrals(&my_string[0..6]);
    println!("First Word: {}", word);
    let word = first_word_with_string_slices_string_litrals(&my_string[..]);
    println!("First Word: {}", word);
    // `first_word` also works on references to `String`s, which are equivalent
    // to whole slices of `String`s.
    let word = first_word_with_string_slices_string_litrals(&my_string);
    println!("First Word: {}", word);
    let my_string_literal = "hello world";
    // `first_word` works on slices of string literals, whether partial or
    // whole.
    let word = first_word_with_string_slices_string_litrals(&my_string_literal[0..6]);
    println!("First Word: {}", word);
    let word = first_word_with_string_slices_string_litrals(&my_string_literal[..]);
    println!("First Word: {}", word);
    // Because string literals *are* string slices already,
    // this works too, without the slice syntax!
    let word = first_word_with_string_slices_string_litrals(my_string_literal);
    println!("First Word: {}", word);

    // other types of slices
    let a = [1, 2, 3, 4, 5];

    let slice = &a[1..3]; // &[i32] type

    assert_eq!(slice, &[2, 3]);

    println!("Exiting....");
}
