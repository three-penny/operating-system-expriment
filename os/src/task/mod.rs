mod context;
mod manager;
mod pid;
mod processor;
mod switch;
mod task;
use crate::trap::TrapContext;
use alloc::sync::Arc;
pub use context::TaskContext;
use lazy_static::lazy_static;
pub use manager::add_task;
pub use processor::{current_task, run_tasks};
pub use task::{State, Task};

lazy_static! {
    static ref INIT: Arc<Task> = Task::new(crate::loader::by_name("initproc").unwrap());
}
pub fn start_init() {
    println!("[kernel] starting initproc, PID={}", INIT.stack.pid);
    add_task(INIT.clone());
}
pub fn current_task_id() -> usize {
    current_task().stack.pid
}
pub fn current_user_token() -> usize {
    current_task().inner.exclusive_access().memory().token()
}
pub fn current_trap_cx() -> &'static mut TrapContext {
    let ptr = current_task().inner.exclusive_access().trap() as *mut TrapContext;
    // No references to the trap frame survive a system call or an exec.
    unsafe { &mut *ptr }
}
pub fn suspend_current_and_run_next() {
    let task = processor::take_current();
    let mut inner = task.inner.exclusive_access();
    inner.state = State::Ready;
    let cx = &mut inner.cx as *mut TaskContext;
    drop(inner);
    add_task(task);
    processor::schedule(cx);
}
pub fn exit_current_and_run_next(code: i32) -> ! {
    let task = processor::take_current();
    assert!(!Arc::ptr_eq(&task, &INIT), "initproc exited");
    let mut inner = task.inner.exclusive_access();
    inner.state = State::Zombie;
    inner.exit_code = code;
    inner.space.take();
    for child in inner.children.drain(..) {
        child.inner.exclusive_access().parent = Arc::downgrade(&INIT);
        INIT.inner.exclusive_access().children.push(child);
    }
    drop(inner);
    drop(task);
    let mut unused = TaskContext::zero_init();
    processor::schedule(&mut unused);
    unreachable!()
}
