TARGET := riscv64gc-unknown-none-elf
MODE := release
APP_DIR := src/bin
TARGET_DIR := target/$(TARGET)/$(MODE)
APPS := $(sort $(patsubst $(APP_DIR)/%.rs,%,$(wildcard $(APP_DIR)/*.rs)))
ELFS := $(addprefix $(TARGET_DIR)/,$(APPS))
BINS := $(addsuffix .bin,$(ELFS))
OBJCOPY := rust-objcopy --binary-architecture=riscv64

.DEFAULT_GOAL := build
.PHONY: build elf binary clean

elf:
	cargo build --release --bins

binary: elf
	@set -e; for elf in $(ELFS); do $(OBJCOPY) $$elf --strip-all -O binary $$elf.bin; done

build: binary

clean:
	cargo clean
