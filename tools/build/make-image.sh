#!/bin/sh
# usage: make-image.sh OUTPUT LOADER [KERNEL] [INIT] [SERVICE] [DISPLAY] - builds a bootable FAT image (no root needed).
set -eu
image=$1 loader=$2 kernel=${3:-} init=${4:-} service=${5:-} display=${6:-}
mkdir -p "$(dirname "$image")"
rm -f "$image"
truncate -s 64M "$image"
mformat -i "$image" -F ::
mmd -i "$image" ::/EFI ::/EFI/BOOT ::/lumina
mcopy -i "$image" "$loader" ::/EFI/BOOT/BOOTX64.EFI
if [ -n "$kernel" ]; then
    mcopy -i "$image" "$kernel" ::/lumina/kernel.elf
fi
if [ -n "$init" ]; then
    mcopy -i "$image" "$init" ::/lumina/init.elf
fi
if [ -n "$service" ]; then
    mcopy -i "$image" "$service" ::/lumina/service.elf
fi
if [ -n "$display" ]; then
    mcopy -i "$image" "$display" ::/lumina/display.elf
fi
