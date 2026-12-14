#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let start = user_lib::get_time();
    while user_lib::get_time() - start < 50 { assert_eq!(user_lib::yield_(), 0); }
    println!("Test survivor OK!");
    0
}
