mod context;
mod switch;
mod task;
pub use context::TaskContext;
use task::{TaskControlBlock, TaskStatus};
use switch::__switch;
use crate::{loader::{get_num_app, get_app_data}, sync::UPSafeCell, trap::TrapContext};
use alloc::vec::Vec;
use lazy_static::lazy_static;
struct TaskManager { inner: UPSafeCell<TaskManagerInner> }
struct TaskManagerInner { tasks: Vec<TaskControlBlock>, current: usize }
lazy_static! {
    static ref TASK_MANAGER: TaskManager = {
        let mut tasks = Vec::new();
        for id in 0..get_num_app() { tasks.push(TaskControlBlock::new(get_app_data(id), id)); }
        TaskManager { inner: unsafe { UPSafeCell::new(TaskManagerInner { tasks, current: 0 }) } }
    };
}
pub fn run_first_task() -> ! {
    let next = {
        let mut inner = TASK_MANAGER.inner.exclusive_access();
        inner.tasks[0].task_status = TaskStatus::Running;
        &inner.tasks[0].task_cx as *const TaskContext
    };
    let mut unused = TaskContext::zero_init();
    unsafe { __switch(&mut unused, next); }
    unreachable!()
}
pub fn current_task_id() -> usize { TASK_MANAGER.inner.exclusive_access().current }
pub fn current_user_token() -> usize {
    let inner = TASK_MANAGER.inner.exclusive_access();
    inner.tasks[inner.current].memory_set.token()
}
// Trap context is exclusively accessed by this task while kernel interrupts are off.
pub fn current_trap_cx() -> &'static mut TrapContext {
    let ppn = {
        let inner = TASK_MANAGER.inner.exclusive_access(); inner.tasks[inner.current].trap_cx_ppn
    };
    unsafe { ppn.get_mut() }
}
fn schedule(status: TaskStatus) {
    let mut inner = TASK_MANAGER.inner.exclusive_access();
    let current = inner.current;
    inner.tasks[current].task_status = status;
    let count = inner.tasks.len();
    let next = (1..=count).map(|n| (current+n)%count).find(|&id| inner.tasks[id].task_status == TaskStatus::Ready);
    if let Some(next) = next {
        inner.tasks[next].task_status = TaskStatus::Running;
        inner.current = next;
        if current == next { return; }
        let old = &mut inner.tasks[current].task_cx as *mut TaskContext;
        let new = &inner.tasks[next].task_cx as *const TaskContext;
        drop(inner);
        unsafe { __switch(old, new); }
    } else {
        assert!(inner.tasks.iter().all(|t| t.task_status == TaskStatus::Exited));
        drop(inner);
        crate::timer::print_statistics(count);
        println!("[kernel] All applications completed!");
        crate::sbi::shutdown();
    }
}
pub fn suspend_current_and_run_next() { schedule(TaskStatus::Ready); }
pub fn exit_current_and_run_next() -> ! { schedule(TaskStatus::Exited); unreachable!() }
