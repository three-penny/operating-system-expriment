use core::arch::global_asm;

global_asm!(include_str!("switch.S"));

unsafe extern "C" {
    pub fn __switch(current_task_cx_ptr2: *mut usize, next_task_cx_ptr2: *const usize);
}
