use crate::{
    loader::by_name,
    mm::{MemorySet, PTEFlags, VirtAddr},
    task::{
        add_task, current_task, current_task_id, exit_current_and_run_next,
        suspend_current_and_run_next, State,
    },
};
use alloc::string::String;
pub fn sys_get_time() -> isize {
    crate::timer::get_time_ms() as isize
}
pub fn sys_exit(code: i32) -> ! {
    exit_current_and_run_next(code)
}
pub fn sys_yield() -> isize {
    suspend_current_and_run_next();
    0
}
pub fn sys_getpid() -> isize {
    current_task_id() as isize
}
pub fn sys_fork() -> isize {
    let child = current_task().fork();
    let pid = child.stack.pid;
    add_task(child);
    pid as isize
}
fn user_addr(space: &MemorySet, addr: usize, mode: PTEFlags) -> Option<usize> {
    let va = VirtAddr(addr);
    if !va.canonical() {
        return None;
    }
    let pte = space.translate(va.floor())?;
    if !pte.flags().contains(mode | PTEFlags::U) {
        return None;
    }
    Some(pte.ppn().0 * crate::config::PAGE_SIZE + va.page_offset())
}
fn read_name(space: &MemorySet, ptr: usize) -> Option<String> {
    let mut name = String::new();
    for i in 0..256 {
        let addr = user_addr(space, ptr.checked_add(i)?, PTEFlags::R)?;
        let c = unsafe { (addr as *const u8).read() };
        if c == 0 {
            return Some(name);
        }
        if !c.is_ascii() {
            return None;
        }
        name.push(c as char);
    }
    None
}
pub fn sys_exec(ptr: usize) -> isize {
    let task = current_task();
    let name = read_name(task.inner.exclusive_access().memory(), ptr);
    let Some(elf) = name.as_deref().and_then(by_name) else {
        return -1;
    };
    task.exec(elf);
    0
}
pub fn sys_waitpid(pid: isize, out: usize) -> isize {
    let task = current_task();
    let mut inner = task.inner.exclusive_access();
    let mut result = -1;
    for (i, child) in inner.children.iter().enumerate() {
        if pid != -1 && pid != child.stack.pid as isize {
            continue;
        }
        let state = child.inner.exclusive_access();
        if state.state != State::Zombie {
            result = -2;
            continue;
        }
        let bytes = state.exit_code.to_ne_bytes();
        drop(state);
        let mut dest = [0usize; 4];
        for (index, slot) in dest.iter_mut().enumerate() {
            let Some(p) = out
                .checked_add(index)
                .and_then(|addr| user_addr(inner.memory(), addr, PTEFlags::W))
            else {
                return -1;
            };
            *slot = p;
        }
        for (p, b) in dest.into_iter().zip(bytes) {
            unsafe {
                (p as *mut u8).write(b);
            }
        }
        let reaped = inner.children.remove(i);
        return reaped.stack.pid as isize;
    }
    result
}
