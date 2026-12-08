all: test

run:
	cls
	cargo run -- -b ./blocklist.txt

test:
	cls
	cargo test
