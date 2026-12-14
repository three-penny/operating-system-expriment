use super::TaskContext;
use crate::{mm::{MemorySet, MapPermission, PhysPageNum, VirtAddr, KERNEL_SPACE},
    config::{TRAP_CONTEXT, kernel_stack_position}, trap::{TrapContext, trap_handler}};
#[derive(Copy, Clone, PartialEq)]
pub enum TaskStatus { Ready, Running, Exited }
pub struct TaskControlBlock {
    pub task_status: TaskStatus,
    pub task_cx: TaskContext,
    pub memory_set: MemorySet,
    pub trap_cx_ppn: PhysPageNum,
}
impl TaskControlBlock {
    pub fn new(elf: &[u8], id: usize) -> Self {
        let (memory_set, user_sp, entry) = MemorySet::from_elf(elf);
        let trap_cx_ppn = memory_set.translate(VirtAddr(TRAP_CONTEXT).floor()).unwrap().ppn();
        let (bottom, top) = kernel_stack_position(id);
        let kernel_satp = {
            let mut kernel = KERNEL_SPACE.exclusive_access();
            kernel.insert_framed_area(VirtAddr(bottom), VirtAddr(top), MapPermission::R | MapPermission::W);
            kernel.token()
        };
        unsafe { core::arch::asm!("sfence.vma"); }
        let cx = TrapContext::app_init_context(entry, user_sp, kernel_satp, top, trap_handler as *const () as usize);
        unsafe { *trap_cx_ppn.get_mut::<TrapContext>() = cx; }
        let entry_ppn = memory_set.translate(VirtAddr(entry).floor()).unwrap().ppn();
        println!("[kernel] Loaded app_{} entry={:#x} entry_ppn={:#x} satp={:#x}", id, entry, entry_ppn.0, memory_set.token());
        Self { task_status: TaskStatus::Ready, task_cx: TaskContext::goto_trap_return(top), memory_set, trap_cx_ppn }
    }
}
