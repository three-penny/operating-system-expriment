mod context;

use core::arch::global_asm;
use riscv::register::{
    scause::{self, Exception, Interrupt, Trap},
    sie, stval, stvec,
    stvec::TrapMode,
};

use crate::syscall::syscall;
use crate::task::{current_task_id, exit_current_and_run_next, suspend_current_and_run_next};
use crate::timer::{record_interrupt, set_next_trigger};

global_asm!(include_str!("trap.S"));

pub use context::TrapContext;

pub fn init() {
    unsafe extern "C" {
        fn __alltraps();
    }
    unsafe { stvec::write(__alltraps as *const () as usize, TrapMode::Direct) };
}

pub fn enable_timer_interrupt() {
    unsafe { sie::set_stimer() };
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
        Trap::Exception(
            Exception::StoreFault
            | Exception::StorePageFault
            | Exception::LoadFault
            | Exception::LoadPageFault
            | Exception::InstructionFault
            | Exception::InstructionPageFault,
        ) => {
            println!(
                "[kernel] PageFault in application, core dumped (stval={:#x}).",
                value
            );
            exit_current_and_run_next();
        }
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next();
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            // An interrupt resumes the interrupted instruction: do not advance sepc.
            set_next_trigger();
            record_interrupt(current_task_id());
            suspend_current_and_run_next();
        }
        _ => panic!("Unsupported trap {:?}, stval = {value:#x}!", cause.cause()),
    }
    context
}
