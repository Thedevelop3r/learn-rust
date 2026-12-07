#[allow(unused)] // explictly allowing unused values for the sake of learning and not using them
fn main() {
    // start-up - lots of overshadowing
    let x = 5; // default i32
    let x = x + 1; // overshadowing
    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }
    println!("The value of x is: {x}");
    // float types
    let x = 2.0; // f64 by default
    let y: f32 = 3.0; // explictly assinging f32 type
    println!("x: {x}, y: {y}");
    // addition
    let sum = 5 + 10;
    // subtraction
    let difference = 95.5 - 4.3;
    // multiplication
    let product = 4 * 30;
    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // Results in -1
    // remainder
    let remainder = 43 % 5;
    // boolean
    let t = true;
    let f: bool = false; // with explicit type annotation
    // chars - single quotation marks
    let c = 'z';
    let z: char = 'ℤ'; // with explicit type annotation
    let heart_eyed_cat = '😻';
    println!("Emoji - {heart_eyed_cat}");
    // tuple -  compound type - fixed length, once declared cant grow or shrink
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
    println!("The value of y is: {y}");
    // we can access a single value using period (.) followed by the index of the value
    let x: (i32, f64, u8) = (500, 6.4, 1);
    let five_hundred = x.0;
    let six_point_four = x.1;
    let one = x.2;
    // arrays -  fixed length, same type
    let a = [1, 2, 3, 4, 5];
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let a = [3; 5]; //  so i32 is default type
    let a = [1, 2, 3, 4, 5];
    // accessing is similer to other languages
    let first = a[0];
    let second = a[1];
}
