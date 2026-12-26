//! Given a list of integers, use a vector and return the median (when sorted,
//! the value in the middle position) and mode (the value that occurs most
//! often; a hash map will be helpful here) of the list.

fn main() {
    let numbers: [i32; 5] = [5, 2, 9, 2, 7];
    match (find_median(&numbers), find_mode(&numbers)) {
        (Some(median), Some(mode)) => println!("Median: {median}, Mode: {mode}"),
        _ => println!("The list is empty."),
    }
}

fn find_median(numbers: &[i32]) -> Option<f64> {
    if numbers.is_empty() {
        return None;
    }

    let mut sorted_numbers = numbers.to_vec();
    sorted_numbers.sort();
    let len = sorted_numbers.len();
    if len % 2 == 0 {
        let mid1 = sorted_numbers[len / 2 - 1];
        let mid2 = sorted_numbers[len / 2];
        Some((mid1 + mid2) as f64 / 2.0)
    } else {
        Some(sorted_numbers[len / 2] as f64)
    }
}

fn find_mode(numbers: &[i32]) -> Option<i32> {
    use std::collections::HashMap;
    let mut occurrences = HashMap::new();
    for &number in numbers {
        *occurrences.entry(number).or_insert(0) += 1;
    }

    let mut mode = None;
    let mut max_count = 0;
    for (&number, &count) in &occurrences {
        if count > max_count {
            max_count = count;
            mode = Some(number);
        }
    }
    mode
}
