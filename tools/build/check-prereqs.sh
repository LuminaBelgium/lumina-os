#!/bin/sh
# Reports every missing build/test prerequisite.
status=0
for tool in "${CARGO:-cargo}" qemu-system-x86_64 mformat mcopy mmd timeout; do
    command -v "$tool" >/dev/null || { echo "missing: $tool"; status=1; }
done
for file in "${OVMF_CODE:-/usr/share/OVMF/OVMF_CODE_4M.fd}" "${OVMF_VARS:-/usr/share/OVMF/OVMF_VARS_4M.fd}"; do
    [ -r "$file" ] || { echo "missing: $file"; status=1; }
done
[ $status -eq 0 ] && echo "prerequisites OK"
exit $status
