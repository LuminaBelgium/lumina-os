# Inter-process communication (x86_64)

Message passing through bounded endpoints. Policy and queues: `kernel/core/src/ipc.rs`; blocking and peer tracking: `kernel/arch/x86_64/src/thread.rs`.

## Model
- An **endpoint** is a FIFO of 4 messages of at most 64 bytes. There are 4 endpoints.
- A process reaches an endpoint only through a **capability** (endpoint + send and/or receive) in its own table of 4 handles. Only the kernel fills the table, when the process is spawned.
- The kernel stamps each message with the sender's thread slot. A process cannot forge it.
- `send` waits while the queue is full, `receive` while it is empty.

## Blocking
A thread that must wait is marked blocked and its saved `rip` is moved back onto `int 0x80`. Once woken it repeats the call and every check. The kernel therefore never copies into an address space that is not active.

## Peer death
Capabilities are dropped when a process exits or is killed, and threads blocked on those endpoints are woken. `receive` on an empty queue with no other sender, and `send` with no other receiver, return `EPIPE`. Messages already queued can still be received. When the last capability goes, the queue is erased.

## Safety of user buffers
`receive` writes only if every byte is in the user window **and writable by the process** (the kernel's identity mapping would otherwise ignore read-only pages). A refused buffer, or one too small, leaves the message queued.

## Limits
- Deadlock is not detected: two processes waiting on each other stay blocked.
- `EPIPE` only looks at other processes: a process holding both rights on an endpoint can still wait forever if the remaining peers never act.
- The sender number is a thread slot, reused after exit.
- No capability transfer, no system call to create endpoints, no timeouts, no shared memory.
- Wake-up is broadcast: every thread waiting on the endpoint retries.
- Single processor only.
