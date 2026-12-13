#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;
use user_lib::{get_time, yield_};

#[unsafe(no_mangle)]
fn main() -> i32 {
    let start = get_time();
    let wait_for = start + 3000;
    let mut previous = start;
    while get_time() < wait_for {
        assert_eq!(yield_(), 0);
        let now = get_time();
        assert!(now >= previous);
        previous = now;
    }
    let elapsed = get_time() - start;
    assert!(elapsed >= 3000);
    println!("sleep elapsed = {} ms", elapsed);
    println!("Test sleep OK!");
    0
}
