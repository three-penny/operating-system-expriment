mod heap_allocator;
mod address;
mod frame_allocator;
mod page_table;
mod memory_set;
pub use memory_set::{MemorySet, MapPermission, KERNEL_SPACE, remap_test};
pub use page_table::{PageTable, PageTableEntry, PTEFlags, translated_byte_buffer};
pub use address::*;
pub use frame_allocator::{frame_alloc, FrameTracker, available_frames};
pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();
    address::address_test();
    frame_allocator::init_frame_allocator();
    frame_allocator::frame_allocator_test();
    page_table::page_table_test();
    memory_set::memory_set_test();
    KERNEL_SPACE.exclusive_access().activate();
    remap_test();
    println!("[mm] Sv39 active, satp={:#x}", riscv::register::satp::read().bits());
}
