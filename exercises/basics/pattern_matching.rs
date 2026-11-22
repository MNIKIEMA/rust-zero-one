enum Status {
    Active,
    Closed,
    Pending,
}

enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Square(f64),
    Triangle { base: f64, height: f64 },
}

fn print_status(status: Status) {
    match status {
        Status::Active => println!("The status is active"),
        Status::Closed => println!("The status is closed"),
        Status::Pending => println!("The status is pending"),
    }
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.14 * r.powi(2),
        Shape::Rectangle { width, height } => width * height,
        Shape::Square(side) => side.powi(2),
        Shape::Triangle { base, height } => 0.5 * base * height,
    }
}

fn main() {
    let status: Status = Status::Active;
    print_status(status); // Value moved because we did not borrow it
    let rectangle = Shape::Rectangle {
        width: 2.0,
        height: 5.0,
    };
    let rect_area = area(&rectangle); // We can still use rectangle because we borrow it using &
    println!("The area is {}", rect_area);
}
