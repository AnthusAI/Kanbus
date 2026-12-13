# Local coverage and ratchet commands

Commands behind the coverage quality gate in AGENTS.md. Policy and baselines: [RUST_COVERAGE.md](../RUST_COVERAGE.md).

## Coverage ratchet

Coverage is enforced with a frozen ratchet baseline in:

- `config/coverage-baselines.json`
  - `python_line_coverage: 80.5`
  - `rust_line_coverage: 65.0`
  - `max_gap_points: 15.5`

Run the ratchet gate locally:

```bash
python tools/coverage_ratchet.py \
  --python-xml coverage-python/coverage.xml \
  --rust-xml coverage-rust/cobertura.xml \
  --baseline-file config/coverage-baselines.json
```

Only update baselines intentionally:

```bash
python tools/coverage_ratchet.py \
  --python-xml coverage-python/coverage.xml \
  --rust-xml coverage-rust/cobertura.xml \
  --baseline-file config/coverage-baselines.json \
  --update-baseline
```

For shared-module deltas:

```bash
python tools/coverage_parity_report.py \
  --python-xml coverage-python/coverage.xml \
  --rust-xml coverage-rust/cobertura.xml
```

## Rust and Python coverage runs

### Required toolchain

`rust-toolchain.toml` pins only the channel and the minimal profile, so CI and release tooling never install optional components implicitly. CI jobs request components through the `components:` input of the Rust setup action. Locally, add what you need once:
```bash
rustup component add rustfmt clippy llvm-tools-preview
cargo install cargo-llvm-cov --locked
```

### Console assets (required for `embed-assets`)
```bash
(cd packages/ui && npm ci && npm run build)
(cd apps/console && npm ci && npm run build)
rm -rf rust/embedded_assets/console
cp -R apps/console/dist rust/embedded_assets/console
```

### Rust coverage run
```bash
cd rust
mkdir -p ../coverage-rust
cargo llvm-cov --locked --no-report --all-features --lib --bins --tests --ignore-filename-regex "features/steps/.*"
cargo llvm-cov report --locked --cobertura --output-path ../coverage-rust/cobertura.xml
```

### Python coverage run (explicit tests, helper disabled by default)
```bash
cd python
python -m coverage erase
python -m coverage run --source=kanbus -m pytest
KANBUS_ENABLE_COVERAGE_HELPER=0 python -m coverage run --append --source=kanbus -m behave
python -m coverage xml -o ../coverage-python/coverage.xml
```
