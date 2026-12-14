#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

#[repr(C, align(4096))]
struct Buffer([u8;8192]);
static mut BUFFER: Buffer = Buffer([0;8192]);
#[unsafe(no_mangle)]
fn main() -> i32 {
    let base = core::ptr::addr_of_mut!(BUFFER).cast::<u8>();
    let message = "跨页输出 OK!\n".as_bytes();
    unsafe {
        let start = base.add(4095);
        core::ptr::copy_nonoverlapping(message.as_ptr(), start, message.len());
        let bytes = core::slice::from_raw_parts(start, message.len());
        assert_eq!(user_lib::write(1, bytes), message.len() as isize);
    }
    println!("Test cross_page OK!");
    0
}
