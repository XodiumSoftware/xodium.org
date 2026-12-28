# Installation

## Table of Contents

- [Prerequisites](#prerequisites)
- [Build from Source](#build-from-source)
- [Development](#development)
- [Deployment](#deployment)
- [Project Structure](#project-structure)
- [Troubleshooting](#troubleshooting)

---

## Prerequisites

- [Rust](https://rustup.rs/) (nightly, pinned in `rust-toolchain.toml` — required by `wasm_thread`; the file also requests the `rust-src` component and the `wasm32-unknown-unknown` target)
- [Trunk](https://trunkrs.dev/) 0.21.14 — WASM web app bundler
- [sccache](https://github.com/mozilla/sccache) — required by the repository's `rustc-wrapper` configuration
- [just](https://github.com/casey/just) (optional — the task runner used below)
- [fonttools](https://github.com/fonttools/fonttools) (optional — only to regenerate the embedded font subsets; `pip install fonttools`)
- [Node.js](https://nodejs.org/) and [wasm-bindgen-cli](https://crates.io/crates/wasm-bindgen-cli) 0.2.131 (only for `just test`)
- [cargo-machete](https://crates.io/crates/cargo-machete) and [cargo-deny](https://crates.io/crates/cargo-deny) (only for the dependency checks and `just validate`)

### Install Trunk

```bash
cargo install trunk --version 0.21.14 --locked
```

## Build from Source

Build the website for production deployment.

### Setup

1. Clone the repository:

    ```bash
    git clone https://github.com/XodiumSoftware/xodium.org.git
    cd xodium.org
    ```

2. Build for release:

    ```bash
    trunk build --release
    ```

3. The output is in `dist/` directory, ready for deployment

The first build downloads the toolchain pinned in `rust-toolchain.toml` and
recompiles the wasm standard library with atomics and shared memory
(`-Zbuild-std`), so it takes noticeably longer than a plain wasm build. Trunk and
the deployed `_headers` both send COOP/COEP; the app needs that cross-origin
isolation to create its shared wasm memory, and fails to start without it.

## Development

Run a local development server with hot-reload.

### Start Dev Server

```bash
# Release build; this is the honest local preview
trunk serve --release
```

The site will be available at `http://localhost:8080` (or another port if 8080 is in use).

A bare `trunk serve` builds a debug binary that is roughly an order of magnitude
larger and can make the page appear to hang while it loads. Use it only for quick
iteration, not for judging load time or bundle size.

### Live Reload

Trunk automatically rebuilds and reloads the browser when you save a file.

### Requirements

The site renders with GPUI on WebGPU. `trunk serve` sets the `COOP` and `COEP`
headers the renderer needs, so use the dev server rather than opening
`dist/index.html` from disk.

### Build Commands

```bash
# Release build (optimized)
trunk build --release

# Debug build (fast, much larger)
trunk build

# Serve with a specific port
trunk serve --release --port 3000
```

The same flows are available through `just`:

```bash
just build      # trunk build --release
just serve      # debug dev server
just validate   # lint, fmt-check, deps-check, deps-audit, test, doc and build
just deps-audit # cargo-deny license, advisory, ban and source checks
just fonts      # regenerate the embedded Lilex subsets
just test       # run the wasm unit tests under Node
just smoke      # run the separate Firefox startup smoke test
just size       # release build, then print the WASM size
```

### Font Subsets

`src/main.rs` embeds `Lilex-Regular-subset.ttf` and `Lilex-Bold-subset.ttf`. The
full faces in `assets/fonts/lilex/` are kept for regeneration; the subsets cover
printable ASCII plus `·`, `™`, `█`, and `▒`. After adding a glyph to the UI,
extend the `--unicodes` list in the `fonts` recipe and regenerate:

```bash
pip install fonttools
just fonts
```

`just fonts` needs `pyftsubset` on PATH. The OFL licence in
`assets/fonts/lilex/OFL.txt` covers the full faces and the subsets.

### Tests

`just test` runs the pure-helper unit tests with `wasm-bindgen-test` under Node.
The runner must match the `wasm-bindgen` version in `Cargo.lock` (0.2.131):

```bash
cargo install wasm-bindgen-cli --version 0.2.131
just test
```

`cargo binstall wasm-bindgen-cli@0.2.131` is faster when cargo-binstall is
available.

`just smoke` uses a standalone Rust WebDriver harness in `tools/smoke` to start the
release site in Firefox and check WASM loading, canvas initialization, browser errors,
and same-origin asset failures. It is separate from `just validate` and does not use
Node. Install Firefox and geckodriver 0.37.1 first. The harness finds geckodriver on
`PATH` or in `.tools/`; `GECKODRIVER` and `FIREFOX_BINARY` override the corresponding
executable paths.

CI runs the same harness with Firefox 162.0.1, geckodriver 0.37.1 and Xvfb.

```bash
just smoke
```

## Deployment

The site is automatically deployed to Cloudflare Pages via GitHub Actions.

### Automatic Deployment

Every push to `main` or `dev`, manual dispatch, and pull request builds the site.
Successful runs deploy `dist/` to Cloudflare Pages: `main` updates
[xodium.org](https://xodium.org), `dev` uses its branch deployment, and pull requests
receive `https://pr-<number>.xodiumorg.pages.dev` previews. Manual dispatches deploy
the selected ref.

### Manual Deployment

To deploy manually to Cloudflare Pages:

1. Build the site:

    ```bash
    trunk build --release
    ```

2. Deploy using Wrangler:
    ```bash
    npx wrangler pages deploy dist --project-name=xodiumorg
    ```

### Environment Variables

For GitHub Actions deployment, set these secrets:

| Secret                  | Description                                      |
| ----------------------- | ------------------------------------------------ |
| `CLOUDFLARE_API_TOKEN`  | Cloudflare API token with Pages edit permissions |
| `CLOUDFLARE_ACCOUNT_ID` | Your Cloudflare account ID                       |

## Project Structure

```
xodium.org/
├── src/
│   ├── main.rs           # Web entry point, declares the module tree
│   ├── app.rs            # Root view: page column, scroll easing, mobile breakpoint
│   ├── theme.rs          # Palette and font tokens
│   ├── motion.rs         # Easing and eased hover-colour transitions
│   └── components/
│       ├── layout/       # header, hero, subprojects, footer
│       └── ui/           # ascii_art, effect, hatch, icon, ruler, icons/
├── assets/               # Media: fonts/ embedded subsets, static/ copied to dist
├── index.html            # Trunk entry template
├── justfile              # Task runner
├── Trunk.toml            # Trunk configuration
├── .cargo/config.toml    # Default target, threading rustflags, build-std
├── rust-toolchain.toml   # Pinned nightly with rust-src
├── deny.toml             # cargo-deny policy
├── tools/smoke/          # Standalone host-Rust Firefox smoke harness
└── Cargo.toml            # Rust dependencies and release profile
```

## Troubleshooting

### "trunk: command not found"

- Install Trunk: `cargo install trunk --version 0.21.14 --locked`
- Ensure `~/.cargo/bin` is in your PATH

### Build fails with WASM errors

- Install the wasm target from the repository root, so rustup uses the pinned
  toolchain and its `rust-src` component: `rustup target add wasm32-unknown-unknown`.
- `#![feature]` errors mean the stable toolchain is active; the repo pins a dated
  nightly via `rust-toolchain.toml`. Run `rustup show` in the repository root to
  confirm which toolchain resolves.

### Blank canvas

- Confirm you are on `trunk serve`, not a `file://` path — the COOP/COEP headers
  come from the dev server
- GPUI prefers WebGPU and falls back to WebGL; check `chrome://gpu` if neither
  works
- Watch the browser console for WASM panics

### Deploy failed

- Verify `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` secrets are set
- Check token has Pages edit permissions
- Ensure `dist/` directory exists and contains files

### Missing glyph boxes

- The embedded faces are subsets. Add the character to the `--unicodes` list in
  the `fonts` recipe, run `just fonts`, and rebuild.

### Tests fail to start

- `wasm-bindgen-test-runner: command not found` — install `wasm-bindgen-cli`
  0.2.131.
- A runner/`wasm-bindgen` version mismatch — reinstall the CLI version from
  `Cargo.lock`.
- On Windows, use `just test`; the recipe sets `WASM_BINDGEN_BENCH_RESULT` to avoid
  an unescaped-path bug in the 0.2.131 runner.

### Large binary size

The release profile is already optimized for size:

- `opt-level = "s"` — optimize for size, keeping GPUI's per-frame work reasonable
- `lto = true` — link-time optimization
- `codegen-units = 1` — slower but better optimization

`strip = true` is deliberately **not** set: it removes the `target_features`
section, which makes `wasm-bindgen` and `wasm-opt` blind to the enabled Wasm
features. Size reduction comes from `wasm-opt` instead: `index.html` sets
`data-wasm-opt="z"`, so Trunk runs Binaryen `wasm-opt -Oz` over the
`wasm-bindgen` output. Trunk fetches Binaryen itself; no local install is needed.

`panic = "abort"` is deliberately not set: a panic would then kill the WASM
instance with no console trace.

CI reports the release WASM size in the build log and the step summary. Locally,
`just size` builds for release and prints the uncompressed WASM size. If size is
still an issue, check for large dependencies in `Cargo.toml`.

---

<p align="right"><a href="#installation">▲</a></p>
