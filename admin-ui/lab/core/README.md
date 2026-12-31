# losos-lab-core

LosOS Diagrams' model in Rust, compiled to WebAssembly: a [JSON Canvas
1.0](https://jsoncanvas.org) document, the edits a person makes to it, its
undo history and the built-in templates. Drawing, the pointer, keys, LosOS
Cloud and the shared room stay in the browser (`admin-ui/app/src/lab/`).
`Diagram` is the plain Rust the tests call; `DiagramCore` is the wasm-bindgen
wrapper around it.

This file is the contract the page is written against.

## Building

```sh
cargo build --release --target wasm32-unknown-unknown --lib
wasm-bindgen --target web --out-dir ../../app/src/lab/core-pkg \
  ../../../target/wasm32-unknown-unknown/release/losos_lab_core.wasm
```

`bun run lab:core` in `admin-ui/app` does both. `wasm-bindgen` in
`Cargo.toml` is pinned exactly, because the CLI refuses a module built
against any other version. The Nix build takes the CLI that matches
`Cargo.lock` (`nix/wasm-bindgen.nix`); a checkout needs the same one.

## Conventions

- Strings in, JSON text out. Ids lists are JSON arrays of strings
  (`'["a1","a2"]'`), specs and patches JSON objects.
- A refused call returns `{"error": "<code>"}` and changes nothing. The page
  shows the code's message in the reader's language as `dg.err.<code>`
  (`src/fail.rs` lists them). Nothing throws on bad input.
- Every change returns the new `snapshot()`, so the page redraws from one
  value.
- `gesture` groups calls into one undo step: every move or resize with the
  same number is undone together. A new number starts a new step.
- Unknown keys in a file, on a card or on an arrow are kept and written back
  on save, so Obsidian's and Advanced Canvas's data is still in the file after
  it is opened and saved here.

## The class

| Method | What it does |
|---|---|
| `new DiagramCore(seed)` | An empty diagram; new ids start from `seed` (`Date.now()` is fine). |
| `snapshot()` | `{name, nodes, edges, canUndo, canRedo}`. Each edge also has its drawn `path`, `labelAt`, arrow `heads` and the `sides` it leaves and enters. |
| `add_card(spec)` | A `text`, `file`, `link` or `group` card at `x, y` with `width, height`. |
| `update_card(id, patch)` | Text, colour, shape, border, size, alignment or a device on one card. |
| `connect(spec)` | An arrow `{fromNode, toNode, fromSide?, toSide?}`. |
| `update_arrow(id, patch)` | Label, colour, line, route and ends of one arrow. |
| `move_cards(ids, dx, dy, gesture)` | Moves cards; moving a group also moves the cards inside it. |
| `resize(id, rect, gesture)` | `rect` is `{x, y, width, height}`. |
| `delete(what)` | `what` is `{nodes: [id], edges: [id]}`; a card's arrows are deleted with it. |
| `stack(ids, how)` | `"front"` or `"back"`. |
| `align(ids, how)` | `left`, `center`, `right`, `top`, `middle`, `bottom`, or `horizontal` and `vertical` to space them evenly. |
| `group(ids, label)` / `ungroup(ids)` | A group card around the cards, or the group taken away. |
| `copy(ids)` / `paste(text, x, y)` | A JSON Canvas fragment, and that fragment placed at a point with new ids. |
| `templates()` / `insert_template(key, lang, x, y)` | The built-in templates, and one placed with its words in `lang`. |
| `undo()` / `redo()` | One step back or forward. |
| `start_new()` / `rename(name)` | A new, empty diagram; a new name. |
| `open(text, label)` | Replaces the diagram with a file's; returns `{name, skipped}`. What it cannot draw is kept and goes back into the file. |
| `export()` | `{name, filename, text}`: the JSON Canvas to save, and the `.canvasx` file it goes into. |
| `take_last()` | The document to keep in the browser when anything changed, else `undefined`. |
| `peek(text)` | The name a kept document has, for the picker. |
| `sync(text)` | Reads the shared room's text again; the undo history is dropped, because undo is each person's own. |
