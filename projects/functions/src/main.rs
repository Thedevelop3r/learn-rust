fn main() {
    // functions - lots of them
    another_function(5);
    one_more_function_with_more_params(3, 'b');
    function_which_evaluates_internally_but_returns_nothing();

    let returned_value = a_functions_that_returns_a_value();
    println!("returned value: {returned_value}");
    let returned_value = add_one_into_the_provided_value(5);
    println!("returned value: {returned_value}");
}

fn another_function(x: i32) {
    println!("Another function which take a signed value and prints it. x:{x}");
}

fn one_more_function_with_more_params(x: i64, char_value: char) {
    println!("x:{x}, char_value:{char_value}");
}

// pointlessly wrote a very long function name which is forbidded in standard coding practices just for the sake of
// understanding when i revisit again
fn function_which_evaluates_internally_but_returns_nothing() {
    // expression below
    let y = {
        let x = 3;
        x + 1 // a semicolon at the last line will make it a statement and therefore it will not return anything
        // so we intentionally skip adding a semi colon to make it behave as an expression and because
        // the the curly braces without any function name suggests its an expression as it should be but
        // regardless it seems like we can execute statements too when we dont want to return a value
    };
    println!("The value of y is: {y}");
}

// this basically is an expression or a function that must return a value of type i32 because we explicitly asked it to
fn a_functions_that_returns_a_value() -> i32 {
    5
}
// expects a parameter of type i32 and must return a value of type i32 but add one into it before returning or evaluting
fn add_one_into_the_provided_value(x: i32) -> i32 {
    x + 1
}
