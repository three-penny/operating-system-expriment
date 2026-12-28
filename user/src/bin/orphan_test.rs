#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;
use user_lib::{fork, getpid, sleep};
#[unsafe(no_mangle)]
fn main() -> i32 {
    let pid = fork();
    if pid == 0 {
        sleep(500);
        println!("orphan pid={} exiting with 17", getpid());
        return 17;
    }
    assert!(pid > 0);
    println!("parent pid={} leaving child {} without wait", getpid(), pid);
    0
}
