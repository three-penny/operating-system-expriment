.PHONY: build clean run verify
build run verify:
	$(MAKE) -C os $@
clean:
	$(MAKE) -C user clean
	$(MAKE) -C os clean
