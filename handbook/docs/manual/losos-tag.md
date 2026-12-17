---
title: LosOS Tag
sidebar_position: 4.7
slug: /manual/losos-tag
---

# LosOS Tag

LosOS Tag is the assistant you tag in LosOS Chat. Write `@LosOS` in a
message — or accept the suggestion the composer shows when a room's
questions have gone unanswered — and the box answers in the thread with
what its own search found: your files in LosOS Cloud, the code in LosOS
Git, your mail, the rooms of chat. Nothing leaves the box; the answer
runs on the box's own model.

Tag lives in **Settings › LosOS Tag**, where you keep your bots, set what
you read as, and write the skills an ask can carry.

## Visibility

A bot reads at one of the same three settings LosOS Repos gives a
repository, in the same order — private, internal, public:

- **Private**: your own data, your bots and the people you add. This is
  the default.
- **This box** (internal): everyone with an account on the box, once they
  have signed in. A bot at this visibility may read anything on the box.
- **Public**: anything the box may show over the edge, to anyone who can
  reach it without signing in.

The rule is one line: **a bot only reads what its visibility allows.**
Private is the tightest, public the widest. Your own clearance (what the
tag and the companion in your AI tools read as you) uses the same three
words and is yours to set on the same pane. A tag is a reader, never a
publisher: it never pushes, clones or publishes anything.

Whatever its visibility, a bot never reads past what you could open
yourself: the files in LosOS Cloud only for the box's owner, whose files
they are; your own repositories, or every repository for an
administrator; your own mail; and only the rooms you have joined. A
private area someone else graded stays theirs. A mention from another
server is never answered from the box's data.

## Bots

Every bot is a real chat participant — `@LosOS` is the built-in one —
with a name, a colour and a mascot, a visibility, and a maker. **New Bot**
opens one compact dialog for both creating and editing; the mascot you
pick is the one the chat shows. Tag one in a message and it answers; tag
two and they answer, and an answer that tags another bot hands the turn
on, three handoffs at most, so two bots can carry a thread between them
without looping forever. A bot reads only up to its own visibility,
whatever its persona says: the box's setting is the rule, not the
model's mood.

You can also make one without leaving Chat: **Message someone > New Bot**
opens the very same dialog, and the new assistant joins that picker as a
participant you can message.

An ask does not disappear while it runs. The assistant posts one line as
soon as it starts (`LosOS Tag is thinking…`), rewrites that same line as it
moves on (`is reading what it found`, `is writing`), and leaves the
answer in its place when the turn is done, so a slow ask looks like work
rather than silence. The line is in English, whatever the page's language.

![A room in LosOS Chat where Matus asked @LosOS which ferry they booked: under his message, LosOS Tag's one line reads LosOS Tag is reading what it found…](../img/losos-tag-status.png)

![The same room when the turn is done: the answer stands where the line was, marked as edited.](../img/losos-tag-answer.png)

## Skills

A skill is an instruction an ask can carry — the seeded ones come with
the box (*Find where I wrote it*, *Summarise this thread*, *What did I
miss*, *Plan it*), and you may write your own. A skill never raises a
visibility and never grants a tool; it only says how to go about the
answer.

## What the tag never does

Whatever its visibility, a tag never calls `sudo` or a shell, never buys,
sells, rents or lends storage or compute, and never touches anything on
disk in the owner's directories — their files are read and written
through LosOS Cloud's own application, not by an assistant. Web
search and browser actions go through native tool calling on the box's
self-hosted Unsloth endpoint; queries stay on the box, no names, files
or mail from the box ever go into a query, nothing leaves for a hosted
service.

## Bigger models, over the mesh

The model Assistants use is Qwen 3.5 0.8B by default (`tag.model` —
`unsloth/Qwen3.5-0.8B-GGUF`: a small model with vision, tools and
thinking, Apache License 2.0). An assistant that names a model of its
own keeps it, and a box with more memory can set `tag.model` to a larger
one. Ask AI and Build with AI have defaults of their own. A box too
small to hold even that asks over the network instead: in a mesh, the
edge runs a head per model group and the boxes lend their memory to it
([the mesh](../in-depth/mesh), [AI models](../in-depth/ai-models)), so a
4 GiB box can ask Qwen 3.8 Max or DeepSeek R1 — the head answers, the
lenders hold the weights. The ask queue pauses what nobody waits on
while the box is short of memory, and resumes it on its own; nothing is
dropped.
