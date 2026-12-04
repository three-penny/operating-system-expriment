#!/usr/bin/env python3
"""Validate real ELF files and QEMU output; fail on timeout or unexpected output."""
from pathlib import Path
import re
import struct
import subprocess

ROOT = Path(__file__).resolve().parents[1]
TARGET = "target/riscv64gc-unknown-none-elf/release"


def check_elf(path, entry, slot_end=None):
    data = path.read_bytes()
    assert data[:6] == b"\x7fELF\x02\x01", f"not a little-endian ELF64: {path}"
    assert struct.unpack_from("<H", data, 18)[0] == 243, "not RISC-V"
    assert struct.unpack_from("<Q", data, 24)[0] == entry, f"wrong entry: {path}"
    if slot_end is not None:
        offset = struct.unpack_from("<Q", data, 32)[0]
        size, count = struct.unpack_from("<HH", data, 54)
        for i in range(count):
            kind, _, _, addr, _, _, memsize, _ = struct.unpack_from("<IIQQQQQQ", data, offset + i * size)
            if kind == 1 and memsize:
                assert entry <= addr and addr + memsize <= slot_end, f"segment outside slot: {path}"
    print(f"ELF {path.name}: entry={entry:#x} OK", flush=True)


def run_qemu(root=ROOT):
    firmware = root / "bootloader/opensbi.bin"
    assert firmware.is_file(), f"missing firmware: {firmware}"
    image = root / "os" / TARGET / "os.bin"
    result = subprocess.run(
        ["qemu-system-riscv64", "-machine", "virt", "-smp", "1", "-nographic",
         "-bios", str(firmware), "-device", f"loader,file={image},addr=0x80200000"],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=30,
    )
    output = result.stdout.decode("utf-8").replace("\r", "")
    (root / "os" / TARGET / "qemu-output.txt").write_text(output, encoding="utf-8")
    print(output, flush=True)
    assert result.returncode == 0, f"QEMU exit status: {result.returncode}"
    assert "panicked" not in output.lower() and "[kernel] Panicked" not in output
    assert output.count("All applications completed!") == 1, "no normal completion"
    return output


def main():
    check_elf(ROOT / "os" / TARGET / "os", 0x80200000)
    apps = sorted((ROOT / "user/src/bin").glob("*.rs"))
    assert [p.stem for p in apps] == ["00write_a", "01write_b", "02write_c"]
    for i, app in enumerate(apps):
        base = 0x80400000 + i * 0x20000
        check_elf(ROOT / "user" / TARGET / app.stem, base, base + 0x20000)
    output = run_qemu()
    assert "24301048 余欣泽" in output, "student identity must be valid UTF-8"
    for i in range(3):
        assert f"Loaded app_{i} at {0x80400000 + i * 0x20000:#x}" in output
    rows = re.findall(r"^[ABC]{10} \[\d+/5\]$", output, re.M)
    expected = [f"{letter * 10} [{i}/5]" for i in range(1, 6) for letter in "ABC"]
    assert rows == expected, f"incorrect round-robin order: {rows}"
    results = re.findall(r"^Test write_([abc]) OK!$", output, re.M)
    assert results == list("abc"), f"incorrect completion order: {results}"
    assert output.count("Application exited with code 0") == 3
    assert "Fault" not in output and "IllegalInstruction" not in output
    print("EXPERIMENT 4 CHECKS PASSED", flush=True)


if __name__ == "__main__":
    main()
