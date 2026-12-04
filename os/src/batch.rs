use core::arch::asm;
use core::cell::UnsafeCell;

use lazy_static::lazy_static;
use spin::Mutex;

use crate::sbi::shutdown;
use crate::trap::TrapContext;

const MAX_APP_NUM: usize = 16;
const APP_BASE_ADDRESS: usize = 0x8040_0000;
const APP_SIZE_LIMIT: usize = 0x2_0000;
const USER_STACK_SIZE: usize = 4096 * 2;
const KERNEL_STACK_SIZE: usize = 4096 * 2;

#[repr(align(4096))]
struct KernelStack(UnsafeCell<[u8; KERNEL_STACK_SIZE]>);

#[repr(align(4096))]
struct UserStack(UnsafeCell<[u8; USER_STACK_SIZE]>);

// The batch kernel runs on one hart and accesses each stack sequentially.
unsafe impl Sync for KernelStack {}
unsafe impl Sync for UserStack {}

static KERNEL_STACK: KernelStack = KernelStack(UnsafeCell::new([0; KERNEL_STACK_SIZE]));
static USER_STACK: UserStack = UserStack(UnsafeCell::new([0; USER_STACK_SIZE]));

pub fn is_user_buffer(start: usize, end: usize) -> bool {
    let app_end = APP_BASE_ADDRESS + APP_SIZE_LIMIT;
    let stack_start = USER_STACK.0.get() as usize;
    let stack_end = stack_start + USER_STACK_SIZE;
    (start >= APP_BASE_ADDRESS && end <= app_end) || (start >= stack_start && end <= stack_end)
}

impl KernelStack {
    fn top(&self) -> usize {
        self.0.get() as usize + KERNEL_STACK_SIZE
    }

    fn push_context(&self, context: TrapContext) -> *mut TrapContext {
        let context_ptr = (self.top() - core::mem::size_of::<TrapContext>()) as *mut TrapContext;
        unsafe { context_ptr.write(context) };
        context_ptr
    }
}

impl UserStack {
    fn top(&self) -> usize {
        self.0.get() as usize + USER_STACK_SIZE
    }
}

struct AppManager {
    num_app: usize,
    current_app: usize,
    app_start: [usize; MAX_APP_NUM + 1],
}

impl AppManager {
    fn new() -> Self {
        unsafe extern "C" {
            fn _num_app();
        }
        let table = _num_app as *const () as *const usize;
        let num_app = unsafe { table.read_volatile() };
        assert!(num_app <= MAX_APP_NUM, "too many applications: {num_app}");
        let raw = unsafe { core::slice::from_raw_parts(table.add(1), num_app + 1) };
        let mut app_start = [0; MAX_APP_NUM + 1];
        app_start[..=num_app].copy_from_slice(raw);
        Self {
            num_app,
            current_app: 0,
            app_start,
        }
    }

    fn print_info(&self) {
        println!("[kernel] num_app = {}", self.num_app);
        for index in 0..self.num_app {
            println!(
                "[kernel] app_{} [{:#x}, {:#x})",
                index,
                self.app_start[index],
                self.app_start[index + 1]
            );
        }
    }

    fn take_next(&mut self) -> Option<(usize, usize)> {
        if self.current_app >= self.num_app {
            return None;
        }
        let index = self.current_app;
        self.current_app += 1;
        Some((self.app_start[index], self.app_start[index + 1]))
    }
}

lazy_static! {
    static ref APP_MANAGER: Mutex<AppManager> = Mutex::new(AppManager::new());
}

pub fn init() {
    APP_MANAGER.lock().print_info();
}

pub fn run_next_app() -> ! {
    let (start, end) = match APP_MANAGER.lock().take_next() {
        Some(range) => range,
        None => {
            println!("[kernel] All applications completed!");
            shutdown();
        }
    };
    let app_len = end - start;
    assert!(
        app_len <= APP_SIZE_LIMIT,
        "application image is too large: {app_len} bytes"
    );
    println!(
        "[kernel] Loading app_{} ({} bytes)",
        APP_MANAGER.lock().current_app - 1,
        app_len
    );

    unsafe {
        asm!("fence.i", options(nostack));
        for address in APP_BASE_ADDRESS..APP_BASE_ADDRESS + APP_SIZE_LIMIT {
            (address as *mut u8).write_volatile(0);
        }
        core::ptr::copy_nonoverlapping(start as *const u8, APP_BASE_ADDRESS as *mut u8, app_len);
        asm!("fence.i", options(nostack));

        unsafe extern "C" {
            fn __restore(context: usize) -> !;
        }
        let context = KERNEL_STACK.push_context(TrapContext::app_init_context(
            APP_BASE_ADDRESS,
            USER_STACK.top(),
        ));
        __restore(context as usize);
    }
}
