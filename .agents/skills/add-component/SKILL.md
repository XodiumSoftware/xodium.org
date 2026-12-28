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

File names are lowercase snake_case. Page bands are plain functions of the same name
returning `Div`; reusable primitives may expose their own types. Icon modules expose a
`PAYLOAD` const that callers render through `Icon::new`. There are no re-export barrels,
so call sites spell the full path.

## Function shape

```rust
/// What the band is.
pub(crate) fn feature_card() -> Div {
    div().flex().flex_col().child(..)
}
```

Configuration is plain arguments. Build-time data (link lists, card contents, row
order) goes in `const` slices at the top of the component file, not in the
arguments.

## Interaction

GPUI has no anchor elements or DOM UI. Anything clickable needs an id and a handler,
and `.id()` changes the type from `Div` to `Stateful<Div>`:

```rust
div()
    .id(..)
    .on_click(|_, _, cx| cx.open_url(href))
```

The id and handler activate the element; cursor and hover styling are optional. Desktop
bands use `HoverEffect` and `HoverTint` for eased hover behaviour, while mobile branches
skip hover. There is no `target="_blank"` or `rel="noopener noreferrer"` to replicate.

## Steps

1. Create the file in the bucket above.
2. Write the function returning `Div`, or the icon's `PAYLOAD` const.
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
