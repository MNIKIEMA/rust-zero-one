struct Point2D {
    x: f64,
    y: f64,
}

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
}
