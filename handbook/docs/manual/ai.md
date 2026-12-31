---
title: AI on this box
sidebar_position: 3.2
slug: /manual/ai
---

# AI on this box

LosOS can run language models on the box itself. Nothing you type to them
leaves the box, and nothing is charged. The one exception, which does not run
on the box and has a switch of its own, is
[repairs with OpenCode](repairs.md). A **master switch** on
**Settings → AI** turns every AI feature off. It is **on by default**, so a
new box pulls no model, starts none, and hides the Ask AI buttons.

Turn the master switch off to let each feature's own switch control it.

![Settings, AI showing the Turn off all AI master switch enabled, with Ask AI in LosOS Office and the experimental switches below it greyed out.](../img/settings-ai.png)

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
| [Repairs with OpenCode](repairs.md) | `losos.repair.enable` | Find out why an app or a service does not start; the model is hosted by OpenCode |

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

Every AI feature on the box uses the same model, set in `losos.ai.model`.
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

## Every answer comes from the box

Ask AI in LosOS Office, Ask AI in the other apps and the issue helpers in
LosOS Repos are all answered by the box's own model. Nothing runs in the
browser, and nothing is downloaded to your device. A browser that still
holds the small model an earlier version kept there deletes it the next
time it opens LosOS. The dialog says **Answered on the box** under each
answer.

## Questions about LosOS

When you ask about LosOS or your box, Ask AI and LosOS Tag first look the
question up in this handbook. The box has its own copy, so this works
without the internet. The model reads up to three short parts that match,
and the answer links them under **From the handbook**. In a chat the links
are on the last line of the answer.

The box looks in the language of the page first, then in the other two.
When nothing in the handbook matches, the model gets only your question and
what you showed it.

The model can still get a step wrong. Read the linked page before you do
something you can't undo, such as erasing the box.

## No loops, and thinking if you want it

A model as small as Qwen 3.5 0.8B can write the same sentence again and again
without stopping. The box checks every answer as it is written:

- Penalties against repeated words and stop markers keep the answer from
  repeating the question.
- If the answer starts to repeat a sentence anyway, it is cut right before
  the repeat, and the dialog says so.

**Think before answering** in Settings › AI lets the model reason first,
with the sampling Qwen recommends for that. It is on by default. On a
small box it is slow, so the thinking is capped at 512 tokens, about a
minute and a half per answer on two cores with no graphics card; turn it
off for answers in a few seconds. While it
thinks, the dialog says **Thinking it through…**. If the thinking repeats
itself or runs past the cap, the box stops it and asks the same question
again without thinking, so you still get an answer.
