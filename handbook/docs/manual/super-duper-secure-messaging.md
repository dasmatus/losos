---
title: Super duper secure messaging mode
sidebar_position: 4.61
slug: /manual/super-duper-secure-messaging
---

# Super duper secure messaging mode

Super duper secure messaging mode adds separate SimpleX conversations to
[Chat](chat), beside your Matrix rooms and direct messages. It is opt-in;
ordinary chat is unchanged. Conversations are one-to-one and in groups.
Text only for now: no files; calls stay on Matrix.

## What it guarantees

- **No user identifiers at all.** No phone number, no username, no ID.
  Contacts are added only by a one-time invitation link, or its QR code,
  passed out of band.
- **Double-ratchet end-to-end encryption.** With post-quantum
  protection; relay (SMP) servers cannot read messages.
- **Tor by default.** Every connection to SimpleX relays goes through Tor,
  preferring the relays' `.onion` addresses; no relay sees the box's IP
  address.
- **Private message routing.** The recipient's server never learns which
  server the box talks to.
- **Encrypted at rest.** The SimpleX database on the box is encrypted
  (SQLCipher, with a random key sealed to the TPM, or to the box's own
  key without one, and never kept in plain text).
- **Nothing logged.** Message contents are never logged. Nothing touches
  Synapse or Matrix; nothing leaves the box except encrypted to SimpleX
  relays.

## Turning it on

Open **Settings** > **Features** and switch on **Super duper secure
messaging mode**. Chat is on by default; this mode needs it.

The Nix options, which can also be set under **Settings** > **Advanced**:

- `losos.superDuperSecureMessaging.enable` switches Super duper secure messaging mode on, if `losos.chat.enable` is on.
- `losos.superDuperSecureMessaging.tor.enable` sends every connection to SimpleX relays through Tor, preferring `.onion` addresses; it is on by default.
- `losos.superDuperSecureMessaging.tor.socksPort` sets the box's Tor SOCKS port on the loopback interface, for simplex-chat alone; it is `9065`.
- `losos.superDuperSecureMessaging.smpServers` lists SimpleX SMP relay servers to use instead of SimpleX's preset servers; an empty list keeps the presets.
- `losos.superDuperSecureMessaging.suggestions.enable` shows a sensitive-topic suggestion when a conversation looks sensitive; it is on by default.
- `losos.superDuperSecureMessaging.port` sets simplex-chat's WebSocket API port on the loopback interface; it is `5225`.

## Turning Tor off

:::warning[Relays see the box's IP address]
Setting `losos.superDuperSecureMessaging.tor.enable` to `false` sends
connections to SimpleX relays without Tor, and the relays then see the
box's IP address. Turning Tor off is possible but warned against.
:::

## Adding a contact

In the conversation list, under **Super duper secure messaging mode**,
start a new conversation. Two choices:

- **Make an invitation:** the box creates a one-time invitation and shows
  it as a link or a QR code; send it to the other person over a channel
  you trust; it works once.
- **Use an invitation:** paste a link you were sent.

## Groups

Beside one-to-one conversations there are groups. Make a group, name it,
and share its invitation link with the people you want in; messages are
end-to-end encrypted for every member; relay servers cannot read them;
groups are text only.

## Sensitive-topic popup

When a Matrix conversation (a direct message or a room) looks sensitive,
a card appears above the message box; the message box still works. It names
the reason, such as "This looks like it contains tax details". One button,
**Switch to Super duper secure messaging mode**, is all it offers. It
cannot be dismissed, only switched. The only way to turn it off is
`losos.superDuperSecureMessaging.suggestions.enable`, under **Settings** >
**Features** or **Settings** > **Advanced**.

It suggests switching when a conversation looks to contain:

- taxes;
- banking or salary;
- personal data;
- employment or HR;
- health;
- passwords;
- legally confidential matters such as NDAs, trade secrets, insider
  information, legal advice, criminal records, family matters and the
  GDPR special categories.

The check runs in your browser, never on the box; what you type or receive
is not sent anywhere to check it. A small multilingual model,
**multilingual-e5-small** (MIT licence, 118 MB), is fetched once from the
box and kept by the browser. With AI switched off on the box, a word list
decides instead.

Switching happens only when you click. Clicking posts one message into
the Matrix conversation with an invitation link for the others; nothing is
moved, old messages stay where they are.

## Limits

- Text only for now; no files; calls stay on Matrix; ordinary chat is unchanged.
- Contacts are added only by one-time invitations; no phone number, no username, no ID.
- SimpleX relays are SimpleX's preset servers unless `losos.superDuperSecureMessaging.smpServers` lists your own.
- Old messages are never moved.
