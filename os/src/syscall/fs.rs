const FD_STDOUT: usize = 1;
const APP_BASE_ADDRESS: usize = 0x8040_0000;
const APP_SIZE_LIMIT: usize = 0x2_0000;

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
        buffer_start >= APP_BASE_ADDRESS && buffer_end <= APP_BASE_ADDRESS + APP_SIZE_LIMIT,
        "sys_write buffer is outside the application memory area"
    );
    let bytes = unsafe { core::slice::from_raw_parts(buffer, len) };
    let text = core::str::from_utf8(bytes).unwrap_or("<invalid UTF-8>");
    print!("{text}");
    len as isize
}
