.PHONY: build release run test fmt clippy install uninstall clean

build:
	cargo build

release:
	cargo build --release

run:
	cargo run --release

test:
	cargo test

fmt:
	cargo fmt

clippy:
	cargo clippy --all-targets

install:
	cargo install --path . --force

uninstall:
	cargo uninstall macscope

clean:
	cargo clean
