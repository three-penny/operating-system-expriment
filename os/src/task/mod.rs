mod context;
mod switch;
mod task;

use core::cell::RefCell;
use lazy_static::lazy_static;

use crate::config::MAX_APP_NUM;
use crate::loader::{get_num_app, init_app_cx};
use switch::__switch;
use task::{TaskControlBlock, TaskStatus};

pub use context::TaskContext;

struct TaskManager {
    num_app: usize,
    inner: RefCell<TaskManagerInner>,
}

struct TaskManagerInner {
    tasks: [TaskControlBlock; MAX_APP_NUM],
    current_task: usize,
}

// Single hart; S-mode interrupts stay disabled while executing kernel code.
// Timer interrupts preempt U-mode only. Never hold a RefCell borrow across
// __switch: another task may enter the scheduler.
unsafe impl Sync for TaskManager {}

lazy_static! {
    static ref TASK_MANAGER: TaskManager = {
        let num_app = get_num_app();
        let mut tasks = [TaskControlBlock {
            task_cx_ptr: 0,
            task_status: TaskStatus::UnInit,
        }; MAX_APP_NUM];
        for (i, task) in tasks.iter_mut().enumerate().take(num_app) {
            task.task_cx_ptr = init_app_cx(i);
            task.task_status = TaskStatus::Ready;
        }
        TaskManager {
            num_app,
            inner: RefCell::new(TaskManagerInner {
                tasks,
                current_task: 0,
            }),
        }
    };
}

impl TaskManager {
    fn run_first_task(&self) -> ! {
        let next = {
            let mut inner = self.inner.borrow_mut();
            inner.tasks[0].task_status = TaskStatus::Running;
            inner.tasks[0].get_task_cx_ptr2()
        };
        let mut unused = 0usize;
        unsafe { __switch(&mut unused, next) };
        unreachable!("boot context must never be resumed");
    }

    fn mark_current(&self, status: TaskStatus) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;
        inner.tasks[current].task_status = status;
    }

    fn run_next_task(&self) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;
        // Include current at the end, so a sole Ready task can yield to itself.
        let next = (1..=self.num_app)
            .map(|offset| (current + offset) % self.num_app)
            .find(|&id| inner.tasks[id].task_status == TaskStatus::Ready);
        if let Some(next) = next {
            inner.tasks[next].task_status = TaskStatus::Running;
            inner.current_task = next;
            if current == next {
                return;
            }
            let current_ptr = inner.tasks[current].get_task_cx_ptr2();
            let next_ptr = inner.tasks[next].get_task_cx_ptr2();
            drop(inner);
            unsafe { __switch(current_ptr, next_ptr) };
        } else {
            assert!(inner.tasks[..self.num_app]
                .iter()
                .all(|t| t.task_status == TaskStatus::Exited));
            drop(inner);
            crate::timer::print_statistics(self.num_app);
            println!("[kernel] All applications completed!");
            crate::sbi::shutdown();
        }
    }
}

pub fn run_first_task() -> ! {
    TASK_MANAGER.run_first_task()
}

pub fn current_task_id() -> usize {
    TASK_MANAGER.inner.borrow().current_task
}

pub fn suspend_current_and_run_next() {
    TASK_MANAGER.mark_current(TaskStatus::Ready);
    TASK_MANAGER.run_next_task();
}

pub fn exit_current_and_run_next() -> ! {
    TASK_MANAGER.mark_current(TaskStatus::Exited);
    TASK_MANAGER.run_next_task();
    unreachable!("an exited task must never be resumed");
}
