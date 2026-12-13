# Run in the configured Linux container after loading ~/.cargo/env.
SHELL := /bin/bash
ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST))))
.DEFAULT_GOAL := build
.PHONY: help build run verify clean env user kernel
help:
	@printf '%s\n' 'make build  - build user applications and kernel image' 'make run    - run the preemptive OS with OpenSBI in QEMU' 'make verify - check ELF addresses, arithmetic, time, and shutdown' 'make verify-edge - test preemption and registers in temporary copies' 'make clean  - remove generated build files' 'make env    - prepare the Rust target and tools'
env:
	$(MAKE) -C "$(ROOT)/os" env
user:
	$(MAKE) -C "$(ROOT)/user" build
kernel:
	$(MAKE) -C "$(ROOT)/os" build
build: kernel
run:
	$(MAKE) -C "$(ROOT)/os" run
verify:
	$(MAKE) -C "$(ROOT)/os" verify
.PHONY: verify-edge
verify-edge:
	python3 lab5/verify_edges.py
clean:
	$(MAKE) -C "$(ROOT)/user" clean
	$(MAKE) -C "$(ROOT)/os" clean
	rm -f "$(ROOT)/os/src/link_app.S"
	rm -rf "$(ROOT)/lab4/__pycache__"
	rm -rf "$(ROOT)/lab5/__pycache__"
