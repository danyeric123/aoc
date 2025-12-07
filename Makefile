.PHONY: run-python run-rust

# Default day if not specified
day ?= 01

run-python:
	python3 2025/python/day$(day).py

run-rust:
	cd 2025/rust && cargo run --bin day$(day)