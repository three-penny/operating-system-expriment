use crate::{mm::translated_byte_buffer, task::current_user_token, sbi::console_putchar};
pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    if fd != 1 { return -1; }
    let Some(buffers) = translated_byte_buffer(current_user_token(), buf, len) else { return -1; };
    // Write bytes directly: a UTF-8 character may straddle a page boundary.
    for bytes in buffers { for byte in bytes { console_putchar(*byte as usize); } }
    len as isize
}
