fn area(width: u32, height: u32) -> u32 {
    width * height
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
        area(rect1.width, rect1.height)
    );
    println!(
        "STRUCT: The area of the rectangle is {} square pixels.",
        area(rect2.width, rect2.height)
    );
    rect2.width = 300;
    rect2.height = 600;
    println!(
        "Modified->STRUCT: The area of the rectangle is {} square pixels.",
        area(rect2.width, rect2.height)
    );

    // let tuple_example = (rect1.width, rect1.height);
    // println!(
    //     "TUPLE: The area of the rectangle is {} square pixels.",
    //     area_2(tuple_example)
    // );
}
