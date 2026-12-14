#!/usr/bin/env python3
"""Validate real Sv39 boot and all eleven applications in QEMU."""
from pathlib import Path
import re
import struct
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
TARGET = 'target/riscv64gc-unknown-none-elf/release'
TESTS = ['heap_test', 'address_test', 'frame_allocator_test', 'page_table_test', 'memory_set_test', 'remap_test']


def run_qemu(root=ROOT, timeout=30, allow_panic=False):
    result = subprocess.run([
        'qemu-system-riscv64', '-machine', 'virt', '-smp', '1', '-nographic',
        '-bios', str(root/'bootloader/opensbi.bin'), '-device',
        f'loader,file={root/"os"/TARGET/"os.bin"},addr=0x80200000',
    ], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout)
    output = result.stdout.decode('utf-8').replace('\r', '')
    assert result.returncode == 0, output
    if not allow_panic:
        assert 'panicked' not in output.lower() and 'kernel trap' not in output.lower(), output
    return output


def main():
    apps = sorted((ROOT/'user/src/bin').glob('*.rs'))
    assert len(apps) == 11
    for app in apps:
        data = (ROOT/'user'/TARGET/app.stem).read_bytes()
        assert data[:6] == b'\x7fELF\x02\x01'
        assert struct.unpack_from('<H', data, 18)[0] == 243
        assert struct.unpack_from('<Q', data, 24)[0] == 0, app
    print('ELF PASS: 11 RISC-V applications share virtual entry 0x0', flush=True)
    start = time.monotonic()
    output = run_qemu()
    duration = time.monotonic() - start
    (ROOT/'os'/TARGET/'qemu-output.txt').write_text(output, encoding='utf-8')
    print(output, flush=True)
    assert '24301048 余欣泽' in output
    assert 'aclint-mtimer @ 10000000Hz' in output
    for test in TESTS:
        assert f'{test} passed!' in output, test
    loaded = re.findall(r'Loaded app_(\d+) entry=0x0 entry_ppn=(0x[0-9a-f]+) satp=(0x[0-9a-f]+)', output)
    assert len(loaded) == 11
    assert len({ppn for _, ppn, _ in loaded}) == 11
    assert len({token for _, _, token in loaded}) == 11
    assert all(int(token,16) >> 60 == 8 for _,_,token in loaded)
    for base in [3,5,7]:
        assert f'{base}^200000 = {pow(base,200000,998244353)}' in output
    success = ['power_3','power_5','power_7','sleep','isolation_0','isolation_1','cross_page','bad_buffer','survivor']
    for name in success:
        assert output.count(f'Test {name} OK!') == 1, name
    # Formatting a line may invoke several writes, so another task can print
    # between its fields. Check values independently of cross-task adjacency.
    private = re.findall(r'private_va=(0x[0-9a-f]+)', output)
    assert len(private)==2 and private[0]==private[1], output
    assert '0x55aa' in output and '0xaa55' in output
    assert '跨页输出 OK!' in output
    faults = re.findall(r'\[kernel\] task (\d+) fault Exception\((\w+)\)', output)
    assert faults == [('8','StorePageFault'),('9','LoadPageFault')], faults
    assert output.count('Application exited with code 0') == 9
    assert output.count('All applications completed!') == 1
    elapsed = int(re.search(r'sleep elapsed = (\d+) ms',output)[1])
    assert 3000 <= elapsed < 10000 and duration >= 2.8
    counts = dict((int(i),int(n)) for i,n in re.findall(r'\[timer\] task (\d+) interrupts = (\d+)',output))
    assert len(counts)==11 and counts[4]>0 and counts[5]>0
    print('PASS heap/frame/page-table/area reclamation and kernel permissions')
    print('PASS 11 identical virtual entries map to 11 distinct physical pages and page tables')
    print('PASS same-VA private data, BSS zeroing, preemption and cross-page UTF-8 output')
    print('PASS bad buffers rejected; text/kernel faults isolated; survivor completed')
    print(f'PASS 9 normal exits + 2 expected faults; sleep={elapsed}ms; runtime={duration:.3f}s')
    print('EXPERIMENT 6 CHECKS PASSED', flush=True)


if __name__ == '__main__':
    main()
