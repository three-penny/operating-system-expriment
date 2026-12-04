#!/usr/bin/env python3
"""Exercise scheduler boundaries in a disposable copy, leaving lab sources intact."""
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from verify import ROOT, run_qemu


def run(command, cwd, success=True):
    result = subprocess.run(command, cwd=cwd, text=True, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, timeout=120)
    if (result.returncode == 0) != success:
        print(result.stdout)
        raise AssertionError(f"unexpected exit status {result.returncode}: {command}")
    return result.stdout


def application(name, rounds, seed):
    # Probe all integer callee-saved registers across a real ecall/yield.
    asm = [".section .text", ".global probe", "probe:", "addi sp, sp, -112", "sd ra, 96(sp)"]
    asm += [f"sd s{i}, {i * 8}(sp)" for i in range(12)]
    asm += [f"li s{i}, {seed + i}" for i in range(12)]
    asm += ["li a7, 124", "ecall", "bnez a0, 1f"]
    for i in range(12):
        asm += [f"li t0, {seed + i}", f"bne s{i}, t0, 1f"]
    asm += ["li a0, 0", "j 2f", "1:", "li a0, 1", "2:"]
    asm += [f"ld s{i}, {i * 8}(sp)" for i in range(12)]
    asm += ["ld ra, 96(sp)", "addi sp, sp, 112", "ret"]
    assembly = "\n".join(asm)
    return f'''#![no_std]
#![no_main]
#[macro_use] extern crate user_lib;
core::arch::global_asm!(r#"{assembly}"#);
unsafe extern "C" {{ fn probe() -> usize; }}
static mut COUNTER: usize = 0;
#[unsafe(no_mangle)]
fn main() -> i32 {{
    let mut stack = [{seed}usize; 16];
    let counter = &raw mut COUNTER;
    unsafe {{ assert_eq!(counter.read_volatile(), 0); }}
    for i in 0..{rounds} {{
        unsafe {{ counter.write_volatile(i + 1); }}
        stack[i % 16] += 1;
        core::hint::black_box(&mut stack);
        println!("{name}:{{}}", i);
        assert_eq!(unsafe {{ probe() }}, 0);
        unsafe {{ assert_eq!(counter.read_volatile(), i + 1); }}
        assert_eq!(stack.iter().sum::<usize>(), {seed} * 16 + i + 1);
    }}
    println!("{name}:done");
    0
}}
'''


def main():
    with tempfile.TemporaryDirectory(prefix="lab4-check-") as folder:
        root = Path(folder) / "repo"
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns(
            ".git", "target", "__pycache__", "lab1", "lab2", "lab3", "report", "evidence", "logs"))
        bins = root / "user/src/bin"

        def set_apps(apps):
            for path in bins.glob("*.rs"):
                path.unlink()
            for name, content in apps.items():
                (bins / f"{name}.rs").write_text(content)

        scenarios = [
            ("single task yielding to itself", {"00single": application("S", 7, 100)},
             [f"S:{i}" for i in range(7)] + ["S:done"], 1),
            ("four tasks, early exits, register/stack/BSS preservation",
             {f"0{i}test": application(name, rounds, seed)
              for i, (name, rounds, seed) in enumerate([("A", 1, 100), ("B", 3, 200), ("C", 5, 300), ("D", 2, 400)])},
             ["A:0", "B:0", "C:0", "D:0", "A:done", "B:1", "C:1", "D:1", "B:2", "C:2", "D:done", "B:done", "C:3", "C:4", "C:done"], 4),
        ]
        for title, apps, expected, exits in scenarios:
            set_apps(apps)
            run(["make", "build"], root)
            output = run_qemu(root)
            rows = re.findall(r"^[SABCD]:(?:\d+|done)$", output, re.M)
            assert rows == expected, (title, rows)
            assert output.count("Application exited with code 0") == exits
            print(f"EDGE PASS: {title}", flush=True)

        fault = '''#![no_std]
#![no_main]
extern crate user_lib;
#[unsafe(no_mangle)]
fn main() -> i32 { unsafe { core::arch::asm!("unimp"); } 0 }
'''
        set_apps({"00fault": fault, "01survivor": application("S", 3, 700)})
        run(["make", "build"], root)
        output = run_qemu(root)
        assert output.count("IllegalInstruction in application") == 1
        assert "S:done" in output and output.count("Application exited with code 0") == 1
        print("EDGE PASS: faulted task exits and survivor continues", flush=True)

        set_apps({})
        assert "expected 1..4 applications, got 0" in run(["make", "-C", "user", "build"], root, False)
        set_apps({f"0{i}test": application("S", 1, 100) for i in range(5)})
        assert "expected 1..4 applications, got 5" in run(["make", "-C", "user", "build"], root, False)
        oversized = '''#![no_std]
#![no_main]
extern crate user_lib;
static mut HUGE: [u8; 0x20001] = [0; 0x20001];
#[unsafe(no_mangle)]
fn main() -> i32 { core::hint::black_box(&raw mut HUGE); 0 }
'''
        set_apps({"00oversized": oversized})
        assert "application exceeds its 128 KiB slot" in run(["make", "-C", "user", "build"], root, False)
        print("EDGE PASS: empty, excessive, and oversized applications rejected", flush=True)
    print("EXPERIMENT 4 EDGE CHECKS PASSED", flush=True)


if __name__ == "__main__":
    main()
