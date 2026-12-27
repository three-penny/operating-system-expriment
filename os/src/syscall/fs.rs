use crate::{
    mm::{translated_byte_buffer, PTEFlags, PageTable, VirtAddr},
    sbi::{console_getchar, console_putchar},
    task::{current_user_token, suspend_current_and_run_next},
};

const FD_STDIN: usize = 0;

pub fn sys_read(fd: usize, buf: *mut u8, len: usize) -> isize {
    if fd != FD_STDIN || len != 1 {
        return -1;
    }
    // Check write permission before consuming input. sys_write only needs read access.
    let va = VirtAddr(buf as usize);
    if !va.canonical() {
        return -1;
    }
    let table = unsafe { PageTable::from_token(current_user_token()) };
    let Some(pte) = table.translate(va.floor()) else {
        return -1;
    };
    if !pte.flags().contains(PTEFlags::U | PTEFlags::W) {
        return -1;
    }

    loop {
        let c = console_getchar();
        // Legacy SBI uses -1 for no input. Some firmware returns zero.
        if c == usize::MAX || c == 0 {
            suspend_current_and_run_next();
            continue;
        }
        // The current process owns this mapping throughout the syscall.
        unsafe { pte.ppn().get_bytes_array()[va.page_offset()] = c as u8 };
        return 1;
    }
}

pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    if fd != 1 { return -1; }
    let Some(buffers) = translated_byte_buffer(current_user_token(), buf, len) else { return -1; };
    // Write bytes directly: a UTF-8 character may straddle a page boundary.
    for bytes in buffers { for byte in bytes { console_putchar(*byte as usize); } }
    len as isize
}
