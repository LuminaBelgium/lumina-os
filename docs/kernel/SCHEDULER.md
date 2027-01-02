# Kernel threads and scheduler (x86_64)

## Policy
`kernel/core/src/scheduler.rs`, unit-tested on the host. Fixed priorities; round-robin between threads of equal priority; a thread can sleep for a number of ticks or exit. The table has a fixed size. The boot context is the idle thread (priority 0) and never sleeps or exits.

## Context switch
`kernel/arch/x86_64/src/thread.rs`. A thread that is not running is a `TrapFrame` on its own stack. The timer interrupt (every 10 ms) and the yield vector (48) ask the scheduler for the next frame, and the common stub returns through it with `iretq`. The general registers are the whole context: the kernel is built without SSE, and x87/SSE instructions fault in ring 3. Switching to a user thread also sets `TSS.RSP0` and CR3.

## Stacks
Seven static 16 KiB thread stacks, each above an unmapped 4 KiB guard page. An overflow ends in a double fault on the IST stack, which names the thread slot.

## Locking rules
- The thread table, the heap and each serial log line are protected by masking interrupts. This is only valid on one processor.
- Interrupt handlers must not allocate.

## Tests
Host: turn taking, priority, sleep and wake, slot reuse. QEMU: two threads that never yield both make progress, callee-saved registers (r12-r15) keep their values across preemption, a higher-priority sleeper wakes on time and is not preempted by lower ones, and a thread stack overflow hits its guard page.

## Limitations
- A process has exactly one thread; there is no IPC. See [SYSCALL_ABI.md](SYSCALL_ABI.md).
- Strict priorities can starve lower ones; there is no priority inheritance.
- No blocking other than sleep, no join, no return value, no way to stop another thread.
- A kernel panic or fault in any thread stops the machine.
- Not tested on hardware, no SMP.
