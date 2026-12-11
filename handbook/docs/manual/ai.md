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
| LosOS Reviewer | `losos.ai.review.enable` | Comments on pull requests in LosOS Git |
| Issue breakdown | `losos.ai.issues.enable` | Break down and summarise issues in LosOS Git |
| Voice agent in calls | `losos.calls.agent.enable` | Add LosOS to a call in the browser |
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
