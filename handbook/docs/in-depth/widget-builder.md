---
title: Build with AI
sidebar_position: 4.7
mdx:
  format: md
---

# Build with AI

![The widget editor.](../img/widget-editor.png)

You describe a widget or an app in plain words and a language model on the
box writes it. Two places have a **Build with AI** tab:

- the widget editor (**Add a widget**, then **Write one**), next to
  **Write**;
- **Your apps** on the Store page, under **Make an app**.

What the model writes appears in the editor and the preview, where you can read
it, use it and change it. Nothing is saved until you press Save. A widget the
model wrote runs in the same sandboxed frame as one written by hand (see
[Administration](administration.md#widgets-written-by-hand)), and an app runs
in its own sandboxed frame in your browser, never on the box.

## How a build goes

A build is a short loop that the box runs and the tab shows step by step:

1. **Write.** The model writes the widget or app.
2. **Check.** The box reads the code for the mistakes a small model makes
   most: a name that is used but never defined, a name used before the line
   that makes it, a script that looks for an element the widget does not
   have, code that does not compile, or an example from its instructions
   sent back instead of what you asked for.
3. **Try** (apps only). The preview in your browser runs the app and uses it:
   it fills in every field, presses the first button and checks what the app
   saved. When nothing was saved and the app has a list to pick from, it picks
   another entry and presses again. It also notes anything the app threw on
   start or on the press.
4. **Fix.** When the check or the try found something, the box sends the model
   a description of it in words, and the model writes the whole thing again. An
   app gets up to three fixes, a widget one.

Each step shows what it found. You can stop a build at any step. When the loop
ends, the best version appears in the editor: one that compiles and has the
fewest problems left. If problems remain, the tab lists them, so you know what
to look at in the preview.

The try needs the page open. If you close the window, the build carries on
and the steps say the app was not tried.

## It runs on the box

The model is the box's one model (`ai.model`): Qwen 3.5 0.8B under 8 GiB of
memory and Qwen 3.5 2B from 8 GiB, unless the owner names another, from the
Qwen team at Alibaba Cloud, served by [Ollama](https://ollama.com) on the box
itself. It writes straight away, with its thinking mode off: the box's own
checks look for mistakes instead. What you type and the widget or app you ask
to change never leave the box, and a build costs nothing.

The box downloads the model, about 1.3 GB, once, the first time it is online
after the install. Until then the tab says the model is still downloading.
The model is kept on the encrypted disk, so a reboot does not download it
again.

### Why a model this small

The model is sized for the smallest box LosOS supports: 4 GiB of memory,
two processor cores, no graphics card, with LosOS Cloud and LosOS Repos
running beside it. A larger model would not fit there, or would take most
of an hour per app.

A small model makes more mistakes, and that is what the loop is for. Most of
what it gets wrong is found by the check or the try and fixed in the next turn.

On a box with 8 GiB of memory or more to spare, a larger model writes
better apps on the first try. Set `losos.ai.model` to `qwen3.5:4b` in
**Settings, Advanced**. Every AI feature then uses it, and it takes several
times as long to write.

## What to expect

A build runs on the box's processor. On two processor cores an app takes about
two minutes, a widget a little over one, and each fix about as long again.
An older or busier processor can take twice that.
The tab shows how many lines the model has written so far.

:::tip[Ask for one thing]
The model is small. It does best with one clear thing: a shopping list, a notes
page, a habit tracker, a clock, the disk as a bar. Say what goes in, in a
sentence or two. Then use the result in the preview before you save it. When
something is wrong, build again, ask for a change, or edit the code by hand.
:::

## Memory

The model takes about 2.5 GiB of memory on top of what the box uses
anyway, and stays loaded for an hour after the last ask, so the next build
or question does not wait for it to load. It is the same model every AI
feature asks, so they never hold two at once. If the box is short of
memory, a build can fail, and the tab says so.

:::note[Turning the builder off]
**Settings → AI** has Build with AI (`losos.builder.enable`). It is
experimental and off until you turn it on, and it needs the master switch
off too. Turn it off and the box neither downloads nor runs the model, and
the tab says the builder is off.
:::

## Qwen's terms

Qwen 3.5 0.8B and 2B are licensed under the
[Apache License 2.0](https://huggingface.co/Qwen/Qwen3.5-0.8B/blob/main/LICENSE).
The tab names the model under the Build button and links its licence and
its page. A coder override such as Qwen2.5-Coder keeps its own licence
links.

## Good to know

- A build carries on if you close the window, without the try.
- A box runs one build at a time.
- To change a widget or an app, keep it in the editor and tick the box that
  asks for a change. The model gets what is there and sends back the whole
  thing changed.
- A widget the model wrote can read the box's readings like any widget. An
  app keeps its data on the box through the page. Neither can change the
  box.
