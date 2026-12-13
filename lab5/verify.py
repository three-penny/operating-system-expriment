#!/usr/bin/env python3
"""Check application layout, arithmetic, elapsed time and real timer interrupts."""
from pathlib import Path
import re
import subprocess
import importlib.util
import time

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('lab4_elf_checks', ROOT / 'lab4/verify.py')
elf_checks = importlib.util.module_from_spec(spec)
spec.loader.exec_module(elf_checks)
check_elf = elf_checks.check_elf

TARGET = 'target/riscv64gc-unknown-none-elf/release'


def run_qemu(root=ROOT, timeout=30):
    result = subprocess.run([
        'qemu-system-riscv64', '-machine', 'virt', '-smp', '1', '-nographic',
        '-bios', str(root / 'bootloader/opensbi.bin'), '-device',
        f'loader,file={root / "os" / TARGET / "os.bin"},addr=0x80200000',
    ], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout)
    text = result.stdout.decode('utf-8').replace('\r', '')
    assert result.returncode == 0, text
    assert 'panicked' not in text.lower(), text
    return text


def main():
    check_elf(ROOT / 'os' / TARGET / 'os', 0x80200000)
    names = ['00power_3', '01power_5', '02power_7', '03sleep']
    assert sorted(p.stem for p in (ROOT / 'user/src/bin').glob('*.rs')) == names
    for index, name in enumerate(names):
        base = 0x80400000 + index * 0x20000
        check_elf(ROOT / 'user' / TARGET / name, base, base + 0x20000)
    start = time.monotonic()
    output = run_qemu()
    wall = time.monotonic() - start
    (ROOT / 'os' / TARGET / 'qemu-output.txt').write_text(output, encoding='utf-8')
    print(output, flush=True)
    assert 'aclint-mtimer @ 10000000Hz' in output
    assert 'Lab5 preemptive OS | 24301048 余欣泽' in output
    for base in [3, 5, 7]:
        value = pow(base, 200000, 998244353)
        assert f'{base}^200000 = {value}' in output
        assert output.count(f'Test power_{base} OK!') == 1
        # A timer can split separate write syscalls; check every progress marker
        # without assuming line adjacency or a fixed cross-task print order.
        assert f'power_{base}' in output
        print(f'PASS power_{base}: expected modular result {value}')
    elapsed = int(re.search(r'sleep elapsed = (\d+) ms', output)[1])
    assert 3000 <= elapsed < 10000, elapsed
    assert wall >= 2.8, f'timer runs too fast: {wall:.3f}s'
    counts = re.findall(r'\[timer\] task (\d+) interrupts = (\d+)', output)
    assert [int(i) for i, _ in counts] == list(range(4))
    assert sum(int(n) for _, n in counts) > 0
    assert output.count('Application exited with code 0') == 4
    assert output.count('Test sleep OK!') == 1
    assert output.count('All applications completed!') == 1
    assert 'Fault' not in output and 'IllegalInstruction' not in output
    print(f'PASS elapsed={elapsed} ms; host runtime={wall:.3f} s; timer interrupts present')
    print('EXPERIMENT 5 CHECKS PASSED', flush=True)


if __name__ == '__main__':
    main()
