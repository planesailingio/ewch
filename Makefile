# Ewch — common developer and release targets.
# Uses the standard cargo toolchain; the tap targets are outward-facing and
# guarded (see scripts/update-tap.sh).

CARGO ?= cargo
VERSION := $(shell $(CARGO) metadata --no-deps --format-version 1 2>/dev/null | \
	sed -n 's/.*"name":"ewch","version":"\([^"]*\)".*/\1/p')

.PHONY: help build release test lint fmt fmt-check clippy check install clean \
        tap-formula tap-update

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN{FS=":.*?## "}{printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

build: ## Debug build
	$(CARGO) build

release: ## Optimised release build
	$(CARGO) build --release

test: ## Run the test suite (excludes ignored network tests)
	$(CARGO) test --all-features

lint: fmt-check clippy ## Run all lint checks

fmt: ## Format the code
	$(CARGO) fmt --all

fmt-check: ## Check formatting
	$(CARGO) fmt --all --check

clippy: ## Run clippy with warnings as errors
	$(CARGO) clippy --all-targets --all-features -- -D warnings

check: ## Type-check without building artifacts
	$(CARGO) check --all-features

install: ## Install ewch from source
	$(CARGO) install --path .

clean: ## Remove build artifacts
	$(CARGO) clean

tap-formula: ## Generate ewch.rb for the current version (no push)
	@EWCH_TAP_CONFIRM=0 scripts/update-tap.sh $(VERSION) < /dev/null || true

tap-update: ## Generate ewch.rb and push it to the Homebrew tap (prompts first)
	scripts/update-tap.sh $(VERSION)
