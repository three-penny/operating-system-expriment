#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

unsafe fn raw_write(ptr: usize, len: usize) -> isize {
    let result: isize;
    core::arch::asm!("ecall", inlateout("a0") 1usize => result,
        in("a1") ptr, in("a2") len, in("a7") 64usize);
    result
}
#[unsafe(no_mangle)]
fn main() -> i32 {
    unsafe {
        assert_eq!(raw_write(usize::MAX-2, 8), -1);
        assert_eq!(raw_write(0x40000000, 16), -1);
        assert_eq!(raw_write(usize::MAX-8191, 16), -1);
        assert_eq!(raw_write(1usize << 39, 16), -1);
    }
    println!("Test bad_buffer OK!");
    0
}
