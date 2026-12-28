use crate::{
    config::kernel_stack_position,
    mm::{MapPermission, VirtAddr, KERNEL_SPACE},
    sync::UPSafeCell,
};
use alloc::vec::Vec;
use lazy_static::lazy_static;

#[derive(Default)]
struct PidAllocator {
    next: usize,
    recycled: Vec<usize>,
}
lazy_static! {
    static ref IDS: UPSafeCell<PidAllocator> = unsafe { UPSafeCell::new(PidAllocator::default()) };
}
pub struct KernelStack {
    pub pid: usize,
    pub top: usize,
}
impl KernelStack {
    pub fn new() -> Self {
        let mut ids = IDS.exclusive_access();
        let pid = ids.recycled.pop().unwrap_or_else(|| {
            let n = ids.next;
            ids.next += 1;
            n
        });
        drop(ids);
        let (bottom, top) = kernel_stack_position(pid);
        KERNEL_SPACE.exclusive_access().insert_framed_area(
            VirtAddr(bottom),
            VirtAddr(top),
            MapPermission::R | MapPermission::W,
        );
        unsafe {
            core::arch::asm!("sfence.vma");
        }
        Self { pid, top }
    }
}
impl Drop for KernelStack {
    fn drop(&mut self) {
        let (bottom, _) = kernel_stack_position(self.pid);
        KERNEL_SPACE
            .exclusive_access()
            .remove_area(VirtAddr(bottom).floor());
        unsafe {
            core::arch::asm!("sfence.vma");
        }
        IDS.exclusive_access().recycled.push(self.pid);
    }
}
