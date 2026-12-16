fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn area_2(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "STRUCT: The area of the rectangle is {} square pixels.",
        area(rect1.width, rect1.height)
    );
    println!(
        "TUPLE: The area of the rectangle is {} square pixels.",
        area_2((rect1.width, rect1.height))
    );
}
