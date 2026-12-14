use super::{PhysAddr, PhysPageNum};
use crate::{config::MEMORY_END, sync::UPSafeCell};
use alloc::vec::Vec;
use lazy_static::lazy_static;

pub struct StackFrameAllocator { start: usize, current: usize, end: usize, recycled: Vec<usize> }
impl StackFrameAllocator {
    fn new() -> Self { Self { start: 0, current: 0, end: 0, recycled: Vec::new() } }
    fn init(&mut self, start: PhysPageNum, end: PhysPageNum) {
        assert!(start < end);
        self.start = start.0; self.current = start.0; self.end = end.0;
    }
    fn alloc(&mut self) -> Option<PhysPageNum> {
        if let Some(n) = self.recycled.pop() { Some(PhysPageNum(n)) }
        else if self.current < self.end {
            self.current += 1; Some(PhysPageNum(self.current - 1))
        } else { None }
    }
    fn dealloc(&mut self, ppn: PhysPageNum) {
        assert!(ppn.0 >= self.start && ppn.0 < self.current && !self.recycled.contains(&ppn.0),
            "frame not allocated or already freed: {:?}", ppn);
        self.recycled.push(ppn.0);
    }
    fn available(&self) -> usize { self.end - self.current + self.recycled.len() }
}
lazy_static! {
    static ref FRAME_ALLOCATOR: UPSafeCell<StackFrameAllocator> = unsafe {
        UPSafeCell::new(StackFrameAllocator::new())
    };
}
#[derive(Debug)]
pub struct FrameTracker { pub ppn: PhysPageNum }
impl Drop for FrameTracker { fn drop(&mut self) { FRAME_ALLOCATOR.exclusive_access().dealloc(self.ppn); } }
pub fn frame_alloc() -> Option<FrameTracker> {
    let ppn = FRAME_ALLOCATOR.exclusive_access().alloc()?;
    unsafe { ppn.get_bytes_array().fill(0); }
    Some(FrameTracker { ppn })
}
pub fn available_frames() -> usize { FRAME_ALLOCATOR.exclusive_access().available() }
pub fn init_frame_allocator() {
    unsafe extern "C" { fn ekernel(); }
    let start = PhysAddr(ekernel as *const () as usize).ceil();
    FRAME_ALLOCATOR.exclusive_access().init(start, PhysAddr(MEMORY_END).floor());
    println!("[mm] frames {:?}..{:#x}, available={}", start, MEMORY_END >> 12, available_frames());
}
pub fn frame_allocator_test() {
    let before = available_frames();
    let mut frames = Vec::new();
    let mut ids = Vec::new();
    for _ in 0..5 {
        let frame = frame_alloc().unwrap();
        println!("[frame alloc] {:?}", frame);
        unsafe { frame.ppn.get_bytes_array().fill(0xa5); }
        ids.push(frame.ppn); frames.push(frame);
    }
    frames.clear();
    for _ in 0..5 {
        let frame = frame_alloc().unwrap();
        assert!(ids.contains(&frame.ppn));
        assert!(unsafe { frame.ppn.get_bytes_array().iter().all(|b| *b == 0) });
        println!("[frame reuse] {:?}", frame); frames.push(frame);
    }
    drop(frames);
    assert_eq!(available_frames(), before);
    let mut small = StackFrameAllocator::new();
    small.init(PhysPageNum(10), PhysPageNum(12));
    assert_eq!(small.alloc(), Some(PhysPageNum(10)));
    assert_eq!(small.alloc(), Some(PhysPageNum(11)));
    assert!(small.alloc().is_none());
    small.dealloc(PhysPageNum(10));
    assert_eq!(small.alloc(), Some(PhysPageNum(10)));
    println!("frame_allocator_test passed! reuse, zeroing, exhaustion, RAII release");
}
