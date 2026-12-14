# Run in the configured Linux container after loading ~/.cargo/env.
SHELL := /bin/bash
ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST))))
.DEFAULT_GOAL := build
.PHONY: help build run verify clean env user kernel
help:
	@printf '%s\n' 'make build  - build user applications and kernel image' 'make run    - run lab6 Sv39 memory management in QEMU' 'make verify - check memory, isolation, faults, arithmetic and time' 'make verify-edge - test guards, registers and allocator limits in temporary copies' 'make clean  - remove generated build files' 'make env    - prepare the Rust target and tools'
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
	python3 lab6/verify_edges.py
clean:
	$(MAKE) -C "$(ROOT)/user" clean
	$(MAKE) -C "$(ROOT)/os" clean
	rm -f "$(ROOT)/os/src/link_app.S"
	rm -rf "$(ROOT)/lab4/__pycache__"
	rm -rf "$(ROOT)/lab5/__pycache__"
	rm -rf "$(ROOT)/lab6/__pycache__"
