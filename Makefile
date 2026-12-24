.PHONY: run-python run-rust

# Default day if not specified
day ?= 01
# Default year if not specified
year ?= 2026

run-python:
	python3 $(year)/python/day$(day).py

run-rust:
	cd $(year)/rust && cargo run --bin day$(day)