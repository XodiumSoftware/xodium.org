# Install `just` once: https://github.com/casey/just

[windows]
set shell := ["powershell.exe", "-NoProfile", "-Command"]

_default:
    @just --list

_dist := "dist"
_wasm := "target/wasm32-unknown-unknown/release/xodium.wasm"
_host := `rustc --print host-tuple`

lint:
    cargo clippy --all-targets --all-features -- -W clippy::pedantic -D warnings

fmt-check:
    cargo fmt --all -- --check

fmt:
    cargo fmt --all

# Run the pure-helper tests under Node.
[unix]
test:
    WASM_BINDGEN_BENCH_RESULT=/wbg_benchmark.json cargo test --target wasm32-unknown-unknown

[windows]
test:
    $env:WASM_BINDGEN_BENCH_RESULT = "/wbg_benchmark.json"; cargo test --target wasm32-unknown-unknown

smoke:
    cargo run --locked --manifest-path tools/smoke/Cargo.toml --target {{ _host }}

build:
    trunk build --release

# Regenerate the embedded Lilex subsets.
fonts:
    pyftsubset assets/fonts/lilex/Lilex-Regular.ttf --output-file=assets/fonts/lilex/Lilex-Regular-subset.ttf --unicodes="U+0020-007E,U+00B7,U+2122,U+2588,U+2592" --layout-features="*" --name-IDs="*" --name-languages="*" --notdef-outline --recommended-glyphs
    pyftsubset assets/fonts/lilex/Lilex-Bold.ttf --output-file=assets/fonts/lilex/Lilex-Bold-subset.ttf --unicodes="U+0020-007E,U+00B7,U+2122,U+2588,U+2592" --layout-features="*" --name-IDs="*" --name-languages="*" --notdef-outline --recommended-glyphs

serve:
    trunk serve

clean:
    trunk clean

deps-check:
    cargo machete

deps-audit:
    cargo deny check

[unix]
size: build
    ls -l {{ _wasm }}

[windows]
size: build
    Get-Item "{{ _wasm }}" | Select-Object Name, Length

[unix]
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

[windows]
doc:
    $env:RUSTDOCFLAGS = "-D warnings"; cargo doc --no-deps

validate: lint fmt-check deps-check deps-audit test doc build
