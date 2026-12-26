fn main() {
    // EMpty yvector needs type annotation
    // let v: Vec<i32> = Vec::new();

    // let mut v = Vec::new();
    // v.push(1);
    // v.push(2);
    // v.push(3);

    // let v_from_macro = vec![1, 2, 3];

    // println!("new() + push: {v:?}");
    // println!("vec! macro:   {v_from_macro:?}");

    // // Accessing vector elements
    // let v = vec![1, 2, 3, 4, 5];

    // let third: &i32 = &v[2];
    // println!("The third element is {third}");

    // let third: Option<&i32> = v.get(2);
    // match third {
    //     Some(third) => println!("The third element is {third}"),
    //     None => println!("There is no third element."),
    // }

    // // Iterating over elements
    // let mut v = vec![100, 32, 57];
    // for i in &mut v {
    //     *i += 50;
    // }

    // Printing a slice of a vector
    let numbers = vec![1, 2, 3, 4, 5];
    let middle: &[i32] = &numbers[1..4];
    println!("The slice is {middle:?}");

    let first_two = &numbers[..2];
    println!("The first two are {first_two:?}");

    let last_two = &numbers[numbers.len() - 2..];
    println!("The last two are {last_two:?}");
}
