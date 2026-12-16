fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}

// fn area_2(dimensions: (u32, u32)) -> u32 {
//     dimensions.0 * dimensions.1
// }

struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 32,
        height: 58,
    };
    let mut rect2 = Rectangle {
        width: 96,
        height: 340,
    };

    println!(
        "STRUCT: The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
    println!(
        "STRUCT: The area of the rectangle is {} square pixels.",
        area(&rect2)
    );
    rect2.width = 300;
    rect2.height = 600;
    println!(
        "Modified->STRUCT: The area of the rectangle is {} square pixels.",
        area(&rect2)
    );

    // let tuple_example = (rect1.width, rect1.height);
    // println!(
    //     "TUPLE: The area of the rectangle is {} square pixels.",
    //     area_2(tuple_example)
    // );
}
