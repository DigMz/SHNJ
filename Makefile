.PHONY: run native test release

run:
	cargo leptos watch

# Desktop SDL3 frontend, rendering the same scene as the browser canvas.
native:
	cargo run --no-default-features --features native --bin native

test:
	cargo test -p shnj-core
	cargo leptos end-to-end

release:
	cargo leptos build --release
