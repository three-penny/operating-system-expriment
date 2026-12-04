use core::arch::asm;
use core::cell::UnsafeCell;

use crate::config::*;
use crate::task::TaskContext;
use crate::trap::TrapContext;

#[repr(align(4096))]
struct KernelStack(UnsafeCell<[u8; KERNEL_STACK_SIZE]>);
#[repr(align(4096))]
struct UserStack(UnsafeCell<[u8; USER_STACK_SIZE]>);

// Single hart, cooperative scheduling: only the running task uses its stacks.
// UnsafeCell keeps writable stack memory out of immutable Rust storage.
unsafe impl Sync for KernelStack {}
unsafe impl Sync for UserStack {}

static KERNEL_STACK: [KernelStack; MAX_APP_NUM] =
    [const { KernelStack(UnsafeCell::new([0; KERNEL_STACK_SIZE])) }; MAX_APP_NUM];
static USER_STACK: [UserStack; MAX_APP_NUM] =
    [const { UserStack(UnsafeCell::new([0; USER_STACK_SIZE])) }; MAX_APP_NUM];

pub fn get_base_i(app_id: usize) -> usize {
    assert!(app_id < MAX_APP_NUM);
    APP_BASE_ADDRESS + app_id * APP_SIZE_LIMIT
}

pub fn get_num_app() -> usize {
    unsafe extern "C" {
        fn _num_app();
    }
    let count = unsafe { (_num_app as *const () as *const usize).read_volatile() };
    assert!(
        (1..=MAX_APP_NUM).contains(&count),
        "invalid application count: {count}"
    );
    count
}

pub fn load_apps() {
    unsafe extern "C" {
        fn _num_app();
        fn ekernel();
    }
    assert!(
        (ekernel as *const () as usize) <= APP_BASE_ADDRESS,
        "kernel overlaps application slots"
    );
    let num_app = get_num_app();
    let table = _num_app as *const () as *const usize;
    let starts = unsafe { core::slice::from_raw_parts(table.add(1), num_app + 1) };
    println!("[kernel] num_app = {}", num_app);
    for i in 0..num_app {
        let length = starts[i + 1]
            .checked_sub(starts[i])
            .expect("invalid app boundaries");
        assert!(
            length > 0 && length <= APP_SIZE_LIMIT,
            "invalid app size: {length}"
        );
        let base = get_base_i(i);
        unsafe {
            core::ptr::write_bytes(base as *mut u8, 0, APP_SIZE_LIMIT);
            core::ptr::copy_nonoverlapping(starts[i] as *const u8, base as *mut u8, length);
        }
        println!(
            "[kernel] Loaded app_{} at {:#x} ({} bytes)",
            i, base, length
        );
    }
    // Instruction fetch must observe the code copied above.
    unsafe { asm!("fence.i", options(nostack)) };
}

pub fn is_user_buffer(app_id: usize, start: usize, end: usize) -> bool {
    if app_id >= get_num_app() || start > end {
        return false;
    }
    let base = get_base_i(app_id);
    let stack = USER_STACK[app_id].0.get() as usize;
    (start >= base && end <= base + APP_SIZE_LIMIT)
        || (start >= stack && end <= stack + USER_STACK_SIZE)
}

pub fn init_app_cx(app_id: usize) -> usize {
    assert!(app_id < get_num_app());
    let kernel_top = KERNEL_STACK[app_id].0.get() as usize + KERNEL_STACK_SIZE;
    let user_top = USER_STACK[app_id].0.get() as usize + USER_STACK_SIZE;
    let trap_ptr = (kernel_top - core::mem::size_of::<TrapContext>()) as *mut TrapContext;
    let task_ptr = (trap_ptr as usize - core::mem::size_of::<TaskContext>()) as *mut TaskContext;
    unsafe {
        trap_ptr.write(TrapContext::app_init_context(get_base_i(app_id), user_top));
        task_ptr.write(TaskContext::goto_restore());
    }
    task_ptr as usize
}
