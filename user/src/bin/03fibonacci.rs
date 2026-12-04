#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut previous = 0u32;
    let mut current = 1u32;
    println!("Fibonacci sequence:");
    println!("F(0) = {}", previous);
    println!("F(1) = {}", current);

    for index in 2..=20 {
        let next = previous + current;
        previous = current;
        current = next;
        println!("F({}) = {}", index, current);
    }

    println!("Fibonacci(20) = {}", current);
    assert!(current == 6765);
    0
}
