---
title: Super duper secure messaging mode
sidebar_position: 4.61
slug: /manual/super-duper-secure-messaging
---

# Super duper secure messaging mode

Super duper secure messaging mode (SDSMM) adds separate SimpleX conversations to
[Chat](chat), beside your Matrix rooms and direct messages. It is on by default;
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
- **Private message routing.** The recipient's server cannot see which server
  the box connects to.
- **Encrypted at rest.** The SimpleX database on the box is encrypted
  (SQLCipher, with a random key sealed to the TPM, or to the box's own
  key without one, and never kept in plain text).
- **Nothing logged.** Message contents are never logged. Nothing goes through
  Synapse or Matrix; nothing leaves the box except encrypted to SimpleX
  relays.

## Turning it off

It is on wherever chat is. To turn it off, open **Settings** > **Features**
and switch off **Super duper secure messaging mode**.

The Nix options, which can also be set under **Settings** > **Advanced**:

- `losos.superDuperSecureMessaging.enable` runs Super duper secure messaging mode while `losos.chat.enable` is on; it is on by default.
- `losos.superDuperSecureMessaging.tor.enable` sends every connection to SimpleX relays through Tor, preferring `.onion` addresses; it is on by default.
- `losos.superDuperSecureMessaging.tor.socksPort` sets the box's Tor SOCKS port on the loopback interface, for simplex-chat alone; it is `9065`.
- `losos.superDuperSecureMessaging.smpServers` lists SimpleX SMP relay servers to use instead of SimpleX's preset servers; an empty list keeps the presets.
- `losos.superDuperSecureMessaging.suggestions.enable` shows the confidentiality notice when a conversation contains something the law requires kept confidential; it is on by default.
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

![The New SDSMM chat dialog in Chat showing Make an invitation with a QR code, a one-time invitation link and a Copy button.](../img/chat-super-duper-secure-invite.png)

## Groups

Beside one-to-one conversations there are groups. Make a group, name it,
and share its invitation link with the people you want in; messages are
end-to-end encrypted for every member; relay servers cannot read them;
groups are text only.

## Confidentiality notice

When a Matrix conversation (a direct message or a room) contains something
the law requires kept confidential, a notice appears above the
message box. Its title says
"The law requires this to stay confidential", and below it the ground and the
law that requires it. You can still type, but **Send**, attaching a
file and recording a voice note stay disabled until you do one of these:

- **Switch to SDSMM** moves the conversation there.
- **This isn't confidential** unlocks the message box for the text that caused
  the notice. The next text is checked again.
- Reword or delete the text in the message box, and the notice goes with it.

LosOS Tag's assistants know of the check and what it looks for, and are told to
keep such details out of their replies and their reasoning. What an assistant
writes does not set off the notice.

To turn the notice off, use
`losos.superDuperSecureMessaging.suggestions.enable`, under **Settings** >
**Features** or **Settings** > **Advanced**.

After the switch, the Matrix conversation has no message box in that browser.
Its messages stay readable, and a button below them leads to the SDSMM conversation.

Whose law it names depends on your browser's time zone. In Slovakia it names
the Slovak acts below. Elsewhere in the EEA (the EU, Iceland, Liechtenstein
and Norway) it names only EU law, such as GDPR. Anywhere else, Switzerland
included, the time zone does not show which law applies, so its title says
"This is usually kept confidential by law" and the reason names the duty
(medical secrecy, banking secrecy, a trade secret) without citing a statute.

The grounds it recognises, and the law it names in Slovakia:

| Ground | The law it names |
| --- | --- |
| Health | GDPR Art. 9; medical records under Act No. 576/2004 Coll. |
| Orientation, religion, politics, union, ethnicity, genetics | GDPR Art. 9 |
| Criminal records | GDPR Art. 10; Act No. 330/2007 Coll. on the criminal register |
| ID numbers, the birth number | GDPR Art. 87; § 78 of Act No. 18/2018 Coll. |
| Card and account details | GDPR; banking secrecy, § 91 of Act No. 483/2001 Coll. |
| Tax matters | Tax secrecy, § 11 of Act No. 563/2009 Coll. |
| Attorney's secrecy, trade secrets, NDAs | § 23 of Act No. 586/2003 Coll.; § 17 of the Commercial Code; EU Directive 2016/943 |
| Inside information | EU Market Abuse Regulation No. 596/2014 |
| Passwords and access codes | GDPR Art. 32; Cybersecurity Act No. 69/2018 Coll. |

The decision runs in your browser, never on the box; what you type or
receive is not sent anywhere to check it. Exact checks run first: a
card number or IBAN that passes its check digits, a valid birth number, a
password given with its value, a named NDA. Any other text of three words or
more, names after an @ and links aside, goes to a small
multilingual model, **multilingual-e5-small** (MIT licence, 118 MB),
fetched once from the box and kept by the browser. It compares the message
with labelled examples in English, German and Slovak and shows no notice
unless the message is clearly more similar to the examples of a ground than to
everyday chat. On two cores it takes about 20 ms a message. On the project's
test set it recognised 95 of 108 messages with a ground and flagged 2 of 104
everyday ones. With AI switched off on the box, only the exact checks run.

Switching happens only when you click. Clicking posts one message into
the Matrix conversation with an invitation link for the others; nothing is
moved, old messages stay where they are.

## Limits

- Text only for now; no files; calls stay on Matrix; ordinary chat is unchanged.
- Contacts are added only by one-time invitations; no phone number, no username, no ID.
- SimpleX relays are SimpleX's preset servers unless `losos.superDuperSecureMessaging.smpServers` lists your own.
- Old messages are never moved.
