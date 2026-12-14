use crate::config::{PAGE_SIZE, PAGE_SIZE_BITS};
use core::fmt;

#[repr(transparent)]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct PhysAddr(pub usize);
impl From<usize> for PhysAddr { fn from(v: usize) -> Self { Self(v) } }
impl From<PhysAddr> for usize { fn from(v: PhysAddr) -> Self { v.0 } }
impl fmt::Debug for PhysAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "PA:{:#x}", self.0) }
}
#[repr(transparent)]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct VirtAddr(pub usize);
impl From<usize> for VirtAddr { fn from(v: usize) -> Self { Self(v) } }
impl From<VirtAddr> for usize { fn from(v: VirtAddr) -> Self { v.0 } }
impl fmt::Debug for VirtAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "VA:{:#x}", self.0) }
}
#[repr(transparent)]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct PhysPageNum(pub usize);
impl From<usize> for PhysPageNum { fn from(v: usize) -> Self { Self(v) } }
impl From<PhysPageNum> for usize { fn from(v: PhysPageNum) -> Self { v.0 } }
impl fmt::Debug for PhysPageNum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "PPN:{:#x}", self.0) }
}
#[repr(transparent)]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct VirtPageNum(pub usize);
impl From<usize> for VirtPageNum { fn from(v: usize) -> Self { Self(v) } }
impl From<VirtPageNum> for usize { fn from(v: VirtPageNum) -> Self { v.0 } }
impl fmt::Debug for VirtPageNum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "VPN:{:#x}", self.0) }
}
impl PhysAddr {
    pub fn floor(self) -> PhysPageNum { PhysPageNum(self.0 / PAGE_SIZE) }
    pub fn ceil(self) -> PhysPageNum { PhysPageNum(self.0 / PAGE_SIZE + usize::from(self.page_offset() != 0)) }
    pub fn page_offset(self) -> usize { self.0 & (PAGE_SIZE - 1) }
    pub fn aligned(self) -> bool { self.page_offset() == 0 }
}
impl From<PhysAddr> for PhysPageNum {
    fn from(v: PhysAddr) -> Self { assert!(v.aligned()); v.floor() }
}
impl From<PhysPageNum> for PhysAddr { fn from(v: PhysPageNum) -> Self { Self(v.0 << PAGE_SIZE_BITS) } }
impl VirtAddr {
    pub fn floor(self) -> VirtPageNum { VirtPageNum(self.0 / PAGE_SIZE) }
    pub fn ceil(self) -> VirtPageNum { VirtPageNum(self.0 / PAGE_SIZE + usize::from(self.page_offset() != 0)) }
    pub fn page_offset(self) -> usize { self.0 & (PAGE_SIZE - 1) }
    pub fn aligned(self) -> bool { self.page_offset() == 0 }
}
impl From<VirtAddr> for VirtPageNum {
    fn from(v: VirtAddr) -> Self { assert!(v.aligned()); v.floor() }
}
impl From<VirtPageNum> for VirtAddr { fn from(v: VirtPageNum) -> Self { Self(v.0 << PAGE_SIZE_BITS) } }
impl VirtAddr {
    pub fn canonical(self) -> bool {
        let high = self.0 >> 39;
        high == if (self.0 >> 38) & 1 == 0 { 0 } else { (1usize << 25) - 1 }
    }
}
impl VirtPageNum {
    pub fn indexes(self) -> [usize; 3] {
        [(self.0 >> 18) & 511, (self.0 >> 9) & 511, self.0 & 511]
    }
}
impl PhysPageNum {
    /// Caller guarantees a valid, exclusively accessed RAM frame under identity mapping.
    pub unsafe fn get_bytes_array(self) -> &'static mut [u8; PAGE_SIZE] {
        &mut *((self.0 << PAGE_SIZE_BITS) as *mut [u8; PAGE_SIZE])
    }
    /// Caller guarantees alignment, initialized T, and exclusive access.
    pub unsafe fn get_mut<T>(self) -> &'static mut T {
        assert!(core::mem::size_of::<T>() <= PAGE_SIZE);
        &mut *((self.0 << PAGE_SIZE_BITS) as *mut T)
    }
}
pub trait StepByOne { fn step(&mut self); }
impl StepByOne for VirtPageNum { fn step(&mut self) { self.0 += 1; } }
#[derive(Copy, Clone)]
pub struct SimpleRange<T> { start: T, end: T }
impl<T: Copy + PartialOrd> SimpleRange<T> {
    pub fn new(start: T, end: T) -> Self { assert!(start <= end); Self { start, end } }
    pub fn get_start(self) -> T { self.start }
    #[allow(dead_code)]
    pub fn get_end(self) -> T { self.end }
}
pub struct SimpleRangeIterator<T> { current: T, end: T }
impl<T: Copy + PartialOrd + StepByOne> IntoIterator for SimpleRange<T> {
    type Item = T;
    type IntoIter = SimpleRangeIterator<T>;
    fn into_iter(self) -> Self::IntoIter { SimpleRangeIterator { current: self.start, end: self.end } }
}
impl<T: Copy + PartialOrd + StepByOne> Iterator for SimpleRangeIterator<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        if self.current >= self.end { None } else {
            let result = self.current; self.current.step(); Some(result)
        }
    }
}
pub type VPNRange = SimpleRange<VirtPageNum>;
pub fn address_test() {
    assert_eq!(VirtAddr(0).ceil(), VirtPageNum(0));
    assert_eq!(PhysAddr(0).ceil(), PhysPageNum(0));
    assert_eq!(VirtAddr(4095).ceil(), VirtPageNum(1));
    assert_eq!(PhysAddr(4096).ceil(), PhysPageNum(1));
    assert_eq!(VirtAddr(4097).page_offset(), 1);
    assert_eq!(VirtPageNum((3 << 18) | (2 << 9) | 1).indexes(), [3, 2, 1]);
    assert!(!VirtAddr(1 << 39).canonical());
    assert!(VirtAddr(usize::MAX - 4095).canonical());
    assert_eq!(VPNRange::new(VirtPageNum(2), VirtPageNum(5)).into_iter().count(), 3);
    println!("address_test passed! alignment, zero ceil, Sv39 indexes, canonical VA, range");
}
