---
title: Architecture
description: The intended technical architecture of Lumina.
---

# Architecture overview

**This describes the intended architecture, not a completed implementation.**

## Kernel model

Lumina targets a hybrid microkernel design. The kernel should retain only mechanisms requiring privileged execution; policy-heavy services should run in isolated user space.

Expected kernel responsibilities include address-space and memory-management primitives, thread scheduling, interrupt handling, capability enforcement, IPC primitives and controlled device access.

Expected user-space services include drivers where practical, filesystem and storage, networking, service supervision, configuration and updates.

## Boot

UEFI is the initial boot path. The first milestone targets x86_64. Boot code must validate and pass a versioned boot-information structure to the kernel.

## IPC and security

Prefer explicit typed message contracts and capability-mediated access. Define ownership, lifetime, cancellation and failure behavior before stabilizing an IPC ABI.

## Multi-architecture

Keep architecture-specific code behind narrow interfaces. Do not claim ARM64 or RISC-V support until each target has independent builds and tests.
