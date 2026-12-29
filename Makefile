.PHONY: build spa run dev check test fmt fix clean

build: spa
	cargo build --release

spa:
	cd spa && bun install && bun run build

run: build
	./target/release/k-radio

dev:
	RUST_LOG=debug cargo run

check:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace
	cd spa && bun run check && bun run lint && bun run typecheck && bun run test

test:
	cargo test --workspace
	cd spa && bun run test

fmt:
	cargo fmt --all
	cd spa && bun run format

fix:
	cargo clippy --workspace --all-targets --fix --allow-dirty
	$(MAKE) fmt

clean:
	cargo clean
	rm -rf spa/dist
