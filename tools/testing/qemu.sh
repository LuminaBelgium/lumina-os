#!/bin/sh
# usage: qemu.sh IMAGE [extra qemu args] - boots IMAGE with OVMF, serial on stdout.
set -eu
image=$1
shift
vars=$image.vars
cp "${OVMF_VARS:-/usr/share/OVMF/OVMF_VARS_4M.fd}" "$vars"
exec qemu-system-x86_64 \
    -machine q35 -m 256M -display none ${QEMU_CONSOLE:--serial stdio -monitor none} -no-reboot -net none \
    -drive if=pflash,format=raw,readonly=on,file="${OVMF_CODE:-/usr/share/OVMF/OVMF_CODE_4M.fd}" \
    -drive if=pflash,format=raw,file="$vars" \
    -drive format=raw,file="$image" \
    -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
    ${QEMU_EXTRA:-} "$@"
