#[repr(C)]
pub struct TaskContext {
    ra: usize,
    s: [usize; 12],
}

// Keep this layout in sync with switch.S (ra followed by s0..s11).
const _: () = assert!(core::mem::size_of::<TaskContext>() == 13 * 8);

impl TaskContext {
    pub fn goto_restore() -> Self {
        unsafe extern "C" {
            fn __restore();
        }
        Self {
            ra: __restore as *const () as usize,
            s: [0; 12],
        }
    }
}
