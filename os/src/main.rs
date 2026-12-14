#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

extern crate alloc;

#[macro_use]
mod console;
mod config;
mod lang_items;
mod loader;
mod mm;
mod sync;
mod sbi;
mod syscall;
mod task;
mod timer;
mod trap;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!(concat!(env!("OUT_DIR"), "/link_app.S")));

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }
    let start = sbss as *const () as usize;
    let end = ebss as *const () as usize;
    for address in start..end {
        unsafe { (address as *mut u8).write_volatile(0) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> ! {
    clear_bss();
    println!("[Kernel] Hello, world!");
    println!("[kernel] Lab6 memory management | 24301048 余欣泽");
    mm::init();
    // Memory subsystem bring-up: fixed lab5 app slots overlap the 3 MiB heap.
    // Resume applications only after ELF address spaces are integrated.
    sbi::shutdown();
}
