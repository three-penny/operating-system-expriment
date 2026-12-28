#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;
use user_lib::{fork, getpid, sleep, waitpid};
#[unsafe(no_mangle)]
fn main() -> i32 {
    let parent = getpid();
    let mut value = 7i32;
    let cell = core::ptr::addr_of_mut!(value);
    let pid = fork();
    if pid == 0 {
        unsafe {
            cell.write_volatile(99);
        }
        assert_ne!(getpid(), parent);
        println!("child pid={} value={}", getpid(), unsafe {
            cell.read_volatile()
        });
        sleep(30);
        return 42;
    }
    assert!(pid > 0);
    let mut status = 0;
    let got = waitpid(pid as usize, &mut status);
    let after = unsafe { cell.read_volatile() };
    assert_eq!((got, status, after), (pid, 42, 7));
    assert_eq!(waitpid(pid as usize, &mut status), -1);
    println!(
        "parent pid={} reaped={} exit={} value={}",
        parent, got, status, after
    );
    println!("fork_test OK: isolated memory, second wait = -1");
    0
}
