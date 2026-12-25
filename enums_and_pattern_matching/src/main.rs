enum Shape {
    Circle(f64),         // radius
    Rectangle(f64, f64), // width, height
    Triangle(f64, f64),  // base, height
    Square(f64),         // side length
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
            Shape::Rectangle(width, height) => width * height,
            Shape::Triangle(base, height) => 0.5 * base * height,
            Shape::Square(side) => side * side,
        }
    }
}

fn main() {
    let circle = Shape::Circle(5.0);
    let rectangle = Shape::Rectangle(10.0, 20.0);
    let triangle = Shape::Triangle(8.0, 12.0);
    let square = Shape::Square(6.0);

    let shapes_array = [circle, rectangle, triangle, square];

    // Using if-let-else pattern
    let mut non_circle_count = 0;
    for shape in &shapes_array {
        println!("Area: {}", shape.area());
        if let Shape::Circle(radius) = shape {
            println!("Circle radius: {radius}");
        } else {
            non_circle_count += 1;
        }
    }
    println!("Not circles: {non_circle_count}");

    // Using match pattern
    let largest_area = find_largest_area(&shapes_array);
    match largest_area {
        Some(area) => println!("Largest area: {}", area),
        None => println!("No shapes"),
    }

    // Using let-else pattern
    println!("{}", describe_circle(&shapes_array[0]));
}

/// Returns the radius of a circle as text, or "Not a circle" for other shapes.
fn describe_circle(shape: &Shape) -> String {
    let Shape::Circle(radius) = shape else {
        return "Not a circle".to_string();
    };
    format!("Circle radius: {radius}")
}

fn find_largest_area(shapes: &[Shape]) -> Option<f64> {
    let mut largest_area = None;
    for shape in shapes {
        let area = shape.area();
        if largest_area.is_none() || area > largest_area.unwrap() {
            largest_area = Some(area);
        }
    }
    largest_area
}
