# Override CARGO / TARGET_FLAGS for toolchains without prebuilt targets (docs/development/BUILDING.md).
CARGO ?= cargo
TARGET_FLAGS ?=
OVMF_CODE ?= /usr/share/OVMF/OVMF_CODE_4M.fd
OVMF_VARS ?= /usr/share/OVMF/OVMF_VARS_4M.fd
export OVMF_CODE OVMF_VARS

LOADER := target/x86_64-unknown-uefi/release/lumina-boot.efi
KERNEL := target/x86_64-unknown-none/release/lumina-kernel
BUILD_KERNEL = $(CARGO) build $(TARGET_FLAGS) --release -p lumina-kernel --target x86_64-unknown-none

# Kernel builds that must die in a specific way (see tools/testing/boot-test.sh).
FAULTS := fault write-text exec-data null-read stack-overflow thread-overflow

.PHONY: prereqs loader kernel boot-image run debug check test boot-test clean

prereqs:
	sh tools/build/check-prereqs.sh

loader:
	$(CARGO) build $(TARGET_FLAGS) --release -p lumina-boot --target x86_64-unknown-uefi

kernel:
	$(BUILD_KERNEL)

boot-image: loader kernel
	sh tools/build/make-image.sh build/lumina.img $(LOADER) $(KERNEL)

run: boot-image
	sh tools/testing/qemu.sh build/lumina.img

# Waits for GDB on :1234.
debug: boot-image
	sh tools/testing/qemu.sh build/lumina.img -s -S

check:
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy -p lumina-kernel-core --all-targets -- -D warnings
	$(CARGO) clippy $(TARGET_FLAGS) -p lumina-boot --target x86_64-unknown-uefi -- -D warnings
	$(CARGO) clippy $(TARGET_FLAGS) -p lumina-kernel --target x86_64-unknown-none --all-features -- -D warnings

boot-test: loader
	mkdir -p build
	$(BUILD_KERNEL) --features qemu-exit
	sh tools/build/make-image.sh build/test-ok.img $(LOADER) $(KERNEL)
	for fault in $(FAULTS); do \
		$(BUILD_KERNEL) --features qemu-exit,test-$$fault && \
		sh tools/build/make-image.sh build/test-$$fault.img $(LOADER) $(KERNEL) || exit 1; \
	done
	sh tools/build/make-image.sh build/test-nokernel.img $(LOADER)
	sh tools/testing/boot-test.sh build

test: check
	$(CARGO) test -p lumina-kernel-core
	$(MAKE) boot-test

clean:
	$(CARGO) clean
	rm -rf build
