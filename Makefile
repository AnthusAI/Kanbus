.PHONY: build check-toolchaincheck-python check-rust check-parity check-all fmt test codeql-local

LANGS ?= python,javascript-typescript
NO_FAIL ?= 0

# Fail before the slow UI build if the first cargo on PATH is too old (an old
# /usr/local/bin/cargo once left an asset-less kbsc installed).
check-toolchain:
	@need=$$(sed -n 's/^rust-version *= *"\(.*\)"/\1/p' rust/Cargo.toml); have=$$(cargo --version | awk '{print $$2}'); \
	if [ "$$(printf '%s\n%s\n' "$$need" "$$have" | sort -V | head -1)" != "$$need" ]; then \
	echo "error: $$(command -v cargo) is cargo $$have but rust >= $$need is required; put ~/.cargo/bin first on PATH"; exit 1; fi

build: check-toolchain
	cd packages/ui && npm install && npm run build
	cd apps/console && npm install && npm run build
	mkdir -p rust/embedded_assets && rm -rf rust/embedded_assets/console && cp -r apps/console/dist rust/embedded_assets/console
	test -f rust/embedded_assets/console/index.html || { echo "error: console bundle missing from rust/embedded_assets/console"; exit 1; }
	cd rust && cargo install --path . --locked --force

check-python:
	cd python && black --check .
	cd python && ruff check .
	cd python && behave

check-rust:
	cd rust && cargo fmt --check
	cd rust && cargo clippy -- -D warnings
	cd rust && cargo test

check-parity:
	python tools/check_spec_parity.py

check-all: check-python check-rust check-parity

fmt:
	cd python && black .
	cd python && ruff check . --fix
	cd rust && cargo fmt

test:
	cd python && behave
	cd rust && cargo test

codeql-local:
	@NO_FAIL_FLAG=""; \
	case "$(NO_FAIL)" in 1|true|yes) NO_FAIL_FLAG="--no-fail";; esac; \
	echo "Running CodeQL locally for languages: $(LANGS)"; \
	bash tools/run_codeql_local.sh --lang "$(LANGS)" $$NO_FAIL_FLAG
