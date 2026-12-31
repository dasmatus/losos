---
title: Diagrams
sidebar_position: 7
mdx:
  format: md
---

# Diagrams

![Diagrams with a flowchart opened from LosOS Cloud: the layers on the left, the canvas with its cards, arrows and tool bar, and the properties on the right.](../img/diagrams.png)

LosOS Diagrams is a canvas for flowcharts, plans, mind maps, boards and
network drawings, written as cards and arrows. It saves a diagram as one
packed file, `.canvasx`, with its pictures inside. It also opens and saves
`.canvas`, the JSON Canvas files of Obsidian Canvas. It is a screen of the admin UI at `/diagrams`,
under **Diagrams** in the sidebar, and fills the window: a bar along the
top, the layers on the left, the canvas in the middle with the tools at the
bottom of it, and the properties on the right. Like the rest of the admin UI
it answers only on the local network. The old address, `/lab/`, sends you on
to the new one.

## The canvas

- **Moving around.** The canvas has no edges. Scroll or hold Space and drag
  to pan, pinch or Ctrl+scroll to zoom. Shift+1 fits the whole diagram,
  Shift+2 the selection, Shift+0 goes back to 100 %. In the top bar, minus
  and plus zoom out and in, and the percentage between them fits the
  diagram.
- **Tools.** The bar at the bottom of the canvas sets what a click does:
  **Select** (V), **Move the view** (H), **Text** (T), **Note** (N),
  **Shapes** (R), **Frame** (G) for a group, **Web page** (L), **File from
  LosOS Cloud**, **Device**, **Machine** and **Template**. A tool stays
  selected for one card; Escape deselects it. Double-click empty canvas for a
  text card.
- **Cards.** A card's text is Markdown: headings, lists and task lists,
  quotes and callouts, code, links, `**bold**`, `*italic*`, `~~struck~~`
  and `==marked==`. Double-click a card or press Enter to type in it;
  Escape or a click outside ends the edit. Shapes are pill, diamond,
  parallelogram, circle, process, document, database, hexagon and cloud.
- **@ tags.** Type `@` in a card for a list of the people on the box and
  the files in your LosOS Cloud. A person goes in as their sign-in name,
  `@eva`, and the card shows it with their picture. A file goes in as a
  link that opens a diagram in Diagrams and any other file in LosOS Cloud.
  Obsidian reads both as plain text and a link.
- **Picking and moving.** Click a card to pick it, Shift-click to add one,
  or drag a box around several. Picked cards move together and show eight
  handles to change their size. While a card moves, its edges and middle
  snap to the other cards' and a line shows which; hold Alt to move
  freely. The arrow keys move them by one point, with Shift by ten.
- **Arrows.** Hover a card and drag from the dot on any side onto another
  card, or onto empty canvas for a new card there. An arrow takes a label,
  a colour, a route (curved, straight or square), a solid, dotted or dashed
  line and a head at either end. For a two-way arrow, click it and choose
  **Direction**, then **Both ways**, in the bar over it.
- **Layers.** The left panel lists every card, the top one first, with the
  cards inside a group under it. A click picks a card, a double click types
  into it.
- **Properties.** The right panel shows what is picked: a card's place and
  size, fill colour, shape, border and text alignment, an arrow's look,
  or, with nothing picked, the diagram's name. Six colours follow the light
  and dark themes, or pick any colour. It also aligns and spreads several
  cards and brings them to the front or sends them to the back.
- **Groups.** A group is a labelled frame; cards inside it move with it.
  Ctrl+G groups what is picked and Ctrl+Shift+G takes the group away. To
  rename a group, double-click its name, or pick the group and change
  **Name** in the right panel.
- **Keys and the clipboard.** Ctrl+Z and Ctrl+Shift+Z undo and redo every
  change, Ctrl+A picks everything, Ctrl+C, Ctrl+X and Ctrl+V copy, cut and
  paste as JSON Canvas (so cards paste into Obsidian too), Ctrl+D
  duplicates and Delete removes. A bar above the selection offers the most
  likely next steps (see
  [the bar over a selection](../manual/admin-pages#the-bar-over-a-selection)).
- **Templates.** A flowchart, a service architecture, a mind map, a board
  and a home network, put down where you click.

Shapes, borders, text alignment, line styles and arrow heads are written as
`styleAttributes` with the names the Advanced Canvas plugin for Obsidian
uses. Keys that Diagrams does not know, on the document, a card or an
arrow, are kept as they were when the file is saved again. So is a whole
card or arrow it cannot draw: Diagrams says how many it does not show.

## Files {#files}

**File** in the top bar starts a new diagram, opens and saves diagrams on
your computer, and exports the picture as SVG or PNG. With LosOS Cloud on
the box it also opens and saves diagrams there. In LosOS Cloud, **New** and
then **New diagram** makes `Untitled diagram.canvasx` in the open folder,
and a click on a diagram opens it in Diagrams. Saving back names the version
it read, so if the file changed meanwhile, the save is refused and nothing is
overwritten. Ctrl+S saves to wherever the diagram came from. A diagram not
in LosOS Cloud is kept in the browser until you start or open another, and
**Bring the old one back** returns to it for a few seconds after that. The
browser does not keep the pictures inside a `.canvasx` you opened from your
computer, so save such a diagram before you close the page.

A diagram is one of two kinds of file:

- **`.canvasx`** is what Diagrams saves unless you choose otherwise: one
  packed file, built like the [packed documents of
  Office](../manual/office#packed-documents). It holds the diagram as JSON
  Canvas (`document.canvas`), a `manifest.json`, a `mimetype` file and, under
  `media/`, the pictures on its cards and behind its groups. Move, share or
  back up the file and the pictures go with it.
- **`.canvas`** is the diagram alone, as Obsidian reads it. Its pictures stay
  separate files. **Download as .canvas** in the **File** menu makes one, and
  a `.canvas` file you open is saved as `.canvas` again.

Only pictures are packed. A card that shows a note or any other file keeps
its link to that file in LosOS Cloud. The box packs up to 48 MiB of pictures
from LosOS Cloud into one diagram; those past that stay links. Packing and
opening `.canvasx` is done by LosOS Cloud, so on a box without it Diagrams
downloads `.canvas`.

On the box, `losos-office --pack plan.canvas` makes `plan.canvasx` beside it
and `losos-office --unpack plan.canvasx` turns it back into a `.canvas` file
with its pictures in a `media` folder. Neither overwrites a file.

If a file cannot be read, Diagrams says so in place of the canvas and writes
nothing to it.

## Editing together

A diagram opened from LosOS Cloud is live: open the same file in another
tab or on another computer and everyone edits one diagram. LosOS Cloud
keeps it in the same live room as a text file and writes every change to
the file a moment later, so there is nothing to save. A picture you add to a
`.canvasx` goes into the file at once. The profile pictures of
everyone who has it open are in the top bar. Each person's pointer moves on
the others' canvas with their profile picture and name beside it, and their
selection is outlined in their colour. A person on another box shows their
initials instead of the picture, because the page only loads pictures from its
own box. Undo takes back your own changes, not someone else's.

Share a diagram with someone on another box and it opens in Diagrams
from their **Shared with you**, in the same room. A view-only share shows
the diagram and takes no change. When two people change the file at the
same moment, both changes are kept.

## Devices and machines

- **Devices.** A box, a local or official edge, a laptop, a router, a
  switch, a Wi-Fi access point or the internet: a card with the device's
  icon and name, written as a text card with `losos.device` so Obsidian
  shows its words. Arrows between devices are plain arrows.
- **Machines.** **Machine** lists the virtual machines this box ordered on
  the mesh. Put one down and its card shows each copy and what it is doing,
  read again every 20 seconds; the properties panel links to the Machines
  page. A card can also plan a machine from an image. A box that does not
  share its disk with the mesh is offered no machines.

## How it is built

Diagrams is part of the admin UI: `src/lab/app.tsx` is the screen, its own
chunk, fetched the first time someone opens it, and built from the same
components, palette, icons and languages as every pane. The document, its
edits, undo and the templates are a Rust crate, `admin-ui/lab/core`
(`losos-lab-core`), which nix builds for wasm32 before the admin UI's own
build. The admin page's content security policy carries
`'wasm-unsafe-eval'` so the browser may compile it; that lets a page
compile WebAssembly and nothing more, and script still comes only from the
box's own files. The page draws the canvas as SVG.

## Changing it

- The page is in `admin-ui/app/src/lab/`: `stage/` draws the canvas and
  handles the pointer and keys, `panels/` holds the bars and panels, `ops/`
  what each action does, and `live/` the shared room and the cursors.
  `bun run lab:core` builds the core into `src/lab/core-pkg/` (gitignored;
  it needs cargo with the `wasm32-unknown-unknown` target and
  `wasm-bindgen` 0.2.127), and then `bun run dev` serves the page at
  `/diagrams`.
- `tests/diagrams.browser.ts` checks the canvas under the page's own
  policy (cards, arrows, snapping, groups, undo, an Obsidian file, the
  pictures), `tests/diagrams-files.browser.ts` the files and LosOS Cloud,
  `tests/diagrams-address.browser.ts` a file picked in LosOS Cloud and one
  that cannot be read, and `tests/diagrams-live.browser.ts` two people in one room.
  `nix/tests/diagrams.nix` boots a box and takes the screenshots, and
  `nix/tests/diagrams-together.nix` boots two boxes, shares a diagram from
  one to the other and has both people draw in it.
- The core's interface is described in `admin-ui/lab/core/README.md`.
