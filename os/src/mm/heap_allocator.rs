use buddy_system_allocator::LockedHeap;
use crate::config::KERNEL_HEAP_SIZE;

#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap = LockedHeap::empty();

#[repr(C, align(4096))]
struct HeapSpace([u8; KERNEL_HEAP_SIZE]);
static mut HEAP_SPACE: HeapSpace = HeapSpace([0; KERNEL_HEAP_SIZE]);

pub fn init_heap() {
    unsafe {
        HEAP_ALLOCATOR.lock().init(core::ptr::addr_of!(HEAP_SPACE) as usize, KERNEL_HEAP_SIZE);
    }
}

#[alloc_error_handler]
fn handle_alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Heap allocation error, layout = {:?}", layout);
}

pub fn heap_test() {
    use alloc::{boxed::Box, vec::Vec};
    let start = core::ptr::addr_of!(HEAP_SPACE) as usize;
    let range = start..start + KERNEL_HEAP_SIZE;
    let before = HEAP_ALLOCATOR.lock().stats_alloc_actual();
    let value = Box::new(5usize);
    assert_eq!(*value, 5);
    assert!(range.contains(&(value.as_ref() as *const _ as usize)));
    drop(value);
    let mut values = Vec::new();
    for i in 0..500usize { values.push(i); }
    for (i, value) in values.iter().enumerate() { assert_eq!(*value, i); }
    assert!(range.contains(&(values.as_ptr() as usize)));
    drop(values);
    assert_eq!(HEAP_ALLOCATOR.lock().stats_alloc_actual(), before);
    println!("heap_test passed! Box + Vec(500), allocation reclaimed; heap={:#x}..{:#x}", start, range.end);
}
