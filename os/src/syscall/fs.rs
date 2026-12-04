const FD_STDOUT: usize = 1;

pub fn sys_write(fd: usize, buffer: *const u8, len: usize) -> isize {
    if fd != FD_STDOUT {
        panic!("Unsupported file descriptor in sys_write: {fd}");
    }
    if len == 0 {
        return 0;
    }
    let buffer_start = buffer as usize;
    let buffer_end = buffer_start
        .checked_add(len)
        .expect("sys_write buffer address overflow");
    assert!(
        crate::loader::is_user_buffer(crate::task::current_task_id(), buffer_start, buffer_end),
        "sys_write buffer is outside application memory and user stack"
    );
    let bytes = unsafe { core::slice::from_raw_parts(buffer, len) };
    let text = core::str::from_utf8(bytes).unwrap_or("<invalid UTF-8>");
    print!("{text}");
    len as isize
}
