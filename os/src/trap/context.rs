use core::arch::asm;

#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sstatus: usize,
    pub sepc: usize,
}

impl TrapContext {
    pub fn app_init_context(entry: usize, user_sp: usize) -> Self {
        let mut status: usize;
        unsafe { asm!("csrr {}, sstatus", out(reg) status, options(nomem, nostack)) };
        status &= !(1 << 8); // SPP=0 selects U-mode when __restore executes sret.
        status &= !(1 << 1); // Keep SIE=0 throughout kernel context restoration.
        status |= 1 << 5; // SPIE=1: sret restores interrupt enable state.
        let mut context = Self {
            x: [0; 32],
            sstatus: status,
            sepc: entry,
        };
        context.x[2] = user_sp;
        context
    }
}
