#![no_std]
#![feature(linkage)]

#[macro_use]
pub mod console;
mod lang_items;
mod syscall;

pub use syscall::{sys_exit, sys_write, sys_yield};

/// Milliseconds from the platform timer epoch, not calendar time.
pub fn get_time() -> isize {
    syscall::sys_get_time()
}

pub fn yield_() -> isize {
    sys_yield()
}

pub fn write(fd: usize, buffer: &[u8]) -> isize {
    sys_write(fd, buffer)
}

pub fn exit(exit_code: i32) -> isize {
    sys_exit(exit_code)
}

fn clear_bss() {
    unsafe extern "C" {
        fn start_bss();
        fn end_bss();
    }
    let start = start_bss as *const () as usize;
    let end = end_bss as *const () as usize;
    for address in start..end {
        unsafe { (address as *mut u8).write_volatile(0) };
    }
}

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
pub extern "C" fn _start() -> ! {
    clear_bss();
    exit(main());
    panic!("user exit syscall returned");
}

#[linkage = "weak"]
#[unsafe(no_mangle)]
fn main() -> i32 {
    panic!("Cannot find main!");
}
