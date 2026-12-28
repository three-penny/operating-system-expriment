mod context;
pub use context::TrapContext;
use core::arch::{asm, global_asm};
use riscv::register::{scause::{self, Exception, Interrupt, Trap}, stval, stvec, stvec::TrapMode, sie};
use crate::{config::{TRAMPOLINE, TRAP_CONTEXT}, syscall::syscall,
    task::{current_trap_cx, current_user_token, current_task_id, exit_current_and_run_next, suspend_current_and_run_next},
    timer::{set_next_trigger, record_interrupt}};
global_asm!(include_str!("trap.S"));
pub fn init() { set_kernel_trap_entry(); }
fn set_kernel_trap_entry() {
    unsafe { stvec::write(trap_from_kernel as *const () as usize, TrapMode::Direct); }
}
pub fn enable_timer_interrupt() { unsafe { sie::set_stimer(); } }
#[unsafe(no_mangle)]
pub fn trap_handler() -> ! {
    set_kernel_trap_entry();
    let cause = scause::read().cause();
    match cause {
        Trap::Exception(Exception::UserEnvCall) => {
            let (id, args) = {
                let cx = current_trap_cx(); cx.sepc += 4;
                (cx.x[17], [cx.x[10], cx.x[11], cx.x[12]])
            };
            let result = syscall(id, args);
            current_trap_cx().x[10] = result as usize;
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger(); record_interrupt(current_task_id()); suspend_current_and_run_next();
        }
        Trap::Exception(Exception::StoreFault | Exception::StorePageFault |
            Exception::LoadFault | Exception::LoadPageFault |
            Exception::InstructionFault | Exception::InstructionPageFault | Exception::IllegalInstruction) => {
            println!("[kernel] task {} fault {:?}, stval={:#x}, sepc={:#x}; terminated",
                current_task_id(), cause, stval::read(), current_trap_cx().sepc);
            exit_current_and_run_next(-2);
        }
        _ => panic!("unsupported trap {:?}", cause),
    }
    trap_return()
}
#[unsafe(no_mangle)]
pub fn trap_return() -> ! {
    unsafe extern "C" { fn __alltraps(); fn __restore(); }
    let restore = TRAMPOLINE + __restore as *const () as usize - __alltraps as *const () as usize;
    let token = current_user_token();
    unsafe {
        stvec::write(TRAMPOLINE, TrapMode::Direct);
        asm!("fence.i", "jr {entry}", entry=in(reg) restore, in("a0") TRAP_CONTEXT, in("a1") token, options(noreturn));
    }
}
#[unsafe(no_mangle)]
pub fn trap_from_kernel() -> ! {
    panic!("kernel trap {:?}, stval={:#x}, sepc={:#x}", scause::read().cause(), stval::read(), riscv::register::sepc::read());
}
