use super::Task;
use crate::sync::UPSafeCell;
use alloc::{collections::VecDeque, sync::Arc};
use lazy_static::lazy_static;
lazy_static! {
    static ref READY: UPSafeCell<VecDeque<Arc<Task>>> = unsafe { UPSafeCell::new(VecDeque::new()) };
}
pub fn add_task(task: Arc<Task>) {
    READY.exclusive_access().push_back(task);
}
pub fn fetch_task() -> Option<Arc<Task>> {
    READY.exclusive_access().pop_front()
}
