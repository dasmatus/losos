---
title: Look and widgets
sidebar_position: 5
slug: /manual/look-and-widgets
---

# Look and widgets

## Your board

The Overview's board holds up to 12 widgets. **Add a widget** opens
the gallery with the three [widget types](../types/widget-types). You can
move each tile earlier or later, or remove it. A widget that fails shows the
error in its tile, with **Try again**. The board belongs to the browser you
arranged it in. Another computer shows its own board. Adding a built-in or a
widget built from readings changes nothing on the box and starts nothing
running.

![The Overview with the Tide background and a hand-written Greeting widget at the top of the board.](../img/overview-tide.png)

## Settings → Look

Everyone signed in has this pane. The background on it is yours alone:
everyone on the box picks their own, and yours is shown in every browser you
sign in to, LosOS Cloud and LosOS Repos included. A change takes effect as
soon as you save it, with no rebuild.

![Settings, Look: the backgrounds Plain, Tide, Grid, Dusk, Pixels and your own picture or GIF, the veil slider, and the hand-written widgets kept on this box.](../img/settings-look.png)

- **Your background**: Pixels, a field of slowly moving squares in your
  colour, is what everyone starts with. You can pick one of three shipped
  pictures (Tide, Grid, Dusk), upload your own GIF, PNG, JPEG or WebP of up
  to 24 MiB, or choose Plain. A GIF plays behind your pages. If your device
  asks for reduced motion, Pixels and a GIF stand still.
- **Veil**: lays the page colour over the picture, from 20 % to 90 %, so
  text stays readable in the light and the dark theme.
- **Widgets written by hand**: the hand-written widgets kept on this box,
  shown to the people who may change the look of the box. You can edit or
  delete each one.

## The red line under stock phrases

The web UI is set in Slop Sans. The font recognises English stock phrases, such
as "let that sink in", and draws a red line under them wherever they appear: in
what you type, in messages and mail from other people, and on the wiki and
forum pages you publish. The font does this by itself, so no text is sent
anywhere. The line is a hint about style, not a spelling mistake or proof of
who wrote the text. Printed pages leave it out.

## Writing a widget

**Write one**, in the gallery or on the Look pane, opens an editor with the
widget's files, a live preview and a Help tab. The preview is the real
sandboxed frame. The
widget gets the box's readings and colours through the `losos` object listed
on the [widget types](../types/widget-types#written-by-hand) page, and
nothing else. It has no admin key, no API and no access to the page around
it. It may fetch from the internet.

A new widget starts as three files: `index.html`, which links `style.css`
and `app.js`. **Add a file** adds another, such as `data.json` for the
script to `fetch` or `dot.svg` for an `<img>`. The editor suggests as you
type: the `losos` object, the names of the readings, the box's colour
variables after `var(--` and the widget's own file names. Ctrl+Space asks
for suggestions anywhere, and a mistake in the script gets a red line
([Help while you write code](../reference/code-editors.md)).

![The widget editor: the files and their code on the left, the live preview in the real sandboxed frame on the right, and the Help tab.](../img/widget-write-one.png)

:::warning[Read pasted code first]
A hand-written widget runs in every browser that opens the box. Read
anything you paste from the internet before you keep it, as the note above
the editor says.
:::

