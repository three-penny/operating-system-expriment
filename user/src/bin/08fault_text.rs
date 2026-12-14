#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("EXPECT StorePageFault: write read-only code");
    unsafe { core::arch::asm!("sd zero, 0(zero)"); }
    panic!("text write unexpectedly succeeded");
}
