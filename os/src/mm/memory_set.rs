use super::{PageTable, PageTableEntry, PTEFlags, VirtAddr, VirtPageNum, PhysAddr,
    PhysPageNum, VPNRange, FrameTracker, frame_alloc, available_frames};
use crate::{config::{PAGE_SIZE, MEMORY_END, TRAMPOLINE, TRAP_CONTEXT, USER_STACK_SIZE}, sync::UPSafeCell};
use alloc::{collections::BTreeMap, vec::Vec};
use bitflags::bitflags;
use lazy_static::lazy_static;
use core::arch::asm;

bitflags! {
    pub struct MapPermission: u8 {
        const R = 1 << 1;
        const W = 1 << 2;
        const X = 1 << 3;
        const U = 1 << 4;
    }
}
#[derive(Copy, Clone, PartialEq)]
pub enum MapType { Identical, Framed }
pub struct MapArea {
    vpn_range: VPNRange,
    data_frames: BTreeMap<VirtPageNum, FrameTracker>,
    map_type: MapType,
    map_perm: MapPermission,
}
impl MapArea {
    pub fn new(start: VirtAddr, end: VirtAddr, map_type: MapType, map_perm: MapPermission) -> Self {
        assert!(start <= end);
        Self { vpn_range: VPNRange::new(start.floor(), end.ceil()), data_frames: BTreeMap::new(), map_type, map_perm }
    }
    fn map(&mut self, table: &mut PageTable) {
        for vpn in self.vpn_range {
            let ppn = if self.map_type == MapType::Identical { PhysPageNum(vpn.0) } else {
                let frame = frame_alloc().expect("out of data frames");
                let ppn = frame.ppn;
                self.data_frames.insert(vpn, frame); ppn
            };
            table.map(vpn, ppn, PTEFlags::from_bits(self.map_perm.bits()).unwrap());
        }
    }
    fn unmap(&mut self, table: &mut PageTable) {
        for vpn in self.vpn_range {
            table.unmap(vpn);
            self.data_frames.remove(&vpn);
        }
    }
    fn copy_data(&self, table: &PageTable, start: VirtAddr, data: &[u8]) {
        assert!(self.map_type == MapType::Framed);
        let mut copied = 0;
        while copied < data.len() {
            let va = VirtAddr(start.0 + copied);
            let size = (PAGE_SIZE - va.page_offset()).min(data.len() - copied);
            let ppn = table.translate(va.floor()).unwrap().ppn();
            unsafe { ppn.get_bytes_array()[va.page_offset()..va.page_offset()+size]
                .copy_from_slice(&data[copied..copied+size]); }
            copied += size;
        }
    }
}
pub struct MemorySet { page_table: PageTable, areas: Vec<MapArea> }
unsafe extern "C" {
    fn stext(); fn etext(); fn srodata(); fn erodata(); fn sdata(); fn edata();
    fn sbss_with_stack(); fn ebss(); fn ekernel(); fn strampoline();
}
impl MemorySet {
    pub fn new_bare() -> Self { Self { page_table: PageTable::new(), areas: Vec::new() } }
    pub fn token(&self) -> usize { self.page_table.token() }
    pub fn translate(&self, vpn: VirtPageNum) -> Option<PageTableEntry> { self.page_table.translate(vpn) }
    fn push(&mut self, mut area: MapArea, data: Option<(VirtAddr, &[u8])>) {
        area.map(&mut self.page_table);
        if let Some((start, bytes)) = data { area.copy_data(&self.page_table, start, bytes); }
        self.areas.push(area);
    }
    pub fn insert_framed_area(&mut self, start: VirtAddr, end: VirtAddr, perm: MapPermission) {
        self.push(MapArea::new(start, end, MapType::Framed, perm), None);
    }
    pub fn remove_area(&mut self, start: VirtPageNum) {
        let index = self.areas.iter().position(|a| a.vpn_range.get_start() == start).expect("area not found");
        self.areas.remove(index).unmap(&mut self.page_table);
    }
    fn map_trampoline(&mut self) {
        self.page_table.map(VirtAddr(TRAMPOLINE).floor(), PhysAddr(strampoline as *const () as usize).floor(), PTEFlags::R | PTEFlags::X);
    }
    pub fn activate(&self) {
        unsafe { riscv::register::satp::write(self.token()); asm!("sfence.vma", "fence.i"); }
    }
    pub fn new_kernel() -> Self {
        let mut set = Self::new_bare();
        set.map_trampoline();
        for (name, start, end, perm) in [
            (".text", stext as *const () as usize, etext as *const () as usize, MapPermission::R | MapPermission::X),
            (".rodata", srodata as *const () as usize, erodata as *const () as usize, MapPermission::R),
            (".data", sdata as *const () as usize, edata as *const () as usize, MapPermission::R | MapPermission::W),
            (".bss", sbss_with_stack as *const () as usize, ebss as *const () as usize, MapPermission::R | MapPermission::W),
            ("free RAM", ekernel as *const () as usize, MEMORY_END, MapPermission::R | MapPermission::W),
        ] {
            println!("[mm] map {} {:#x}..{:#x} {:?}", name, start, end, perm);
            set.push(MapArea::new(VirtAddr(start), VirtAddr(end), MapType::Identical, perm), None);
        }
        set
    }
    pub fn copy_user(&self) -> Self {
        let mut child = Self::new_bare();
        child.map_trampoline();
        for area in &self.areas {
            assert!(area.map_type == MapType::Framed);
            let mut cloned = MapArea {
                vpn_range: area.vpn_range, data_frames: BTreeMap::new(),
                map_type: MapType::Framed, map_perm: area.map_perm,
            };
            cloned.map(&mut child.page_table);
            for (vpn, src) in &area.data_frames {
                let dst = cloned.data_frames[vpn].ppn;
                assert_ne!(dst, src.ppn);
                unsafe { dst.get_bytes_array().copy_from_slice(src.ppn.get_bytes_array()); }
            }
            child.areas.push(cloned);
        }
        child
    }
    pub fn from_elf(data: &[u8]) -> (Self, usize, usize) {
        let elf = xmas_elf::ElfFile::new(data).expect("invalid ELF");
        assert_eq!(elf.header.pt1.magic, [0x7f, b'E', b'L', b'F']);
        assert_eq!(&data[18..20], &[243, 0], "ELF must target RISC-V");
        let mut set = Self::new_bare();
        set.map_trampoline();
        let mut max_end = 0usize;
        for ph in elf.program_iter() {
            if ph.get_type().unwrap() != xmas_elf::program::Type::Load || ph.mem_size() == 0 { continue; }
            let start = ph.virtual_addr() as usize;
            let end = start.checked_add(ph.mem_size() as usize).expect("ELF VA overflow");
            assert!(end < (1usize << 38), "user ELF outside lower Sv39 range");
            assert!(ph.file_size() <= ph.mem_size());
            let offset = ph.offset() as usize;
            let file_end = offset.checked_add(ph.file_size() as usize).expect("ELF offset overflow");
            let bytes = data.get(offset..file_end).expect("truncated ELF segment");
            let mut perm = MapPermission::U;
            if ph.flags().is_read() { perm |= MapPermission::R; }
            if ph.flags().is_write() { perm |= MapPermission::W; }
            if ph.flags().is_execute() { perm |= MapPermission::X; }
            set.push(MapArea::new(VirtAddr(start), VirtAddr(end), MapType::Framed, perm), Some((VirtAddr(start), bytes)));
            max_end = max_end.max(VirtAddr(end).ceil().0 * PAGE_SIZE);
        }
        assert!(max_end > 0);
        let stack_bottom = max_end + PAGE_SIZE;
        let stack_top = stack_bottom + USER_STACK_SIZE;
        set.insert_framed_area(VirtAddr(stack_bottom), VirtAddr(stack_top), MapPermission::R | MapPermission::W | MapPermission::U);
        set.insert_framed_area(VirtAddr(TRAP_CONTEXT), VirtAddr(TRAMPOLINE), MapPermission::R | MapPermission::W);
        let entry = elf.header.pt2.entry_point() as usize;
        let pte = set.translate(VirtAddr(entry).floor()).expect("entry not mapped");
        assert!(pte.executable() && pte.flags().contains(PTEFlags::U));
        assert!(set.translate(VirtAddr(max_end).floor()).is_none());
        (set, stack_top, entry)
    }
}
lazy_static! {
    pub static ref KERNEL_SPACE: UPSafeCell<MemorySet> = unsafe { UPSafeCell::new(MemorySet::new_kernel()) };
}
pub fn remap_test() {
    let set = KERNEL_SPACE.exclusive_access();
    let text = set.translate(VirtAddr(stext as *const () as usize).floor()).unwrap();
    let ro = set.translate(VirtAddr(srodata as *const () as usize).floor()).unwrap();
    let data = set.translate(VirtAddr(sdata as *const () as usize).floor()).unwrap();
    assert!(text.executable() && !text.writable());
    assert!(ro.readable() && !ro.writable() && !ro.executable());
    assert!(data.writable() && !data.executable());
    assert!(!text.flags().contains(PTEFlags::U));
    assert!(set.translate(VirtAddr(TRAMPOLINE).floor()).unwrap().executable());
    println!("remap_test passed! text RX, rodata R, data RW, supervisor-only trampoline");
}
pub fn memory_set_test() {
    let before = available_frames();
    {
        let mut a = MemorySet::new_bare();
        let mut b = MemorySet::new_bare();
        for set in [&mut a, &mut b] {
            set.insert_framed_area(VirtAddr(0x1000), VirtAddr(0x3000), MapPermission::R | MapPermission::W | MapPermission::U);
        }
        let pa = a.translate(VirtPageNum(1)).unwrap().ppn();
        let pb = b.translate(VirtPageNum(1)).unwrap().ppn();
        assert_ne!(pa, pb);
        unsafe { pa.get_bytes_array()[0] = 0x12; pb.get_bytes_array()[0] = 0x34; }
        assert_eq!(unsafe { pa.get_bytes_array()[0] }, 0x12);
        assert_eq!(unsafe { pb.get_bytes_array()[0] }, 0x34);
        a.areas[0].copy_data(&a.page_table, VirtAddr(0x1ffe), &[1,2,3,4]);
        assert_eq!(unsafe { pa.get_bytes_array()[4094] }, 1);
        assert_eq!(unsafe { a.translate(VirtPageNum(2)).unwrap().ppn().get_bytes_array()[0] }, 3);
        a.remove_area(VirtPageNum(1));
        assert!(a.translate(VirtPageNum(1)).is_none());
    }
    assert_eq!(available_frames(), before);
    println!("memory_set_test passed! same VA/different PA, unaligned copy, area release");
}
