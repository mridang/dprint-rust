.PHONY: build clean test lint

PLUGIN := stylua
OUT_DIR ?= $(abspath ../../build)
ROOT := $(abspath ../..)
TARGET := wasm32-unknown-unknown

build:
	mkdir -p $(OUT_DIR)
	cargo build -p dprint-plugin-stylua --target $(TARGET) --release
	cp $(ROOT)/target/$(TARGET)/release/dprint_plugin_stylua.wasm $(OUT_DIR)/$(PLUGIN).wasm
	cp schema.json $(OUT_DIR)/$(PLUGIN).schema.json
	version=$$(cat VERSION); \
	checksum=$$(shasum -a 256 $(OUT_DIR)/$(PLUGIN).wasm | cut -d " " -f 1); \
	printf '{"schemaVersion":1,"url":"https://github.com/mridang/dprint-plugin-rusty/releases/download/v%s/%s.wasm","version":"%s","checksum":"%s"}\n' "$$version" "$(PLUGIN)" "$$version" "$$checksum" > $(OUT_DIR)/$(PLUGIN).latest.json

test:
	cargo test -p dprint-plugin-stylua -- --nocapture

lint:
	cargo clippy -p dprint-plugin-stylua --all-targets -- -D warnings

clean:
	rm -f $(OUT_DIR)/$(PLUGIN).wasm
