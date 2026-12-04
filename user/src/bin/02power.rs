#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

const SIZE: usize = 10;
const BASE: u32 = 3;
const STEPS: usize = 100_000;
const MODULUS: u32 = 10_007;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut values = [0u32; SIZE];
    let mut index = 0;
    values[index] = 1;
    for step in 1..=STEPS {
        let previous = values[index];
        index = (index + 1) % SIZE;
        values[index] = previous * BASE % MODULUS;
        if step % 10_000 == 0 {
            println!("{}^{}={}", BASE, step, values[index]);
        }
    }
    println!("Test power OK!");
    0
}
