#![feature(alloc_error_handler)]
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

pub fn sleep(period_ms: usize) {
    let start = get_time() as usize;
    while (get_time() as usize).wrapping_sub(start) < period_ms {
        yield_();
    }
}

pub fn write(fd: usize, buffer: &[u8]) -> isize {
    sys_write(fd, buffer)
}

pub fn exit(exit_code: i32) -> isize {
    sys_exit(exit_code)
}

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
pub extern "C" fn _start() -> ! {
    init_heap();
    exit(main());
    panic!("user exit syscall returned");
}

#[linkage = "weak"]
#[unsafe(no_mangle)]
fn main() -> i32 {
    panic!("Cannot find main!");
}

pub fn read(fd: usize, buf: &mut [u8]) -> isize {
    syscall::sys_read(fd, buf)
}

pub fn getpid() -> isize {
    syscall::sys_getpid()
}

pub fn fork() -> isize {
    syscall::sys_fork()
}

pub fn exec(path: &str) -> isize {
    syscall::sys_exec(path)
}

pub fn wait(exit_code: &mut i32) -> isize {
    loop {
        match syscall::sys_waitpid(-1, exit_code as *mut _) {
            -2 => {
                yield_();
            }
            exit_pid => return exit_pid,
        }
    }
}

pub fn waitpid(pid: usize, exit_code: &mut i32) -> isize {
    loop {
        match syscall::sys_waitpid(pid as isize, exit_code as *mut _) {
            -2 => {
                yield_();
            }
            exit_pid => return exit_pid,
        }
    }
}

use buddy_system_allocator::LockedHeap;

const USER_HEAP_SIZE: usize = 16 * 1024;
static mut HEAP_SPACE: [u8; USER_HEAP_SIZE] = [0; USER_HEAP_SIZE];

#[global_allocator]
static HEAP: LockedHeap = LockedHeap::empty();

fn init_heap() {
    unsafe {
        HEAP.lock().init(
            core::ptr::addr_of_mut!(HEAP_SPACE) as usize,
            USER_HEAP_SIZE,
        );
    }
}

#[alloc_error_handler]
fn handle_alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Heap allocation error, layout = {:?}", layout);
}
