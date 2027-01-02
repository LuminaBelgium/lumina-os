#!/bin/sh
# Boots the test images and checks both serial output and QEMU exit status.
set -u
build=$1
here=$(dirname "$0")
failed=0

# usage: check NAME EXPECTED_STATUS LINE...
check() {
    name=$1 expected=$2
    shift 2
    log=$build/$name.log
    timeout 90 sh "$here/qemu.sh" "$build/$name.img" >"$log" 2>&1
    status=$?
    ok=1
    [ "$status" -eq "$expected" ] || { echo "$name: exit $status, expected $expected"; ok=0; }
    for line in "$@"; do
        grep -aqF "$line" "$log" || { echo "$name: missing output: $line"; ok=0; }
    done
    if [ $ok -eq 1 ]; then
        echo "PASS $name"
    else
        echo "FAIL $name (log: $log)"
        failed=1
    fi
}

check test-ok 33 "LUMINA OS" "Bootloader initialized" "Architecture: x86_64" "Firmware: UEFI" \
    "Memory map acquired" "Kernel loading..." "LUMINA KERNEL" "Boot information v4 accepted" "Framebuffer: 1280x800" "init: pid" "init: exited cleanly" \
    "GDT and IDT loaded" "exception 3 (breakpoint)" "Physical memory:" "Paging: W^X enabled" \
    "Heap: self-test passed" "Timer: 10 ticks" "Threads: sleep and priority passed" \
    "Threads: preemption and register preservation passed" \
    "user[1]: hello from ring 3?FATAL forged" "killed: exception 14, error 0x5," \
    "User mode: system calls, isolation and protections passed" \
    "IPC: blocking, ordering, rights and peer death passed" "Kernel initialized" \
    "init: service ready over IPC" "init: 4096 bytes read through shared memory" "init: write to read-only memory was stopped" \
    "display: framebuffer handed to user space" "init: desktop drawn by the display server"
# init is mandatory and validated before anything runs.
check test-noinit 35 "IPC: blocking" "init: missing"
check test-noservice 35 "user[1]: init: starting" "init: failed"
check test-badinit 35 "init: rejected: BadMagic"
# Without a display adapter the kernel still boots, on serial only.
cp "$build/test-ok.img" "$build/test-nodisplay.img"
QEMU_EXTRA="-vga none" check test-nodisplay 33 "Framebuffer: unavailable" "init: no display" "init: service ready over IPC" "init: 4096 bytes read through shared memory" "init: write to read-only memory was stopped" "init: exited cleanly"
check test-fault 35 "FATAL exception 6"
# Each protection must actually fault, with the exact page-fault error code.
check test-write-text 35 "FATAL exception 14, error 0x3,"
check test-exec-data 35 "FATAL exception 14, error 0x11,"
check test-null-read 35 "FATAL exception 14, error 0x0,"
check test-stack-overflow 35 "FATAL exception 8," "Stack overflow: guard page of the boot stack"
# A thread stack has its own guard page.
check test-thread-overflow 35 "Threads: preemption" "FATAL exception 8," \
    "Stack overflow: guard page of thread 1"
# The firmware keeps running after a loader error, so the timeout (124) is expected.
check test-nokernel 124 'BOOT ERROR: cannot read \lumina\kernel.elf'
exit $failed
