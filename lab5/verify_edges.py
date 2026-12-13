#!/usr/bin/env python3
"""Exercise preemption in disposable copies; never change repository apps."""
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

# Two tasks use otherwise unused physical RAM to handshake. No ecall, yield,
# or exit is reachable until BOTH have executed. Without preemption this hangs.
# No paging is implemented in these labs, so test-only shared RAM is accessible.
def handshake(index):
    registers = ['ra', 'tp'] + [f's{i}' for i in range(12)] + [f'a{i}' for i in range(1, 8)] + ['t4', 't5', 't6']
    saved = ['ra', 'tp'] + [f's{i}' for i in range(12)]
    instructions = ['.section .text', '.global probe', 'probe:', 'addi sp, sp, -112']
    instructions += [f'sd {reg}, {i * 8}(sp)' for i, reg in enumerate(saved)]
    instructions += [f'li {reg}, {100 + index * 100 + i}' for i, reg in enumerate(registers)]
    instructions += ['li t0, 0x80500000', 'li t1, 1', '2:', f'sd t1, {index * 8}(t0)',
                     '3:', f'ld t2, {(1-index) * 8}(t0)', 'bltu t2, t1, 3b',
                     'addi t1, t1, 1', 'li t3, 20', 'bleu t1, t3, 2b']
    for i, reg in enumerate(registers):
        instructions += [f'li t3, {100 + index * 100 + i}', f'bne {reg}, t3, 4f']
    instructions += ['li a0, 0', 'j 5f', '4:', 'li a0, 1', '5:']
    instructions += [f'ld {reg}, {i * 8}(sp)' for i, reg in enumerate(saved)]
    instructions += ['addi sp, sp, 112', 'ret']
    assembly = '\n'.join(instructions)
    return HEADER + 'core::arch::global_asm!(r"' + assembly + '");\n' + '''
unsafe extern "C" { fn probe() -> usize; }
#[unsafe(no_mangle)]
fn main() -> i32 {
    assert_eq!(unsafe { probe() }, 0);
    println!("HANDSHAKE INDEX REGISTERS OK");
    0
}
'''.replace('INDEX', str(index))


def main():
    with tempfile.TemporaryDirectory(prefix='lab5-verify-') as temp:
        root = Path(temp) / 'repo'
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns('.git', 'target', '__pycache__'))
        apps = root / 'user/src/bin'

        def case(name, sources, markers):
            for file in apps.glob('*.rs'):
                file.unlink()
            for filename, content in sources.items():
                (apps / filename).write_text(content)
            build = subprocess.run(['make', 'build'], cwd=root, stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, timeout=120)
            assert build.returncode == 0, build.stdout.decode(errors='replace')
            output = run_qemu(root, timeout=15)
            for marker in markers:
                assert marker in output, output
            assert 'All applications completed!' in output, output
            counts = [int(n) for n in re.findall(r'interrupts = (\d+)', output)]
            print(f'EDGE PASS {name}: timer counts={counts}', flush=True)
            return output, counts

        _, counts = case('non-yielding handshake',
            {'00probe.rs': handshake(0), '01probe.rs': handshake(1)},
            ['HANDSHAKE 0 REGISTERS OK', 'HANDSHAKE 1 REGISTERS OK'])
        assert len(counts) == 2 and min(counts) >= 10, counts

        # Negative control: the same handshake must stall without timer setup.
        main_file = root / 'os/src/main.rs'
        original = main_file.read_text()
        main_file.write_text(original.replace('    trap::enable_timer_interrupt();\n', '')
                            .replace('    timer::set_next_trigger();\n', ''))
        build = subprocess.run(['make', 'build'], cwd=root, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, timeout=120)
        assert build.returncode == 0, build.stdout.decode(errors='replace')
        try:
            run_qemu(root, timeout=3)
        except subprocess.TimeoutExpired as exc:
            partial = (exc.stdout or b'').decode(errors='replace')
            assert 'Loaded app_1' in partial and 'HANDSHAKE' not in partial, partial
            print('EDGE PASS timer-disabled control: handshake stalls as expected', flush=True)
        else:
            raise AssertionError('handshake completed without timer preemption')
        finally:
            main_file.write_text(original)

        single = HEADER + '''
use user_lib::get_time;
#[unsafe(no_mangle)]
fn main() -> i32 {
    let start = get_time();
    let mut previous = start;
    while get_time() - start < 150 {
        let now = get_time();
        assert!(now >= previous);
        previous = now;
    }
    println!("SINGLE TIMER OK");
    0
}
'''
        _, counts = case('one runnable task', {'00single.rs': single}, ['SINGLE TIMER OK'])
        assert counts[0] > 0
        fault = HEADER + '''
#[unsafe(no_mangle)]
fn main() -> i32 {
    unsafe { core::arch::asm!(".word 0", options(noreturn)); }
}
'''
        _, counts = case('fault then timed survivor',
            {'00fault.rs': fault, '01survivor.rs': single},
            ['IllegalInstruction in application', 'SINGLE TIMER OK'])
        assert counts[1] > 0
    print('EXPERIMENT 5 EDGE CHECKS PASSED', flush=True)


if __name__ == '__main__':
    main()
