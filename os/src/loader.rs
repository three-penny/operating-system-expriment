use crate::config::MAX_APP_NUM;
pub fn get_num_app() -> usize {
    unsafe extern "C" {
        fn _num_app();
    }
    let count = unsafe { (_num_app as *const () as *const usize).read_volatile() };
    assert!((1..=MAX_APP_NUM).contains(&count));
    count
}
pub fn get_app_data(id: usize) -> &'static [u8] {
    unsafe extern "C" {
        fn _num_app();
    }
    let count = get_num_app();
    assert!(id < count);
    let base = _num_app as *const () as *const usize;
    let starts = unsafe { core::slice::from_raw_parts(base.add(1), count + 1) };
    let len = starts[id + 1].checked_sub(starts[id]).unwrap();
    unsafe { core::slice::from_raw_parts(starts[id] as *const u8, len) }
}

use alloc::vec::Vec;
use lazy_static::lazy_static;
lazy_static! {
    static ref APP_NAMES: Vec<&'static str> = {
        unsafe extern "C" {
            static _app_names: u8;
        }
        let mut p = core::ptr::addr_of!(_app_names);
        let mut names = Vec::new();
        for _ in 0..get_num_app() {
            let name = unsafe { core::ffi::CStr::from_ptr(p.cast()) }
                .to_str()
                .unwrap();
            names.push(name);
            p = unsafe { p.add(name.len() + 1) };
        }
        names
    };
}
pub fn by_name(name: &str) -> Option<&'static [u8]> {
    APP_NAMES.iter().position(|&n| n == name).map(get_app_data)
}
pub fn list_apps() {
    println!("[kernel] {} applications", get_num_app());
    for chunk in APP_NAMES.chunks(4) {
        println!("  {}", chunk.join("  "));
    }
}
