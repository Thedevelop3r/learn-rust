/*
 * FUNCTIONS
 * Meaningfull Representation of Functions in Rust
 */

use std::io;

// A small arthmatic calculator

fn calculator() {
    // nested function
    fn perform(op: char, into: i64) -> i64 {
        // a for addition, s for sabtraction, m for multiplication, d for division
        let mut result: i64 = 0;
        let mut formated_string = String::new();
        if op == 'a' {
            formated_string = String::from("added into");
        } else if op == 's' {
            formated_string = String::from("subtracted from");
        } else if op == 'm' {
            formated_string = String::from("multiplied by");
        } else if op == 'd' {
            formated_string = String::from("divided by");
        }
        loop {
            println!("Type a number to be {formated_string} the stored number!");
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

            if op == 'a' {
                result = into + input_value;
            } else if op == 's' {
                result = into - input_value;
            } else if op == 'm' {
                result = into * input_value;
            } else if op == 'd' {
                // division by zero error
                if into == 0 || input_value == 0 {
                    println!("Incorrect value, you cannot divide by zero");
                    return into; // reseting the stored value back to what it was instead of overwriting!
                }
                result = into / input_value;
            }
            //break out of loop
            break;
        } // loop end
        return result; // removing return and semicolon would have also worked but i just like to be expilicit, well atleast for now!
    }

    println!("Welcome to Calculator!");
    let mut stored_number: i64 = 0; // persistance across the loop
    loop {
        let mut choice = String::with_capacity(1); // reinitialze every iteration
        println!(
            "\n\t\t-----Stored Number-( {stored_number} )-----\n\nChoices:\n1:store a number\n2:addition\n3:subtraction\n4:multiplication\n5:division\n6:back to main menu"
        );
        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read line!");
        let choice: i8 = match choice.trim().parse() {
            Ok(number) => number,
            Err(_) => {
                println!("Incorrect input!");
                continue;
            }
        };

        if choice == 1 {
            println!("Type a number to store it");
            let mut input_value = String::with_capacity(24);
            io::stdin()
                .read_line(&mut input_value)
                .expect("Failed to read line!");
            let input_value: i64 = match input_value.trim().parse() {
                Ok(number) => number,
                Err(_) => {
                    println!("Incorrect input!");
                    continue;
                }
            };
            // store the value
            stored_number = input_value.clone();
            continue; // next iteration
        } else if choice == 2 {
            stored_number = perform('a', stored_number); // addition
        } else if choice == 3 {
            stored_number = perform('s', stored_number); // subtraction
        } else if choice == 4 {
            stored_number = perform('m', stored_number); // multiplication
        } else if choice == 5 {
            stored_number = perform('d', stored_number); // multiplication
        } else if choice == 6 {
            break; // simply breakout of this function
        }
    }
}

fn main() {
    calculator();
    println!("Exiting....");
}
