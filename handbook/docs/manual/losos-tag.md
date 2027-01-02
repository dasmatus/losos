---
title: LosOS Tag
sidebar_position: 4.7
slug: /manual/losos-tag
---

# LosOS Tag

LosOS Tag is the assistant you tag in LosOS Chat. Write `@LosOS` in a
message, or accept the composer's suggestion when a room's questions go
unanswered. The box answers in the thread using its own search across your
files in LosOS Cloud, code in LosOS Repos, mail and chat rooms. Nothing
leaves the box; the answer runs on the box's own model.

Configure Tag in **Settings › LosOS Tag**, where you manage your bots, set
your clearance and write skills.

## Visibility

A bot reads at one of the same three visibility levels LosOS Repos uses
for a repository, from most to least restrictive:

- **Private**: your own data, your bots and the people you add. This is
  the default.
- **This box** (internal): everyone with an account on the box, once they
  have signed in. A bot at this visibility may read anything on the box.
- **Public**: anything the box may show over the edge, to anyone who can
  reach it without signing in.

The rule is one line: **a bot only reads what its visibility allows.**
Private is the most restrictive, public the least. Your own clearance (what the
tag and the companion in your AI tools read as you) uses the same three
words and is yours to set on the same pane. A tag only reads: it never pushes,
clones or publishes anything.

Whatever its visibility, a bot never reads past what you could open
yourself: the files in LosOS Cloud only for the box's owner, whose files
they are; your own repositories, or every repository for an
administrator; your own mail; and only the rooms you have joined. A
private area someone else graded stays theirs. A mention from another
server is never answered from the box's data.

## Bots

Every bot is a real chat participant (`@LosOS` is the built-in one), with
a name, a colour, a mascot, a visibility and a maker. **New Assistant** opens one
compact dialog for both creating and editing. Say there what the assistant
does, in a sentence or two; the mascot you pick is the one Chat shows. Tag one bot in a message and it answers; tag two and both
answer. If a bot tags another bot in its reply, the turn passes on for up to
three handoffs, so two bots can answer each other in a thread without looping
forever. A bot reads only up to its own visibility, whatever its persona says:
the box enforces this setting, whatever text the model writes.

You can also make one without leaving Chat: **Message someone > New Assistant**
opens the very same dialog, and the new assistant joins that picker as a
participant you can message.

You can see the progress of an ask while it runs. The assistant posts one line
as soon as it starts (`LosOS Tag is thinking…`), rewrites that same line as it
moves on (`is reading what it found`, `is writing`), and leaves the
answer in its place when the turn is done, so you can see that a slow ask is
still running. The line is in English, whatever the page's language.

![A room in LosOS Chat where Matus asked @LosOS which ferry they booked: under his message, LosOS Tag's one line reads LosOS Tag is reading what it found…](../img/losos-tag-status.png)

![The same room when the turn is done: the answer stands where the line was, marked as edited.](../img/losos-tag-answer.png)

## In a group chat

An assistant is a member of a room like anyone else. Pick it under **Who is
in it** when you make a room, or invite it to a room later. It then answers
the messages that name it with `@`, mention it or reply to it, and it writes
nothing otherwise. In a room of just you and the assistant it answers
everything. You can remove it again from the room's settings.

A question about LosOS or the box is [looked up in this
handbook](./ai.md#questions-about-losos) first, and the last line of the
answer links the pages.

An assistant reads only the rooms it is a member of. It reads the room's
last messages before it answers, including what the other assistants there
said, so you don't have to repeat yourself. Apart from the questions put to
it, what it read is kept in memory and never written to disk. The turn
passes only to an assistant that is in the same room.

Assistants can't read end-to-end encrypted rooms. A room you make with an
assistant in it is therefore not encrypted, and the dialog says so. An
assistant invited to an encrypted room declines, and one already in a room
leaves when somebody turns encryption on.

Rooms with assistants are normal Matrix rooms, so they work the same from
Element or any other Matrix app signed in to your box.

## Skills

A skill is an instruction attached to an ask. Four seeded skills come with
the box (*Find where I wrote it*, *Summarise this thread*, *What did I
miss*, *Plan it*), and you may write your own. A skill never raises a
visibility and never grants a tool; it only says how to go about the
answer.

## What the tag never does

Whatever its visibility, a tag never calls `sudo` or a shell, and never
buys, sells, rents or lends storage or compute. It also never opens the owner's
directories on disk; those files are read and written through LosOS
Cloud's own application. Web search and browser actions use native tool
calling on the box's self-hosted Unsloth endpoint. Queries stay on the box,
no names, files or mail ever enter a query, and nothing is sent to a hosted
service.

## Bigger models, over the mesh

Assistants use the box's one model, the same as every other AI
feature (`ai.model`, Qwen 3.5 0.8B or 2B by the box's memory; see
[AI](./ai.md)). An assistant that names a model
of its own keeps it, and a box with more memory can set `ai.model` to a
larger one. A box without enough memory for a local model uses one over the mesh
instead. The edge runs a head per model group while member boxes lend their
memory ([the mesh](../in-depth/mesh), [AI models](../in-depth/ai-models)), so a
4 GiB box can ask Qwen 3.8 Max or DeepSeek R1: the head answers, and the lending
boxes keep the weights in memory. The ask queue pauses what nobody waits on
while the box is short of memory, and resumes it on its own; nothing is
dropped.
