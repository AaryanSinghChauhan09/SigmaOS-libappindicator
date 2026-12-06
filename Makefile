.PHONY: build test install clean
build:
	cargo build --release
test:
	cargo test
install:
	cargo install --path . --root "$(DESTDIR)"
clean:
	cargo clean
	rm -rf src/__pycache__ tests/__pycache__
