use super::{frame_alloc, FrameTracker, PhysPageNum, VirtPageNum, available_frames};
use alloc::{vec, vec::Vec};
use bitflags::bitflags;

bitflags! {
    pub struct PTEFlags: u8 {
        const V = 1 << 0;
        const R = 1 << 1;
        const W = 1 << 2;
        const X = 1 << 3;
        const U = 1 << 4;
        const G = 1 << 5;
        const A = 1 << 6;
        const D = 1 << 7;
    }
}
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct PageTableEntry { pub bits: usize }
impl PageTableEntry {
    pub fn new(ppn: PhysPageNum, flags: PTEFlags) -> Self { Self { bits: ppn.0 << 10 | flags.bits() as usize } }
    pub fn empty() -> Self { Self { bits: 0 } }
    pub fn ppn(self) -> PhysPageNum { PhysPageNum((self.bits >> 10) & ((1usize << 44) - 1)) }
    pub fn flags(self) -> PTEFlags { PTEFlags::from_bits_truncate(self.bits as u8) }
    pub fn is_valid(self) -> bool { self.flags().contains(PTEFlags::V) }
    pub fn readable(self) -> bool { self.flags().contains(PTEFlags::R) }
    pub fn writable(self) -> bool { self.flags().contains(PTEFlags::W) }
    pub fn executable(self) -> bool { self.flags().contains(PTEFlags::X) }
    pub fn is_leaf(self) -> bool { self.flags().intersects(PTEFlags::R | PTEFlags::W | PTEFlags::X) }
}
impl PhysPageNum {
    /// Caller owns this page-table frame and guarantees exclusive access.
    unsafe fn get_pte_array(self) -> &'static mut [PageTableEntry; 512] {
        &mut *((self.0 << 12) as *mut [PageTableEntry; 512])
    }
}
pub struct PageTable { root_ppn: PhysPageNum, frames: Vec<FrameTracker> }
impl PageTable {
    pub fn new() -> Self {
        let frame = frame_alloc().expect("out of page-table frames");
        Self { root_ppn: frame.ppn, frames: vec![frame] }
    }
    /// Borrow an existing Sv39 tree. Its owner must outlive this view.
    pub unsafe fn from_token(token: usize) -> Self {
        assert_eq!(token >> 60, 8);
        Self { root_ppn: PhysPageNum(token & ((1usize << 44) - 1)), frames: Vec::new() }
    }
    pub fn token(&self) -> usize { 8usize << 60 | self.root_ppn.0 }
    fn find(&self, vpn: VirtPageNum) -> Option<*mut PageTableEntry> {
        let mut ppn = self.root_ppn;
        for (level, index) in vpn.indexes().into_iter().enumerate() {
            let pte = unsafe { &mut ppn.get_pte_array()[index] };
            if level == 2 { return Some(pte as *mut _); }
            if !pte.is_valid() || pte.is_leaf() { return None; }
            ppn = pte.ppn();
        }
        None
    }
    fn find_create(&mut self, vpn: VirtPageNum) -> *mut PageTableEntry {
        let mut ppn = self.root_ppn;
        for (level, index) in vpn.indexes().into_iter().enumerate() {
            let pte = unsafe { &mut ppn.get_pte_array()[index] };
            if level == 2 { return pte as *mut _; }
            if !pte.is_valid() {
                let frame = frame_alloc().expect("out of page-table frames");
                *pte = PageTableEntry::new(frame.ppn, PTEFlags::V);
                self.frames.push(frame);
            }
            assert!(!pte.is_leaf(), "huge page conflicts with 4 KiB mapping");
            ppn = pte.ppn();
        }
        unreachable!()
    }
    pub fn map(&mut self, vpn: VirtPageNum, ppn: PhysPageNum, flags: PTEFlags) {
        assert!(flags.intersects(PTEFlags::R | PTEFlags::X));
        assert!(!flags.contains(PTEFlags::W) || flags.contains(PTEFlags::R));
        let pte = unsafe { &mut *self.find_create(vpn) };
        assert!(!pte.is_valid(), "duplicate mapping: {:?}", vpn);
        *pte = PageTableEntry::new(ppn, flags | PTEFlags::V | PTEFlags::A | PTEFlags::D);
    }
    pub fn unmap(&mut self, vpn: VirtPageNum) {
        // Never allocate page-table frames while unmapping.
        let pte = unsafe { &mut *self.find(vpn).expect("unmap missing branch") };
        assert!(pte.is_valid(), "unmap missing leaf");
        *pte = PageTableEntry::empty();
    }
    pub fn translate(&self, vpn: VirtPageNum) -> Option<PageTableEntry> {
        let pte = unsafe { *self.find(vpn)? };
        if pte.is_valid() && pte.is_leaf() { Some(pte) } else { None }
    }
}
pub fn page_table_test() {
    let before = available_frames();
    {
        let mut table = PageTable::new();
        let frame = frame_alloc().unwrap();
        let vpn = VirtPageNum((2 << 18) | (3 << 9) | 4);
        table.map(vpn, frame.ppn, PTEFlags::R | PTEFlags::W | PTEFlags::U);
        let pte = table.translate(vpn).unwrap();
        assert_eq!(pte.ppn(), frame.ppn);
        assert!(pte.readable() && pte.writable() && !pte.executable());
        assert!(table.translate(VirtPageNum(vpn.0 + 1)).is_none());
        let view = unsafe { PageTable::from_token(table.token()) };
        assert_eq!(view.translate(vpn).unwrap().ppn(), frame.ppn);
        table.unmap(vpn);
        assert!(table.translate(vpn).is_none());
        table.map(vpn, frame.ppn, PTEFlags::R);
        assert!(!table.translate(vpn).unwrap().writable());
    }
    assert_eq!(available_frames(), before);
    println!("page_table_test passed! Sv39 map/translate/unmap/remap and frame reclamation");
}

/// Validate the entire user read range before returning physical slices.
/// Kernel interrupts are disabled; the current task owns these mappings.
pub fn translated_byte_buffer(token: usize, ptr: *const u8, len: usize) -> Option<Vec<&'static [u8]>> {
    use super::VirtAddr;
    use crate::config::{PAGE_SIZE, MEMORY_END};
    if len > MEMORY_END - 0x80000000 { return None; }
    let mut start = ptr as usize;
    let end = start.checked_add(len)?;
    let table = unsafe { PageTable::from_token(token) };
    let mut result = Vec::new();
    while start < end {
        let va = VirtAddr(start);
        if !va.canonical() { return None; }
        let pte = table.translate(va.floor())?;
        if !pte.flags().contains(PTEFlags::U | PTEFlags::R) { return None; }
        let count = (PAGE_SIZE - va.page_offset()).min(end-start);
        let address = (pte.ppn().0 << 12) + va.page_offset();
        result.push(unsafe { core::slice::from_raw_parts(address as *const u8, count) });
        start += count;
    }
    Some(result)
}
