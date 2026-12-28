use super::{manager::fetch_task, switch::__switch, State, Task, TaskContext};
use crate::sync::UPSafeCell;
use alloc::sync::Arc;
use lazy_static::lazy_static;
struct Processor {
    current: Option<Arc<Task>>,
    idle: TaskContext,
}
lazy_static! {
    static ref CPU: UPSafeCell<Processor> = unsafe {
        UPSafeCell::new(Processor {
            current: None,
            idle: TaskContext::zero_init(),
        })
    };
}
pub fn current_task() -> Arc<Task> {
    CPU.exclusive_access().current.as_ref().unwrap().clone()
}
pub fn take_current() -> Arc<Task> {
    CPU.exclusive_access().current.take().unwrap()
}
pub fn schedule(old: *mut TaskContext) {
    let cpu = CPU.exclusive_access();
    let idle = &cpu.idle as *const TaskContext;
    drop(cpu);
    unsafe {
        __switch(old, idle);
    }
}
pub fn run_tasks() -> ! {
    loop {
        let Some(task) = fetch_task() else {
            panic!("no ready task")
        };
        let mut inner = task.inner.exclusive_access();
        assert_eq!(inner.state, State::Ready);
        inner.state = State::Running;
        let next = &inner.cx as *const TaskContext;
        drop(inner);
        let mut cpu = CPU.exclusive_access();
        cpu.current = Some(task);
        let idle = &mut cpu.idle as *mut TaskContext;
        drop(cpu);
        unsafe {
            __switch(idle, next);
        }
    }
}
