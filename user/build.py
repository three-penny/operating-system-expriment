#!/usr/bin/env python3
"""Link each sorted application into its own 128 KiB slot (lab4)."""
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent
BASE_ADDRESS = 0x80400000
STEP = 0x20000
MAX_APP_NUM = 4


def main():
    apps = sorted((ROOT / "src/bin").glob("*.rs"))
    if not 1 <= len(apps) <= MAX_APP_NUM:
        raise SystemExit(f"expected 1..{MAX_APP_NUM} applications, got {len(apps)}")
    template = (ROOT / "src/linker.ld").read_text()
    out = ROOT / "target/linkers"
    out.mkdir(parents=True, exist_ok=True)
    for index, app in enumerate(apps):
        address = BASE_ADDRESS + index * STEP
        linker = out / f"{app.stem}.ld"
        linker.write_text(template.replace(hex(BASE_ADDRESS), hex(address)))
        subprocess.run(
            ["cargo", "rustc", "--release", "--bin", app.stem,
             "--", "-C", f"link-arg=-T{linker}"], cwd=ROOT, check=True
        )
        print(f"[build.py] application {app.stem} start with address {address:#x}", flush=True)


if __name__ == "__main__":
    main()
