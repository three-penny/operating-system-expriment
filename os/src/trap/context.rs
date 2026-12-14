use core::arch::asm;
#[repr(C)]
pub struct TrapContext {
    pub x: [usize;32], pub sstatus: usize, pub sepc: usize,
    pub kernel_satp: usize, pub kernel_sp: usize, pub trap_handler: usize,
}
impl TrapContext {
    pub fn app_init_context(entry: usize, sp: usize, kernel_satp: usize, kernel_sp: usize, trap_handler: usize) -> Self {
        let mut status: usize;
        unsafe { asm!("csrr {}, sstatus", out(reg) status); }
        status &= !((1 << 8) | (1 << 1) | (1 << 18));
        status |= 1 << 5;
        let mut result = Self { x: [0;32], sstatus: status, sepc: entry, kernel_satp, kernel_sp, trap_handler };
        result.x[2] = sp; result
    }
}
const _: () = assert!(core::mem::size_of::<TrapContext>() == 37 * 8);
