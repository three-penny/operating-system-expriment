#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("EXPECT LoadPageFault: read kernel memory");
    unsafe { core::arch::asm!("li t0, 0x80200000", "ld t1, 0(t0)", out("t0") _, out("t1") _); }
    panic!("kernel read unexpectedly succeeded");
}
