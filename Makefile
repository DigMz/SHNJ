.PHONY: run test release

run:
	cargo leptos watch

test:
	cargo leptos end-to-end

release:
	cargo leptos build --release
