---
title: Chat
sidebar_position: 4.6
slug: /manual/chat
---

# Chat


![A repository's room in LosOS Chat, with what LosOS Repos posted there.](../img/chat-room.png)

LosOS Chat is a messenger on the box for everyone with a LosOS Login account.
People write to each other in direct messages and in rooms, share pictures
and files, reply in threads and react to messages. Direct messages and new
rooms are end-to-end encrypted, so the box stores only what it cannot read.

Chat uses Matrix, an open standard for messaging, and runs on the box
itself. Nothing goes to an outside service. The Matrix server on the box is
Synapse. A box that had chat before it moved to Synapse starts with an empty
chat: the old Dendrite conversations stay where they were, but chat no longer
reads them.

## When chat is there

Chat is on by default, on every box. It needs no mesh, no edge and no shared
storage: a box used on its own has it. **Chat** is in the sidebar of
the admin pages as soon as the box is claimed.

Chat belongs to the owner's account on the box and keeps everything in its
data folder, on the box's encrypted disk and in its backups. Joining a mesh,
sharing storage or leaving again changes nothing about it: the rooms, the
messages and the files stay where they are. A box that ran chat on the shared
side before moves its messages into the owner's folder once, on the first
start after the update.

Talking with people on other boxes is a separate setting, **Federation**
(`losos.chat.federation.enable`). With the default `.local` name it reaches the
boxes on your own network and nothing else.

To turn chat off, switch `losos.chat.enable` off under **Settings** >
**Advanced**. The sidebar entry goes, and the chat address leads back to the
admin pages.

## Signing in

Open **Chat** in the sidebar, or go to `https://<name>.local/chat/`. Chat is
one of the [admin pages](admin-pages), beside the same sidebar. Your
conversations unfold under **Chat** in that sidebar, and the open one takes the
rest of the window. From any other page, the arrow beside **Chat** lists them by
name. On a phone, Chat opens on the list. It uses your LosOS Login sign-in. There is no separate chat password.

When you sign out of LosOS Login, chat signs out too. When an administrator
removes someone in **Settings** > **Users**, that person's chat devices are
signed out at once.

Everyone's chat address is `@<sign-in name>:<name>.local`, for example
`@eva:mattbox.local`.

## Message keys

Your encrypted messages need keys, and chat makes and stores them for you.
The passkey you sign in to LosOS Login with opens them. There is no key to
write down.

The first time you open chat, your browser asks for that passkey. Confirm
it the way you unlock this computer or phone (a fingerprint, your face, a
PIN or a security key). Chat then makes your keys, seals them with the
passkey and keeps the sealed copy on the box. Only your passkey opens it:
the box, its administrator and the other people on it cannot.

If you sign in with only a password, open **Message keys** below the list of
conversations and click **Add a passkey**. LosOS Login asks for your password
once more and adds the passkey to [your
account](sign-in-and-spare-key#your-account). From then on it asks for the
passkey, or an authenticator app if you have one, each time you sign in with
your password.

When you open chat in another browser or on another computer, your
browser asks for the passkey once, and your earlier messages open. Your
passkey has to reach that device: a passkey your phone or password
manager keeps in sync works everywhere you are signed in to it. A
security key works where you plug it in.

If your browser does not ask by itself, or you closed its prompt, open
**Message keys**, click **Use your passkey** and confirm it. A message this
device cannot read yet has a **Message keys** button beside it that opens the
same place.

Some passkeys sign you in but cannot open messages, and **Message keys** says
so. Passkeys added before LosOS asked for this are often like that. Remove
the passkey under **Settings** > **Your account** and add it again.

A passkey belongs to one address of the box. If you open chat under another
address, such as another name of the box, no passkey opens your messages
there yet. **Message keys** then offers **Confirm from another device**:
compare the emoji both devices show, then click **Use your passkey**, so you
do this only once for each address. An IP address cannot have a passkey, so
there you confirm each new device this way.

On a device that reads your messages, **Message keys** lists your devices and
lets you verify each one.

If you lose your passkey, remove it under **Settings** > **Your account** and add
a new one there. Then, on a device that still reads your messages, open
**Message keys** and click **Use your passkey**. Without
the passkey or such a device, nobody can open the messages sent before, and
that includes the box's administrator. A passkey that your password manager
keeps in sync is safer than one that exists on a single device.


## Super duper secure messaging mode

Super duper secure messaging mode adds separate SimpleX conversations,
one-to-one and in groups, beside ordinary Matrix chat: no user
identifiers, one-time invitations, double-ratchet end-to-end encryption
with post-quantum protection, Tor; text only. It is on by default, switched off
under **Settings** > **Features**. See [Super duper secure messaging
mode](super-duper-secure-messaging).

## Writing to people

- **A direct message:** click **Message someone**, the icon beside **People**, and pick a person. Everyone
  with a LosOS Login account on the box is in the list, and so is everyone in
  your [contacts](contacts) with a chat address. A contact's **Chat** button
  opens the same conversation. The tag button beside a person in this picker
  gives them a [tag](contacts#tags) in your contacts; if they are not there
  yet, they are added with it.
- **An assistant:** click **New Assistant** in the **Message someone** picker. The same
  compact dialog as in **Settings > Assistants** sets the assistant's name,
  colour, mascot and visibility; once saved it appears in this picker as a
  participant you can message. The assistant's model is set afterwards in Settings.
- **A room:** click **New room**, the plus beside **Rooms**, give it a name, and choose whether it is
  public on the box or by invitation only. Invite people from the room's
  header.
- **Find rooms to join**, the people icon beside **Rooms**, lists the public rooms on the box.
- **To find a conversation**, use the search at the top of the sidebar
  (Ctrl+K). It finds conversations by name from every page.

## In a conversation

Hover over a message to reply, reply in a thread, edit or delete it. The quick
reactions show in a bar under it. Press one to add it, and press it again to
remove it. Right-click a message for the same and to copy its text
([the right-click menu](admin-pages#the-right-click-menu)). A room's
threads are listed under it in the sidebar, the latest first; click one
to open it, and the arrow at its top to go back.

While someone writes, **Eva is typing…** shows above the messages, and three
dots beside the conversation's name in the sidebar; both go away when they
send or stop typing. In a room, the faces of the people writing stand beside
both, and a number counts the ones that did not fit. Point at a conversation in the sidebar to read its last
message.

Attach pictures, videos and files with the paper clip, by pasting or by
dragging them in. In an encrypted room they are encrypted before they leave
your browser. The microphone records a voice message. A video or sound over
4 MB loads when you press play.

With LosOS Cloud on the box, the cloud button next to the paper clip sends
files straight from your Cloud. A file someone sends you has a cloud button
on its card, and **Save to LosOS Cloud** in its right-click menu. Either saves it,
decrypted, in the **Chat** folder of your Cloud, and the button then
opens it there. From LosOS Cloud, sending a file in chat asks which
conversation it goes to.

## Formatting a message

The field you write in supports Markdown, the same syntax Notes uses. You
see it as you type: `**bold**`, `*italic*`, `~~strike~~`, `==highlight==`,
`` `code` ``, fenced code blocks, lists, task lists `- [ ]`, quotes `>`,
headings, links, tables, maths `$x^2$` and callouts `> [!tip]`. The marks
stay in your text; they are dimmed while the caret is inside and fade away
when you move on. There is no toolbar.

Enter sends, Shift+Enter starts a new line (and continues a list).

Messages arrive drawn the same way: bold, lists, tables, task lists (read
only), maths, callouts and coloured code in the languages Notes colours.

Chat leaves a few Notes features out and shows them as typed:

- `[[wikilinks]]` and `![[embeds]]`: chat has no vault; use `@` to link a
  person, file or issue.
- Properties at the top of a note.
- `%%comments%%`: they would hide words from the reader.
- `#tags`, footnotes and MDX components.
- Pictures from the web (shown as a link).

The text that is sent is the Markdown itself, so other Matrix apps show it
as plain text.

A small row of profile pictures under a message shows who has read up to there.

![Juraj's conversation with Eva Lipková in LosOS Chat: its thread is a row under her name in the sidebar, and beside it his edited message about the boot times, her question with two reactions and a reply in a thread, his answer with a picture, and the paper clip, the cloud button and the microphone.](../img/chat.png)

## GIFs

An administrator can let people send GIFs, from GIPHY, from Tenor, or both.
Both are off until then, because a GIF is a picture from a company outside
the box, and that company sees who looks at it.

**GIPHY.** Get an API key on GIPHY's developer dashboard, then on
Settings › Advanced set `chat.gifs.giphy.key` to it, and pick the strongest
rating searches may show with `chat.gifs.giphy.rating` (`g` unless you
change it). Then turn GIPHY on under Settings › Features; its switch waits
until there is a key, and without one GIPHY stays off. The GIF button
beside the emoji button in the composer then searches GIPHY, or shows what
is trending, and a click sends the GIF. GIPHY's terms require the search and
every picture to go straight from each browser to GIPHY, never through the
box, so GIPHY sees what people search for and which GIFs they look at. The
box keeps no copy: the message holds the GIF's id and a link to it on GIPHY,
and other Matrix apps show that link. GIPHY's mark stays at the foot of
the picker; hover the mark beside it to read what goes to GIPHY, and click
it for GIPHY's terms and privacy policy. A new key is limited by GIPHY to
100 searches an hour for the whole box; GIPHY lifts that once it approves
the app.

**Tenor.** Google closed Tenor's search to other apps in June 2026, so the
picker's Tenor tab opens Tenor's own site in a new tab. Copy a GIF's link
there and paste it as a message. With `chat.gifs.tenor.enable` on, LosOS
Chat shows such a link as Tenor's own embed of the GIF. That embed loads
Google's and Facebook's trackers for everyone who sees it, and it works in
Chromium-based browsers only (Chrome, Edge, Brave and the LosOS app on
Windows); other browsers show the link.

GIFs are never offered in Super duper secure messaging mode.

## Other Matrix apps

Other Matrix apps, such as Element on a phone or a computer, sign in to the
box's chat through LosOS Login:

1. In the app, choose to sign in on another server and enter the box's
   address, such as `https://mattbox.local`.
2. Choose **Continue with LosOS Login**. The app opens LosOS Login in a
   browser; sign in there as you do on the admin pages.
3. Back in the app, you are in chat as yourself, with your rooms and
   people.

The app must trust the box's certificate: install the box's certificate on
that device first (the first-run wizard offers it), or reach the box
through an edge, whose names have certificates every device trusts. Like
the chat page, other apps reach the box from its network, or through an
edge.

Such an app stays signed in until you sign out in the app, or someone
removes you from the box, which signs all your chat devices out. Signing
out of LosOS Login in a browser does not sign the app out. A person held
to their own account, or muted, is held or muted in the app too.

Calls started in LosOS Chat ring only in LosOS Chat.

If an app that was signed in suddenly asks you to sign in again,
sign in once more through LosOS Login. The box keeps a list of
which chat devices belong to the chat page; when that list can't be read,
the box lists the devices again, and an app signed in before that counts
as a chat page and must sign in again. LosOS Chat itself is not affected.

## Other LosOS boxes

Chat reaches the LosOS boxes on your network. Write to `@eva:kitchenbox.local`
from `mattbox.local` and the message goes from one box to the other, without
leaving the network. A box named `.local` answers other chat servers only
from the network it is on.

![The same room in the chat of a second box, joined from kitchenbox.local.](../img/chat-other-box.png)

To write to people on Matrix servers on the internet as well, the box needs a
domain of your own that they can reach. `losos.chat.federation.enable` in
**Settings** > **Advanced** turns the connection to other servers off
completely.

A repository in [LosOS Repos](losos-repos#a-chat-room-for-a-repository) can have
a room here, where LosOS Repos posts what happens in it. People of other boxes
also sign in to LosOS Repos with their chat address.
