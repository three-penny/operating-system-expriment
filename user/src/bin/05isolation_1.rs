#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

use core::ptr::{addr_of_mut, read_volatile, write_volatile};
use user_lib::get_time;
#[repr(C, align(4096))]
struct Data([u64; 512]);
static mut PRIVATE: Data = Data([0;512]);
#[unsafe(no_mangle)]
fn main() -> i32 {
    let ptr = addr_of_mut!(PRIVATE).cast::<u64>();
    let stack = [0x12345678u64;32];
    unsafe {
        for i in 0..512 { assert_eq!(read_volatile(ptr.add(i)), 0); write_volatile(ptr.add(i), 43605 + i as u64); }
    }
    let start = get_time();
    while get_time() - start < 150 {
        unsafe { for i in 0..512 { assert_eq!(read_volatile(ptr.add(i)), 43605 + i as u64); } }
        assert!(core::hint::black_box(&stack).iter().all(|v| *v == 0x12345678));
    }
    println!("isolation_1: private_va={:#x} tag={:#x}", ptr as usize, 43605);
    println!("Test isolation_1 OK!");
    0
}
