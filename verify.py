"""Run in the integrated lab7 directory, after make build."""
from pathlib import Path
import os, select, subprocess, time, re
os.chdir(Path(__file__).parent)
kernel='os/target/riscv64gc-unknown-none-elf/release/os.bin'
proc=subprocess.Popen(['qemu-system-riscv64','-machine','virt','-smp','1','-nographic','-bios','bootloader/opensbi.bin','-device',f'loader,file={kernel},addr=0x80200000'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
log=bytearray()
def until(marker,start):
    end=time.monotonic()+9
    while marker not in log[start:]:
        if time.monotonic()>end or proc.poll()!=None:raise RuntimeError(log[-1200:].decode(errors='replace'))
        if select.select([proc.stdout],[],[],.2)[0]:
            log.extend(os.read(proc.stdout.fileno(),4096))
    return log[start:].decode().replace('\r','')
def run(name,expected,code=0):
    start=len(log)
    for b in (name+'\r').encode():
        proc.stdin.write(bytes([b]))
        proc.stdin.flush()
        time.sleep(.012)
    result=until(b'>> ',start)
    assert expected in result and f'exited with code {code}\n' in result,result
    return result
try:
    boot=until(b'>> ',0)
    assert 'Rust user shell' in boot and '15 applications' in boot
    run('fork_test','fork_test OK')
    old=len(log)
    run('orphan_test','without wait')
    adopt=until(b'exit_code=17',old)
    m=re.search('leaving child ([0-9]+) without wait',adopt)
    assert m and f'pid={m[1]}, exit_code=17' in adopt
    run('00power_3','Test power_3 OK!')
    run('03sleep','Test sleep OK!')
    run('06cross_page','Test cross_page OK!')
    run('abc_not_exist','Error when executing!',-4)
    run('10survivor','Test survivor OK!')
    for _ in range(10):run('fork_test','fork_test OK')
    assert b'panic' not in log.lower()
    print('PASS: boot, fork, waitpid, orphan adoption, power, sleep, cross-page, exec failure, survivor, 10 repeat runs')
finally:
    proc.terminate()
    proc.wait(timeout=4)
    Path('serial.log').write_bytes(log.replace(b'\r',b''))
