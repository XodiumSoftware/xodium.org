# Installation

## Table of Contents

- [Prerequisites](#prerequisites)
- [Build from Source](#build-from-source)
- [Development](#development)
- [Deployment](#deployment)
- [Troubleshooting](#troubleshooting)

---

## Prerequisites

- [Rust](https://rustup.rs/) (nightly — required by `wasm_thread`; the `rust-src` component is needed to rebuild the wasm standard library with atomics)
- [Trunk](https://trunkrs.dev/) — WASM web app bundler

### Install Trunk

```bash
cargo install trunk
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

The first build recompiles the wasm standard library with atomics and shared memory (`-Zbuild-std`), so it takes noticeably longer than a plain wasm build. Trunk and the deployed `_headers` both send COOP/COEP; the app needs that cross-origin isolation to create its shared wasm memory, and fails to start without it.

## Development

Run a local development server with hot-reload.

### Start Dev Server

```bash
trunk serve
```

The site will be available at `http://localhost:8080` (or another port if 8080 is in use).

### Live Reload

Trunk automatically rebuilds and reloads the browser when you save a file.

### Requirements

The site renders with GPUI on WebGPU. `trunk serve` sets the `COOP` and `COEP`
headers the renderer needs, so use the dev server rather than opening
`dist/index.html` from disk.

### Build Commands

```bash
# Development build
trunk build

# Release build (optimized)
trunk build --release

# Serve with specific port
trunk serve --port 3000
```

## Deployment

The site is automatically deployed to Cloudflare Pages via GitHub Actions.

### Automatic Deployment

On every push to `main`:

1. GitHub Actions builds the site with `trunk build --release`
2. The `dist/` directory is deployed to Cloudflare Pages
3. The site is available at [xodium.org](https://xodium.org)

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
│   ├── main.rs           # Web entry point
│   ├── app.rs            # Root view
│   └── components/
│       ├── layout/       # Header, Hero, Subprojects, Footer
│       └── ui/           # ascii_art, spotlight, icons/
├── assets/               # Media: fonts/ embedded, static/ copied to dist
├── index.html            # Trunk entry template
├── justfile              # Task runner
├── Trunk.toml            # Trunk configuration
├── .cargo/config.toml    # Default build target
└── Cargo.toml            # Rust dependencies
```

## Troubleshooting

### "trunk: command not found"

- Install Trunk: `cargo install trunk`
- Ensure `~/.cargo/bin` is in your PATH

### Build fails with WASM errors

- Install the wasm32 target on the nightly toolchain:
    ```bash
    rustup target add wasm32-unknown-unknown --toolchain nightly
    ```
- `#![feature]` errors mean the stable toolchain is active; the repo pins nightly
  via `rust-toolchain.toml`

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

### Large binary size

The release profile is already optimized for size:

- `opt-level = "s"` — optimize for size, keeping GPUI's per-frame work reasonable
- `lto = true` — link-time optimization
- `codegen-units = 1` — slower but better optimization
- `strip = true` — remove debug symbols

`panic = "abort"` is deliberately not set: a panic would then kill the WASM
instance with no console trace.

If size is still an issue, check for large dependencies in `Cargo.toml`.

---

<p align="right"><a href="#readme-top">▲</a></p>
