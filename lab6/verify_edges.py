#!/usr/bin/env python3
"""Adversarial tests in temporary copies: no changes to checked-out sources."""
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from verify import ROOT, run_qemu

HEADER = '''#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;
'''


def main():
    with tempfile.TemporaryDirectory(prefix='lab6-check-') as folder:
        root=Path(folder)/'repo'
        shutil.copytree(ROOT,root,ignore=shutil.ignore_patterns('.git','target','__pycache__'))
        apps=root/'user/src/bin'
        def build():
            result=subprocess.run(['make','build'],cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
            assert result.returncode==0,result.stdout.decode(errors='replace')
        def case(name,sources,expected):
            for p in apps.glob('*.rs'): p.unlink()
            for filename,source in sources.items(): (apps/filename).write_text(source)
            build()
            out=run_qemu(root,timeout=15)
            assert 'All applications completed!' in out,out
            for text in expected: assert text in out,out
            print(f'EDGE PASS {name}',flush=True)
            return out

        single=HEADER+'''
#[unsafe(no_mangle)]
fn main() -> i32 {
    let start=user_lib::get_time();
    while user_lib::get_time()-start<150 { core::hint::spin_loop(); }
    println!("SINGLE PAGED TASK OK"); 0
}
'''
        out=case('single task timer return',{'00single.rs':single},['SINGLE PAGED TASK OK'])
        assert int(re.search(r'task 0 interrupts = (\d+)',out)[1])>0

        # Both programs stay in an assembly loop with distinct register sentinels.
        def probe(tag):
            return HEADER+'''
core::arch::global_asm!(r"
.section .text
.global probe
probe:
    addi sp, sp, -32
    sd ra, 0(sp)
    sd s0, 8(sp)
    sd tp, 16(sp)
    li s0, TAG
    li tp, TAG
    li a3, TAG
    li t0, TAG
    li t1, 100000000
2:
    addi t1, t1, -1
    bnez t1, 2b
    li t2, TAG
    bne s0, t2, 3f
    bne tp, t2, 3f
    bne a3, t2, 3f
    bne t0, t2, 3f
    li a0, 0
    j 4f
3:
    li a0, 1
4:
    ld ra, 0(sp)
    ld s0, 8(sp)
    ld tp, 16(sp)
    addi sp, sp, 32
    ret
");
unsafe extern "C" { fn probe() -> usize; }
#[unsafe(no_mangle)]
fn main() -> i32 {
    assert_eq!(unsafe { probe() },0);
    println!("REGISTERS TAG OK"); 0
}
'''.replace('TAG',str(tag))
        out=case('non-yielding register isolation under paging',{'00probe.rs':probe(111),'01probe.rs':probe(222)},['REGISTERS 111 OK','REGISTERS 222 OK'])
        counts=re.findall(r'interrupts = (\d+)',out)
        assert len(counts)==2 and min(map(int,counts))>0, out

        fault_common=HEADER+'''
#[unsafe(no_mangle)]
fn main() -> i32 {
    ACTION
    panic!("protection fault did not occur");
}
'''
        actions={
            '00trap.rs':'unsafe { core::arch::asm!("li t0, -8192", "ld t1, 0(t0)", out("t0") _, out("t1") _); }',
            '01nx.rs':'let code = [0x00008067u32; 4]; unsafe { core::arch::asm!("jalr ra, 0({entry})", entry=in(reg) code.as_ptr(), clobber_abi("C")); }',
            '02guard.rs':'unsafe { core::arch::asm!("li t0, -4096", "and t0, sp, t0", "li t1, 8192", "sub t0, t0, t1", "ld t2, 0(t0)", out("t0") _, out("t1") _, out("t2") _); }',
        }
        sources={name:fault_common.replace('ACTION',action) for name,action in actions.items()}
        sources['03survivor.rs']=single
        out=case('supervisor trap page, NX stack and stack guard',sources,['task 0 fault Exception(LoadPageFault)','task 1 fault Exception(InstructionPageFault)','task 2 fault Exception(LoadPageFault)','SINGLE PAGED TASK OK'])
        assert out.count('; terminated')==3

        # Exhaust physical RAM with live owners, then verify every page is returned.
        frame_file=root/'os/src/mm/frame_allocator.rs'
        original=frame_file.read_text()
        probe_code='''
    let capacity=available_frames();
    let mut all=Vec::new();
    while let Some(frame)=frame_alloc() { all.push(frame); }
    assert_eq!(all.len(),capacity);
    assert!(frame_alloc().is_none());
    drop(all);
    assert_eq!(available_frames(),capacity);
    println!("ALL FRAMES RECOVERED");
'''
        frame_file.write_text(original.replace('pub fn frame_allocator_test() {','pub fn frame_allocator_test() {'+probe_code))
        case('physical RAM exhaustion and full reclamation',{'00single.rs':single},['ALL FRAMES RECOVERED','SINGLE PAGED TASK OK'])
        frame_file.write_text(original)

        # Explicit invalid frees must fail before corrupting allocator state.
        for name, probe in [
            ('double free','let p=frame_alloc().unwrap(); let n=p.ppn; drop(p); FRAME_ALLOCATOR.exclusive_access().dealloc(n);'),
            ('below-range free','FRAME_ALLOCATOR.exclusive_access().dealloc(PhysPageNum(1));'),
        ]:
            frame_file.write_text(original.replace('pub fn frame_allocator_test() {','pub fn frame_allocator_test() {'+probe))
            build(); out=run_qemu(root,allow_panic=True)
            assert 'frame not allocated or already freed' in out,out
            print(f'EDGE PASS rejects {name} (expected panic)',flush=True)
        frame_file.write_text(original)
    print('EXPERIMENT 6 EDGE CHECKS PASSED',flush=True)


if __name__=='__main__': main()
