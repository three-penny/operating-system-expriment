use crate::config::MAX_APP_NUM;
pub fn get_num_app() -> usize {
    unsafe extern "C" { fn _num_app(); }
    let count = unsafe { (_num_app as *const () as *const usize).read_volatile() };
    assert!((1..=MAX_APP_NUM).contains(&count)); count
}
pub fn get_app_data(id: usize) -> &'static [u8] {
    unsafe extern "C" { fn _num_app(); }
    let count = get_num_app(); assert!(id < count);
    let base = _num_app as *const () as *const usize;
    let starts = unsafe { core::slice::from_raw_parts(base.add(1), count + 1) };
    let len = starts[id+1].checked_sub(starts[id]).unwrap();
    unsafe { core::slice::from_raw_parts(starts[id] as *const u8, len) }
}
