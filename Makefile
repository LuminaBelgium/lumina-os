# Override CARGO / TARGET_FLAGS for toolchains without prebuilt targets (docs/development/BUILDING.md).
CARGO ?= cargo
TARGET_FLAGS ?=
OVMF_CODE ?= /usr/share/OVMF/OVMF_CODE_4M.fd
OVMF_VARS ?= /usr/share/OVMF/OVMF_VARS_4M.fd
export OVMF_CODE OVMF_VARS

LOADER := target/x86_64-unknown-uefi/release/lumina-boot.efi
KERNEL := target/x86_64-unknown-none/release/lumina-kernel
INIT := target/init/x86_64-unknown-none/release/lumina-init
# init is linked in the user window: position independent code, fixed-address output.
SERVICE := target/init/x86_64-unknown-none/release/lumina-service
DISPLAY_SERVER := target/init/x86_64-unknown-none/release/lumina-display
BUILD_INIT = RUSTFLAGS="-C relocation-model=pic -C link-arg=--no-pie -C link-arg=-T$(CURDIR)/userspace/init/linker.ld" \
	$(CARGO) build $(TARGET_FLAGS) --release -p lumina-init --target x86_64-unknown-none --target-dir target/init
BUILD_KERNEL = $(CARGO) build $(TARGET_FLAGS) --release -p lumina-kernel --target x86_64-unknown-none

# Kernel builds that must die in a specific way (see tools/testing/boot-test.sh).
FAULTS := fault write-text exec-data null-read stack-overflow thread-overflow

.PHONY: ui-test screenshot init prereqs loader kernel boot-image run debug check test boot-test clean

prereqs:
	sh tools/build/check-prereqs.sh

loader:
	$(CARGO) build $(TARGET_FLAGS) --release -p lumina-boot --target x86_64-unknown-uefi

kernel:
	$(BUILD_KERNEL)

init:
	$(BUILD_INIT)

# Drives the real desktop with emulated mouse and keyboard, saving screenshots to build/ui/.
ui-test: loader init
	mkdir -p build
	$(BUILD_KERNEL) --features qemu-exit
	sh tools/build/make-image.sh build/ui.img $(LOADER) $(KERNEL) $(INIT) $(SERVICE) $(DISPLAY_SERVER)
	python3 tools/testing/ui-test.py build/ui.img build/ui

# Boots the image in QEMU and saves what the kernel draws to build/screen.ppm.
screenshot: boot-image
	python3 tools/testing/screenshot.py build/lumina.img build/screen.ppm

boot-image: loader kernel init
	sh tools/build/make-image.sh build/lumina.img $(LOADER) $(KERNEL) $(INIT) $(SERVICE) $(DISPLAY_SERVER)

run: boot-image
	sh tools/testing/qemu.sh build/lumina.img

# Waits for GDB on :1234.
debug: boot-image
	sh tools/testing/qemu.sh build/lumina.img -s -S

check:
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy -p lumina-kernel-core -p lumina-wm --all-targets -- -D warnings
	$(CARGO) clippy $(TARGET_FLAGS) -p lumina-boot --target x86_64-unknown-uefi -- -D warnings
	$(CARGO) clippy $(TARGET_FLAGS) -p lumina-kernel --target x86_64-unknown-none --all-features -- -D warnings
	$(CARGO) clippy $(TARGET_FLAGS) -p lumina-init --target x86_64-unknown-none -- -D warnings

boot-test: loader init
	mkdir -p build
	$(BUILD_KERNEL) --features qemu-exit,autoquit
	sh tools/build/make-image.sh build/test-ok.img $(LOADER) $(KERNEL) $(INIT) $(SERVICE) $(DISPLAY_SERVER)
	sh tools/build/make-image.sh build/test-noinit.img $(LOADER) $(KERNEL)
	sh tools/build/make-image.sh build/test-noservice.img $(LOADER) $(KERNEL) $(INIT)
	sh tools/build/make-image.sh build/test-badinit.img $(LOADER) $(KERNEL) Cargo.toml
	for fault in $(FAULTS); do \
		$(BUILD_KERNEL) --features qemu-exit,autoquit,test-$$fault && \
		sh tools/build/make-image.sh build/test-$$fault.img $(LOADER) $(KERNEL) $(INIT) $(SERVICE) $(DISPLAY_SERVER) || exit 1; \
	done
	sh tools/build/make-image.sh build/test-nokernel.img $(LOADER)
	sh tools/testing/boot-test.sh build

test: check
	$(CARGO) test -p lumina-kernel-core -p lumina-wm
	$(MAKE) boot-test
	$(MAKE) ui-test
	$(MAKE) screenshot

clean:
	$(CARGO) clean
	rm -rf build
