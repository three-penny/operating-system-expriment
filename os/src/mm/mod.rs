mod heap_allocator;
mod address;
mod frame_allocator;
pub use address::*;
pub use frame_allocator::{frame_alloc, FrameTracker, available_frames};
pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();
    address::address_test();
    frame_allocator::init_frame_allocator();
    frame_allocator::frame_allocator_test();
}
