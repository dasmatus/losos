---
title: AI on this box
sidebar_position: 3.2
slug: /manual/ai
---

# AI on this box

LosOS can run language models on the box itself. Nothing you type to them
leaves the box, and nothing is charged. A **master switch** on
**Settings → AI** turns every AI feature off. It is **on by default**, so a
new box pulls no model, starts none, and hides the Ask AI buttons.

Turn the master switch off to let each feature follow its own switch.

## What works today

**Ask AI in LosOS Office** is the feature that works. With the master
switch off it is on by default. Marked text in a document or a presentation
can go to the box's own model, and the answer can replace the selection.

## Experimental

Every other AI feature is experimental. They stay off until you turn them
on, and they may not work. Each one has its own switch on the same pane:

| Feature | Option | What it is |
|---|---|---|
| Ask AI in the other apps | `losos.assistant.enable` | Cloud, Mail, Notes, Diagrams, Chat and Git |
| Build with AI | `losos.builder.enable` | The widget editor and Your apps |
| LosOS Tag | `losos.tag.enable` | The `@LosOS` assistant in chat |
| LosOS Reviewer | `losos.ai.review.enable` | Comments on pull requests in LosOS Repos |
| Issue breakdown | `losos.ai.issues.enable` | Break down and summarise issues in LosOS Repos |
| Voice agent in calls | `losos.calls.agent.enable` | Add LosOS to a call in the browser; turns LosOS Tag on too |
| Face grouping in photos | `losos.cloud.photos.faces` | Group faces in LosOS Cloud's photos |

Lending this box's memory to split models is on **Settings → Market**
(`losos.inference.lend.enable`). It is experimental too, and off by
default.

The box only downloads and starts a model when a feature that needs one is
actually on. With the master switch on, nothing is pulled.

From a terminal, the same switches:

```sh
losos options get ai.disable
losos options set ai.disable false
losos options set ai.office.enable true
losos options set builder.enable true   # experimental
```

`losos options set ai.builder.enable` is the same as `builder.enable`.

## One model for every feature

Every AI feature on the box asks the same model, set in `losos.ai.model`.
By default (`auto`) the box picks it by its memory each time it starts:

| Memory | Model | In memory |
| --- | --- | --- |
| Under 8 GiB | Qwen 3.5 0.8B (`qwen3.5:0.8b`) | about 0.9 GB |
| 8 GiB or more | Qwen 3.5 2B in 4 bits (`qwen3.5:2b-q4_K_M`) | about 2.1 GB |

Both are Apache License 2.0, read pictures and call tools. The small one
fits a box with 4 GiB beside LosOS Cloud and LosOS Repos, but it gets
more wrong; the 2B model answers right far more often. The box downloads
its model once, and once loaded it stays in memory, so no feature waits
for another's model to load. Name a model to pin it, on any box. The
context window, `losos.ai.contextTokens`, is shared too.

```sh
losos options set ai.model qwen3.5:4b
```

## On this device

Ask AI and the issue helpers can run on this device. That covers **Ask AI in
LosOS Office**, **Ask AI in the other apps**, **Issue breakdown** and **Issue
summary** in LosOS Repos. They run a small model, **Gemma 3 270M
instruction-tuned**, in your browser, exported to **4-bit ONNX**. About
**330 MB** is downloaded once from your box, kept in the browser on this
device, and can be removed again. The model's use is subject to the **Gemma
Terms of Use**: [ai.google.dev/gemma/terms](https://ai.google.dev/gemma/terms).

On this device **nothing leaves the device or the box, and nothing is sent to
anyone else**. When an answer runs on the box, what you asked and what the
model reads go to your own box, and nothing further. The dialog says whether
an answer was **Answered on this device** or **Answered on the box**.

**WebGPU** is used when the browser and device offer it; **WebAssembly** is
the fallback. Either way it runs locally.

The per-device setting in the **On this device** section on **Settings →
AI** offers:

- **Auto (default):** uses this device when it can and the box otherwise.
- **On this device:** prefer the model in this browser.
- **On the box:** always run on the box's own model.

**Remove from this device** deletes the downloaded model from this browser;
the box is untouched. The setting is stored in this browser only, not in the
box's settings; it does not need Apply.

Which AI features run on this device is a choice. **Build with AI** and
**Assistants** always run on the box by choice, because they need the box's
bigger models and tools; that includes **LosOS Tag**, and the **call agent**
is an Assistant. **LosOS Repos's AI review** runs on the box in the background on
every push; there is no device in the loop. Other features run on this device when they are on and
the routing above picks this device, otherwise on the box when it can answer,
with a transparent fallback after a failure on this device.

The master switch **Turn off all AI** on Settings → AI turns everything off:
no model is loaded on this device or on the box, and nothing runs. With the
master switch on, nothing is downloaded to this device. Each feature's own
switch still applies when the master switch is off.
