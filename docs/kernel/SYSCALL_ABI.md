# System call ABI, version 1 (x86_64)

Unstable: it may change without notice until a release says otherwise.

`int 0x80`, number in `rax`, arguments in `rdi` and `rsi`, result in `rax`. Negative results are errors. Other registers are preserved. Constants: `kernel/core/src/syscall.rs`.

| Number | Call | Result |
|---|---|---|
| 0 | `abi_version()` | 1 |
| 1 | `exit(code)` | does not return |
| 2 | `write(pointer, length)` | length; one serial log line, at most 256 bytes of UTF-8, control characters replaced |
| 3 | `yield()` | 0 |
| 4 | `sleep(ticks)` | 0; at most 6000 ticks (60 s) |
| 5 | `clock()` | timer ticks since boot (100 Hz) |

| Error | Meaning |
|---|---|
| -1 `ENOSYS` | unknown number |
| -2 `EFAULT` | buffer is not mapped user memory |
| -3 `EINVAL` | argument out of range or not UTF-8 |

## Initial process state
Entry at `0x80_0000_0000`, `rsp` at the top of the stack page, two arguments in `rdi` and `rsi`, every other general register zero.

## What ring 3 cannot do
Access kernel memory, write its code, execute its stack, run privileged or port instructions, use x87/SSE, `syscall` or `sysenter`, or raise any vector but `0x80`. Each attempt kills the process and leaves the kernel running.

## Not there yet
No capabilities or permissions, no memory, process or IPC calls, no ELF loader for user programs, no `init`. The test program is assembly built into the kernel image.
