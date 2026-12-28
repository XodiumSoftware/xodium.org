# xodium.org — Claude Code Context

## Project at a Glance

- **Name:** xodium
- **Type:** Single-page site rendered to a canvas
- **Framework:** GPUI (Zed's GPU-accelerated Rust UI framework), web backend
- **Build Tool:** Trunk 0.21.14
- **Language:** Rust (Edition 2024)
- **Toolchain:** nightly (pinned in `rust-toolchain.toml`) — required by `wasm_thread`
- **Target:** WebAssembly (`wasm32-unknown-unknown`)
- **Deployment:** Cloudflare Pages

## APIs & Tools

| Category       | Technology                | Purpose                          |
| -------------- | ------------------------- | -------------------------------- |
| **Framework**  | GPUI                           | Elements, layout, `App`/`Window` |
| **Backend**    | `gpui_platform_web` (web)      | Binds GPUI to the browser        |
| **Renderer**   | WebGPU, WebGL fallback         | Canvas painting                  |
| **Build Tool** | Trunk 0.21.14                  | WASM bundler + dev server        |
| **Docs**       | rustdoc (via `cargo doc`)      | API documentation                |

### GPUI Resources

- **Site**: https://gpui.rs/
- **Book / examples**: https://github.com/zed-industries/gpui/tree/main/crates/gpui
- **Web example**: `crates/gpui_platform_web/examples/hello_web`

GPUI is published from `zed-industries/gpui` as the `gpui` and
`gpui_platform_web` crates. The platform crate pins the rest of the family to its
own exact version, so keep the direct `gpui` and `gpui_platform_web` dependencies
on the same version and bump both together or the graph will not resolve.

### Trunk Resources

- **Documentation**: https://trunkrs.dev/
- **Quick Start**: `trunk serve` (dev), `trunk build --release` (production)

## Quick Commands

```bash
# Serve locally (release build; a bare `trunk serve` builds a debug binary
# roughly an order of magnitude larger)
trunk serve --release

# Build for release (output: dist/)
trunk build --release

# Generate Rust documentation
cargo doc --no-deps

# Generate docs and fail on doc warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

# Clean build artifacts
trunk clean

# Check for unused crate dependencies
cargo machete

# Lint with pedantic lints enabled; every warning is an error.
cargo clippy --all-targets --all-features -- -W clippy::pedantic -D warnings

# Run the pure-helper tests under Node.
just test
```

`.cargo/config.toml` sets `build.target = "wasm32-unknown-unknown"`, so a bare
`cargo check` / `cargo clippy` checks the web target.

These also exist as `just` recipes (`just lint`, `just fmt-check`, `just deps-check`,
`just deps-audit`, `just fonts`, `just test`, `just smoke`, `just doc`, `just build`,
`just serve`, `just clean`, `just size`, `just validate`); see `just --list`.

`just validate` runs `lint`, `fmt-check`, `deps-check`, `deps-audit`, `test`, `doc`
and `build`. Browser startup coverage is the separate `just smoke` recipe.

Builds go through `sccache`, set as `rustc-wrapper` in `.cargo/config.toml`. It caches
`cargo build`, `cargo clippy` and `cargo test` across `cargo clean`, new worktrees and the
other gpui projects; `sccache --show-stats` reports the hit rate and `sccache --stop-server`
releases the daemon. The wrapper needs the server running, so a build that warns it cannot
connect wants `sccache --start-server`.

## Architecture Overview

### Entry Points

| File      | Purpose                                               |
| --------- | ----------------------------------------------------- |
| `main.rs` | Web entry: declares the module tree, opens the window |
| `app.rs`  | Root view; stacks the bands in reading order          |

There is no `lib.rs` and no `mod.rs`. The crate is a binary, so `main.rs` owns
`app`, and the entire `components` subtree is declared inline inside it.

### Page Layout (`App` view)

The page is one flat column of bands painted on the sheet background, between the
margin rules. In reading order: `header` → `hero` → `subprojects` → `footer`.
`ruler` paints graduations into the gutters. Below `MOBILE_BREAKPOINT` (768px) the
header and footer scale down, and the hero and subprojects stack.

### Component Organization

Components are grouped by function in `src/components/`:

#### Layout Bands (`src/components/layout/`)

| Function      | File             | Purpose                                      |
| ------------- | ---------------- | -------------------------------------------- |
| `header`      | `header.rs`      | Opening band with the ASCII mark and tagline |
| `hero`        | `hero.rs`        | Focal band: both main projects               |
| `subprojects` | `subprojects.rs` | Three-card subproject links                  |
| `footer`      | `footer.rs`      | Closing band: wordmark and site links        |

#### UI Primitives (`src/components/ui/`)

| Item        | File           | Purpose                                        |
| ----------- | -------------- | ---------------------------------------------- |
| `ascii_art` | `ascii_art.rs` | XODIUM ASCII mark and its font set             |
| `effect`    | `effect.rs`    | Spotlight, tile entrance and eased hover layers |
| `hatch`     | `hatch.rs`     | Dotted and diagonal fills behind a half        |
| `icon`      | `icon.rs`      | Icon wrapper with eased hover colour           |
| `ruler`     | `ruler.rs`     | Graduations along the page margins             |

#### UI Icons (`src/components/ui/icons/`)

Each icon module exposes a `PAYLOAD` const with its raw SVG; callers pass an id to
`Icon::new`, so every instance owns its own element state. `Icon::new` feeds the
payload to `Svg::data`, so the artwork is preserved byte-for-byte.

| Module            | File                 | Purpose                             |
| ----------------- | -------------------- | ----------------------------------- |
| `arrow_ne_right`  | `arrow_ne_right.rs`  | Up-right arrow                      |
| `arrow_right`     | `arrow_right.rs`     | Rightward arrow                     |
| `branch`          | `branch.rs`          | Branch glyph                        |
| `buy_me_a_coffee` | `buy_me_a_coffee.rs` | Buy Me a Coffee cup                 |
| `cadiotheka`      | `cadiotheka.rs`      | Cadiotheka mark                     |
| `creators`        | `creators.rs`        | Users glyph                         |
| `ghost`           | `ghost.rs`           | Ghost glyph                         |
| `github`          | `github.rs`          | GitHub Octocat                      |
| `history`         | `history.rs`         | History glyph                       |
| `hub`             | `hub.rs`             | Grid glyph                          |
| `inspect`         | `inspect.rs`         | Package glyph                       |
| `speed`           | `speed.rs`           | Bolt glyph                          |

### Project Structure

```
src/
├── main.rs                    # Web entry, declares the whole module tree
├── app.rs                     # Root view: page column, scroll easing, mobile breakpoint
├── theme.rs                   # Palette and font tokens
├── motion.rs                  # Easing and eased hover-colour transitions
└── components/
    ├── layout/                # Bands, stacked top to bottom
    │   ├── header.rs
    │   ├── hero.rs
    │   ├── subprojects.rs
    │   └── footer.rs
    └── ui/
        ├── ascii_art.rs
        ├── effect.rs
        ├── hatch.rs
        ├── icon.rs
        ├── ruler.rs
        └── icons/
            └── ...          # One SVG payload per file

index.html                     # Trunk entry template
Trunk.toml                     # Trunk config, incl. COOP/COEP headers
.cargo/config.toml             # Default target, threading rustflags, build-std
rust-toolchain.toml            # Pinned nightly with rust-src
justfile                       # Task runner
deny.toml                      # cargo-deny policy
tools/smoke/                   # Standalone host-Rust Firefox smoke harness

assets/                        # Non-code media
├── fonts/                     # Lilex sources and embedded subsets
└── static/                    # Copied to dist by index.html
    ├── favicon.svg
    ├── security.txt
    └── _headers               # Cloudflare CSP
```

Only `assets/static/` reaches `dist/`, and only because `index.html` declares
each file with `rel="copy-file"`. Everything else under `assets/` is compiled
into the WASM or used by tooling, never served.

### Key Conventions

- **No `mod.rs` files.** The module tree is declared inline in `main.rs`, one
  `mod … { … }` block per directory. There are no re-export barrels; call sites use
  full paths such as `crate::components::ui::icons::github::github`.
- All Clippy warnings enabled; run with `-W clippy::pedantic -D warnings`.
- `missing_docs = "deny"`, `unsafe_code = "deny"` in `[lints.rust]`.
- **Do not add `//` line comments.** Use `///` doc comments (or `//!` module
  docs) instead, and keep the code itself self-documenting.
- **Docs stay generic and quiet.** One short line per item — what it _is_, not how
  it works. Do not narrate pixel maths, breakpoint choices or the history of a fix.
- **Static data:** `const` slices at the top of the component file.
- **Icons need a `text_color` to render at all.** `Svg::data` rasterises the payload
  to an alpha mask and tints it with the element's `text_color`; with no colour set
  nothing is painted. The `fill` inside the payload is ignored. Callers set
  `text_color` at rest, or `on_hover_color` for an eased tint.
- **`Svg` does not inherit `text_color`.** It paints from its own computed style, and
  `Style` starts from `Style::default()` rather than inheriting; the
  `window.text_style_stack` that `Div` passes to its children is never read by
  `Svg::paint`. A wrapper's colour therefore cannot reach an icon. Use
  `Icon::on_hover_color`, which samples the eased colour and applies it to the
  element.
- **Malformed SVG fails silently.** An invalid payload — an unquoted attribute, say
  — makes `usvg` reject the whole document, and the error is swallowed by `log_err`,
  leaving the icon blank with only a console line to show for it.
- **Colours come from `theme.rs`.** Components reference tokens rather than hex
  literals. `gpui::rgb` is not `const`, so each token is a direct `Rgba` literal with
  `u8` suffixes, which also keeps clippy from reading the casts as precision loss.
- **Fonts must be registered before the first window opens.** The web text system
  starts with an empty font database, so an unregistered family makes `cosmic-text`
  panic with `no default font found`. `main.rs` embeds the TTFs in `assets/fonts/`
  via `cx.text_system().add_fonts(..)`; there are no system fonts to fall back on.
- **The embedded faces are subsets.** `main.rs` registers
  `Lilex-Regular-subset.ttf` and `Lilex-Bold-subset.ttf`, generated from the full
  faces with `just fonts`. They cover printable ASCII plus `·`, `™`, `█`, and `▒`;
  add any new glyph to the recipe's `--unicodes` list and regenerate.
- **CSS generics do not resolve.** `"monospace"` and `"sans-serif"` are not font
  families, so they find no face. Use the real family name (`"Lilex"`).

### Component Patterns

Page bands and simple components are plain functions returning `Div`; icon modules
expose `PAYLOAD` constants that callers render through `Icon`:

```rust
/// What the band is.
pub(crate) fn band() -> Div {
    div().flex().flex_col().child(..)
}
```

Clickable elements need an `.id(..)` for hit-testing and an `.on_click(..)`:

```rust
div()
    .id(..)
    .on_click(|_, _, cx| cx.open_url(href))
```

`.id()` changes the type from `Div` to `Stateful<Div>`; the return type must match.
On desktop, `HoverEffect` wires the pointer cursor and eased hover state, with
`HoverTint` supplying border and background colours; the mobile branches skip hover.

**No links.** GPUI has no `<a href>`. Navigation is `cx.open_url(url)` on click.
There is no `target="_blank"` or `rel="noopener noreferrer"`.

### Build Pipeline

1. **Trunk** builds the binary to WASM, runs `wasm-bindgen`, and copies
   `data-trunk` assets from `index.html` → `dist/`.
    - `.cargo/config.toml` enables `+atomics`, shared memory, and `-Zbuild-std`
      because `gpui_platform_web`'s threaded dispatcher needs a `SharedArrayBuffer`-backed
      memory. Building therefore needs the nightly toolchain's `rust-src`
      component (pinned in `rust-toolchain.toml`), and the first build
      recompiles the wasm standard library.
    - `[serve].headers` in `Trunk.toml` sets `COOP: same-origin` and
      `COEP: require-corp`. These are **required** for `SharedArrayBuffer` and
      WebGPU. Without them the app fails to start; opening `dist/index.html`
      over `file://` will not work.
2. **Cargo release profile**: `opt-level = "s"`, `lto = true`,
   `codegen-units = 1`.
    - `opt-level` is `"s"`, not `"z"`: GPUI does per-frame layout and text shaping,
      so size-at-all-costs is not the right trade here.
    - `strip = true` is deliberately **not** set. It removes the `target_features`
      section, which makes `wasm-bindgen` and `wasm-opt` blind to the enabled Wasm
      features. Size reduction comes from `wasm-opt` instead (see `index.html`).
    - `panic = "abort"` is deliberately **not** set. It would kill the whole WASM
      instance on a panic with no console trace, which is unhelpful during development.
    - `index.html` sets `data-wasm-opt="z"` so Trunk runs Binaryen `wasm-opt -Oz`
      over the `wasm-bindgen` output. Trunk fetches Binaryen itself; no local
      install is needed.
    - Serve with `trunk serve --release`. A bare `trunk serve` builds a debug binary
      that is roughly an order of magnitude larger and makes the page appear to hang
      on load.

### Header Band

`header` draws the ASCII mark with the tagline; they stack on mobile.

The mark is fitted to the band's content width: `mark_metrics` measures the `M`
advance in `FONT_MONO`, divides by `MARK_COLUMNS`, and clamps the result to
`MARK_SIZE` (`MOBILE_SCALE` of it on mobile). `MARK_LINES` fixes the panel height.
The mark cycles through four `AsciiArt` fonts every five seconds, pauses while
hovered, and honours reduced motion. The tagline slides in once.

### Bands in General

- Every band is a block-level `Div` stacked by `app.rs` inside the page column.
- Row-based content sits in `const` slices at the top of the component file.
- `subprojects` sets a minimum height (`BAND_MIN_HEIGHT`) and lets its content grow
  it; it stacks on mobile.
- Responsive behaviour comes from `is_mobile`: the header and footer scale down, and
  the hero and subprojects stack. Other sizes are fixed `px()` values.

### Hero Band

`hero` carries both main projects: Cadiotheka and the unannounced project.

- Both halves are built by one `half` helper so they cannot drift; a new half is a
  call site.
- `TileKind` distinguishes real feature tiles from reserved placeholders.
- Tiles have no click handler of their own; the half's region owns the click.
- Reserved tiles are transparent and dashed, marked with the ghost glyph.
- The unannounced half dims its body.
- Tiles fade and rise in through `tile_enter`, staggered by index; the entrance
  honours reduced motion.

## Testing

- `just test` runs the wasm unit tests with `wasm-bindgen-test` under Node. It
  covers the pure helpers: ASCII merging and widths, easing curves, offset
  clamping, and colour formatting.
- The runner is `wasm-bindgen-test-runner` from `wasm-bindgen-cli` 0.2.131,
  matching the `wasm-bindgen` version in `Cargo.lock`. Install it with
  `cargo binstall wasm-bindgen-cli@0.2.131`.
- On Windows, `just test` sets `WASM_BINDGEN_BENCH_RESULT` to a forward-slash path
  because the 0.2.131 runner embeds the benchmark path unescaped in its generated
  JavaScript.
- The wasm test build includes `panic_abort` through `-Zbuild-std`, so a failed test
  aborts the instance; do not add `#[should_panic]` tests.
- `just smoke` runs the standalone host-Rust WebDriver harness in `tools/smoke`. It
  starts a release server, drives Firefox through geckodriver, and checks canvas
  initialization, successful WASM loading, browser errors and same-origin asset
  failures. It needs Trunk, Firefox and geckodriver, but not Node.
- The tests do not start a window. Verify UI behaviour manually with
  `trunk serve --release` and watch the browser console for WASM panics.

## Important Notes

- **Canvas only** — the page is painted, not marked up. There is no DOM UI, no
  selectable text, and nothing for a crawler to index.
- **WebGPU required** for the primary path; `WebBackendPreference::Auto` falls back
  to WebGL.
- **Nightly toolchain** is not optional while `wasm_thread` is in the graph,
  and `rust-src` must be installed for `-Zbuild-std`. `rust-toolchain.toml` pins a
  dated nightly so CI and local builds share one compiler.
- `assets/static/` ships `favicon.svg`, `security.txt` and `_headers`; `index.html`
  copies all three into `dist/`. The `_headers` file carries the production CSP and the
  COOP/COEP pair, which the shared wasm memory and WebGPU require. The CSP must
  keep `'unsafe-eval'` because `wasm_thread` evals to detect its worker context.

## Claude Code Workflow

### Task Management

**When creating tasks:**

- Number tasks in the name (e.g., "1. Add new shortcut", "2. Update Hero tile styling")

**After completing each task:**

- Ask the user if they want to git commit the changes or adjust before committing

**When all tasks in a worktree are complete:**

- Ask the user if they want to git publish (push) the changes or adjust before publishing

### After Making Edits

**rustdoc stays generic.** Every public item carries a doc comment, kept to one
short line: what the item is, not how it works. Never expand a doc comment to
justify an edit.

**`AGENTS.md` is for what outlives individual edits.** Update it only when the
module tree, a cross-cutting convention, or a rule whose removal would cause a bug
genuinely changes.

Do **not** update it for: copy changes, colours, spacing, or a fixed bug. Those
belong in the commit message.

**Verification:** run `trunk build` (or `just validate`) after edits.

## CI/CD

GitHub Actions workflows in `.github/workflows/`:

- **general.yml** — Lint (clippy + fmt + rustdoc + cargo-machete + cargo-deny), wasm
  tests, a Trunk build that reports the release WASM size, a Firefox smoke test and
  Cloudflare Pages deployment. Pushes to `main` update production, `dev` uses its
  branch deployment, and pull requests receive `pr-<number>` previews. Manual
  dispatches deploy the selected ref.

CI installs the nightly toolchain pinned in `rust-toolchain.toml`. The build job uses
Trunk 0.21.14 and runs the smoke harness with Firefox 162.0.1, geckodriver 0.37.1 and
Xvfb before uploading the `dist/` artifact. Dependency updates are Renovate's job,
configured in `.github/renovate.json` and run by the
Mend Renovate app rather than by a workflow here. Renovate's bot holds the
`workflows` permission that a Dependabot pull request needs, so action bumps
that edit `.github/workflows/` can still merge themselves.

## Adding a New Section

1. Create `src/components/layout/{section}.rs` returning `Div`
2. Add `pub(crate) mod {section};` to the `layout` block in `src/main.rs`
3. Add a rustdoc comment to the module declaration
4. Chain it into `src/app.rs`

### Adding a New Component

1. Determine category (`layout`, `ui`, or `ui/icons`)
2. Create the file in that directory
3. Add the module declaration to the matching block in `src/main.rs`
4. Add a rustdoc comment explaining its purpose

No `AGENTS.md` edit is needed unless the component joins the page layout.

## Memory System

Claude Code memory under `.claude/` is local and gitignored, so it is not tracked or
shared across PCs. Keep durable project knowledge in the tracked documentation rather
than relying on `.claude/memory/`.
