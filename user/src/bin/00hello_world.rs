#![no_std]
#![no_main]

use core::arch::asm;

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("Hello, world!");
    // sret is privileged; in U-mode this intentionally raises IllegalInstruction.
    unsafe { asm!("sret") };
    0
}
