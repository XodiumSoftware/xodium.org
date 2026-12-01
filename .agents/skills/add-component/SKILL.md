---
name: add-component
description: Scaffold a new component or page section for the xodium.org GPUI site, including file placement, module registration, interaction patterns, and verification.
---

# Add a New Component

Use this skill when adding a component or page region to the xodium.org GPUI app.
It covers the scaffolding only: styling and lint rules live in `AGENTS.md`, and the
rustdoc on each component explains its own purpose.

## File placement

There are no `mod.rs` files. The whole module tree is declared inline in
`src/main.rs`, one `mod … { … }` block per directory. Components live in one of
three buckets, and the bucket decides both the path and the block that registers it:

| Bucket                                         | Path                                | Registered in                        |
| ---------------------------------------------- | ----------------------------------- | ------------------------------------ |
| Page band (a region of the single-page layout) | `src/components/layout/{name}.rs`   | the `layout` block in `src/main.rs`  |
| UI primitive                                   | `src/components/ui/{name}.rs`       | the `ui` block in `src/main.rs`      |
| Icon                                           | `src/components/ui/icons/{name}.rs` | the `icons` block in `src/main.rs`   |

A page band is a `Div` stacked by `src/app.rs`; add it to the band tables and the
reading order in `AGENTS.md` as well. A component that never joins the page layout
needs no `AGENTS.md` edit.

File names are lowercase snake_case; components are plain functions of the same
name returning `Div` (or `Svg` for icons). There are no re-export barrels, so call
sites spell the full path.

## Function shape

```rust
/// What the band is.
pub fn feature_card() -> Div {
    div().flex().flex_col().child(..)
}
```

Configuration is plain arguments. Build-time data (link lists, card contents, row
order) goes in `const` slices at the top of the component file, not in the
arguments.

## Interaction

GPUI has no links and no DOM. Anything clickable needs an id and a handler, and
`.id()` changes the type from `Div` to `Stateful<Div>`:

```rust
div()
    .id(..)
    .cursor_pointer()
    .hover(|style| style.text_color(rgb(HOVER_COLOR)))
    .on_click(|_, _, cx| cx.open_url(href))
```

Omit any of the three and the element is inert or undispatchable. There is no
`target="_blank"` or `rel="noopener noreferrer"` to replicate.

## Steps

1. Create the file in the bucket above.
2. Write the function returning `Div` or `Svg`.
3. Add rustdoc explaining purpose, and any constraint whose removal would cause a
   bug a reader could not spot locally.
4. Register the module with `pub(crate) mod {name};` in the matching block of
   `src/main.rs`, keeping the doc comment on each declaration.
5. Wire it into `src/app.rs` (page bands) or the parent component.

## Verification

- `cargo clippy --all-targets --all-features -- -W clippy::pedantic -D warnings` —
  every warning is an error. `missing_docs` is denied, so every public item needs
  rustdoc.
- `cargo check` — `.cargo/config.toml` targets `wasm32-unknown-unknown` by default.
- `trunk build` — confirms the WASM bundle and `wasm-bindgen` both succeed.
