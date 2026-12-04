mod context;

use core::arch::global_asm;
use riscv::register::{
    scause::{self, Exception, Trap},
    stval, stvec,
    stvec::TrapMode,
};

use crate::batch::run_next_app;
use crate::syscall::syscall;

global_asm!(include_str!("trap.S"));

pub use context::TrapContext;

pub fn init() {
    unsafe extern "C" {
        fn __alltraps();
    }
    unsafe { stvec::write(__alltraps as *const () as usize, TrapMode::Direct) };
}

#[unsafe(no_mangle)]
pub fn trap_handler(context: &mut TrapContext) -> &mut TrapContext {
    let cause = scause::read();
    let value = stval::read();
    match cause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {
            context.sepc += 4;
            context.x[10] =
                syscall(context.x[17], [context.x[10], context.x[11], context.x[12]]) as usize;
        }
        Trap::Exception(Exception::StoreFault | Exception::StorePageFault) => {
            println!(
                "[kernel] PageFault in application, core dumped (stval={:#x}).",
                value
            );
            run_next_app();
        }
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            run_next_app();
        }
        _ => panic!("Unsupported trap {:?}, stval = {value:#x}!", cause.cause()),
    }
    context
}
