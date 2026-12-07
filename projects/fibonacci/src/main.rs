// Generate the nth Fibonacci number.

fn main() {
    let n = 10;
    let fib_n = fibonacci(n);
    println!("The {}th Fibonacci number is: {}", n, fib_n);
}

fn fibonacci(n: u32) -> u64 {
    let mut prev: u64 = 0;
    let mut curr: u64 = 1;

    for _ in 0..n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }
    prev
}
