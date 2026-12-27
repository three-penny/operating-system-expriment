#![no_std]
#![no_main]

extern crate alloc;
#[macro_use]
extern crate user_lib;

use alloc::string::String;
use user_lib::console::getchar;
use user_lib::{exec, fork, waitpid};

const MAX_COMMAND_LEN: usize = 255;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("Rust user shell");
    let mut line = String::new();
    print!(">> ");
    loop {
        let c = getchar();
        match c {
            b'\n' | b'\r' => {
                println!();
                if !line.is_empty() {
                    // The kernel reads a NUL-terminated application name.
                    line.push('\0');
                    let pid = fork();
                    if pid == 0 {
                        exec(line.as_str());
                        // A successful exec never returns to this program.
                        println!("Error when executing!");
                        return -4;
                    } else if pid < 0 {
                        println!("Error when forking!");
                    } else {
                        let mut exit_code = 0;
                        let exit_pid = waitpid(pid as usize, &mut exit_code);
                        assert_eq!(pid, exit_pid);
                        println!("Shell: Process {} exited with code {}", pid, exit_code);
                    }
                    line.clear();
                }
                print!(">> ");
            }
            0x08 | 0x7f => {
                if line.pop().is_some() {
                    print!("\x08 \x08");
                }
            }
            b' '..=b'~' if line.len() < MAX_COMMAND_LEN => {
                line.push(c as char);
                print!("{}", c as char);
            }
            _ => {}
        }
    }
}
