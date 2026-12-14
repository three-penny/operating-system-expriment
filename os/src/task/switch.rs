use super::TaskContext;
core::arch::global_asm!(include_str!("switch.S"));
unsafe extern "C" {
    pub fn __switch(current: *mut TaskContext, next: *const TaskContext);
}
