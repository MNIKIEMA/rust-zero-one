struct Point2D {
    x: f64,
    y: f64,
}

// Tuple Struct with args name
struct Point2DTuple(f64, f64);

// Unit struct has no fields so it takes zero bytes in memory
// We need them to handle trait implementation on a type

struct Meters;
struct Feet;

// We can implement a method for Point2D

impl Point2D {
    fn distance(self) -> f64 {
        let squared = self.x.powi(2) + self.y.powi(2);
        squared.sqrt()
    }
}

fn main() {
    let p1 = Point2D { x: 1.0, y: 0.0 };
    // field access is not allowed inside the {}
    println!("p1.x is {}", p1.x);
    let p2 = Point2D { x: 0.0, y: 2.0 };
    let d = p2.distance();
    println!("d is {d}");
    // If we tried to use p2.y we got the move error
    // Uncomment this line to see it
    // println!("p2.y is {}", p2.y);
    let p2d_tuple = Point2DTuple(0.5, 0.5);
    println!("Accessing the first element {}", p2d_tuple.0);
    println!("Accessing the second element {}", p2d_tuple.1);

    // pattern bindings

    let origin = Point2D { x: 0.0, y: 0.0 };
    let Point2D { x, y } = origin;
    println!("Printing x and y {}, {}", x, y);
}
