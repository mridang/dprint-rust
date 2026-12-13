.PHONY: default build build-mago build-stylua build-rumdl build-alejandra lint test docs clean

ROOT_BUILD_DIR := $(abspath build)

default: build

build: build-mago build-stylua build-rumdl build-alejandra

build-mago:
	$(MAKE) -C src/mago build OUT_DIR=$(ROOT_BUILD_DIR)

build-stylua:
	$(MAKE) -C src/stylua build OUT_DIR=$(ROOT_BUILD_DIR)

build-rumdl:
	$(MAKE) -C src/rumdl build OUT_DIR=$(ROOT_BUILD_DIR)

build-alejandra:
	$(MAKE) -C src/alejandra build OUT_DIR=$(ROOT_BUILD_DIR)

lint:
	cargo fmt --all
	$(MAKE) -C src/mago lint
	$(MAKE) -C src/stylua lint
	$(MAKE) -C src/rumdl lint
	$(MAKE) -C src/alejandra lint

test:
	$(MAKE) -C src/mago test
	$(MAKE) -C src/stylua test
	$(MAKE) -C src/rumdl test
	$(MAKE) -C src/alejandra test

docs:
	cargo doc --no-deps -p dprint-plugin-mago -p dprint-plugin-stylua -p dprint-plugin-rumdl -p dprint-plugin-alejandra
	mkdir -p $(ROOT_BUILD_DIR)/docs
	cp -R target/doc/. $(ROOT_BUILD_DIR)/docs

clean:
	cargo clean
	rm -rf $(ROOT_BUILD_DIR)
	git ls-files --others --ignored --exclude-standard --directory | sed 's:/$$::' | while IFS= read -r path; do \
		if git check-attr --all -- "$$path" | grep -q ': clean: keep$$'; then \
			echo "keep $$path"; \
		elif [ "$(DELETE)" = 1 ]; then \
			echo "remove $$path"; rm -rf -- "$$path"; \
		else \
			echo "would remove $$path"; \
		fi; \
	done
