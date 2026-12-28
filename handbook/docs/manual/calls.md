---
title: Calls
sidebar_position: 11
slug: /manual/calls
---

# Calls

![A call in LosOS Chat.](../img/call-two.png)

People on the box can call each other from LosOS chat, by voice or with video,
in a direct message or in a room of up to eight people. The call goes through
the box, and the box cannot decrypt it. Every frame of picture and sound is
encrypted in the browser that sends it and decrypted in the browsers that
receive it.

Calls follow MatrixRTC, Matrix's standard for calls in rooms, as LosOS's own
call type, `org.losos.call`, with one call per room. Everyone in a call
publishes a membership naming the box's call server, `losos-calls`, so a
Matrix app that does not support this call type ignores it instead of offering
a **Join** that cannot work. Ringing, declining and the exchange of encryption
keys use MatrixRTC's own events. Picture and sound go through `losos-calls`,
not LiveKit.

## When calls are there

Calls are part of chat, so they are there wherever chat is, with or without a
mesh or an edge. They also need
**Settings → Advanced → `losos.calls.enable`**, which is on unless you turn
it off. With chat or this off, rooms have no call buttons and the box runs
nothing for calls. Turning one back on brings them back after the next
Apply.

## Starting a call

Open a room or a direct message. The header has two buttons, **Voice call**
and **Video call**. Your browser asks once for the microphone, and for the
camera when you start with video.

Only people in the room can start its call or join it. Before the box
opens a call it asks its homeserver who has joined the room, and a call's
key that comes from anyone else is ignored.

A call does not need a camera. If the browser opens none, because there is
none or because you did not allow it, you join with your camera off and a
message says so; the others hear you as usual. Without a microphone you
join listening only, and the microphone button asks for it again.

In a direct message the other person gets a card in the corner of whatever
page of the box they have open, LosOS Cloud and the settings included, that
rings for a minute and a half. In a room everyone gets it
when the person starting the call may notify the whole room, which by
default means a room admin; otherwise the others see the call in the
timeline. **Answer** joins the way the call was started. On a video call,
**Answer without video** joins with the microphone only. **Decline** hides
the card. In a direct message it also tells the caller, whose call then
closes. The card's buttons are icons; rest the pointer on one for its name.

Answered away from chat, the call opens over the page you are on, and the
page is there as you left it when the call is over. LosOS Chat in another tab
of the same browser waits for the end of the call and then connects again. If
you are already in a call, answering says so and changes nothing. A call you
did not take is listed under the bell, with icons to call back and to write.

The room's timeline says that a call started. While it lasts, the line has
a **Join** button, so someone who missed the ring, or who left, can come
back. If someone's browser closes or loses the network, the others see them
leave within half a minute. When the last person leaves, the timeline says the
call ended. Other
Matrix apps show a short notice instead, with a link that opens the call in
LosOS Chat, where people sign in with LosOS Login.

Rooms and direct messages made in LosOS Chat are ready for calls. In a room
made with an older LosOS, a room admin turns calls on by starting the first
one. Until then, anyone else who tries gets a message saying so.

## During a call

Each person has a tile. A tile shows their camera, or their picture while
their camera is off. The buttons at the bottom turn your microphone and
your camera off and on, share your screen, switch your background, invite
a guest, change your voice, add LosOS, open podcast mode, and leave the call. Turning the
camera off stops it, so its light goes out, and sends nothing until you
turn it on again.

Your voice is sent at 128 kb/s over the full range of hearing, with the
browser's echo cancellation and noise suppression on. Your camera sends a
steady 30 frames a second. When the connection is too slow, it lowers the
sharpness first and keeps the movement smooth; a shared screen does the
opposite and keeps its text sharp.

The **End-to-end encrypted** label at the top says how many frames your
browser has sent encrypted, and how many it has received and opened.

## Your voice \{#your-voice}

**Change my voice** changes how the others hear you: **Deeper**, **Higher**,
**Giant**, **Chipmunk** or **Robot**, and **Natural** for your own voice.
It happens in your browser before the call is encrypted, so the box and
the others get only the changed voice, and nobody can tell it from yours.
The choice is remembered for your next calls until you pick **Natural**.

## Your background

When your camera is on, the room behind you is black. Your browser finds
you in each picture and blacks out everything else before the picture is
encrypted, so the box and the others never get your room. The button
**Show your room behind you** sends the camera as it is, and
**Black out your background** turns the black back on. The browser
remembers your choice for the next call.

If the browser cannot black out the background, your camera sends nothing
rather than your room, and a message says so.

## Sharing your screen

**Share your screen** asks your browser which screen, window or tab to
share. While someone shares, their screen fills the middle of the call and
the people move to a strip beside it. **Stop sharing**, or the browser's own
stop button, ends it. The screen is encrypted with the same keys as the
camera.

## Podcast mode

Podcast mode streams the call to an RTMP address, such as the one YouTube
or Twitch gives you with a stream key. **Podcast mode** opens a panel with:

- the RTMP address, starting with `rtmp://` or `rtmps://`;
- a title and a subtitle, drawn under the picture;
- an overlay, a PNG drawn on top, for a logo or a frame.

The stream shows the people in a grid, or a shared screen in the middle
with the people beside it, as the call does. **Go live** starts it and
**End the stream** stops it. One person streams a call at a time, and
everyone in the call sees a **Live** badge while the stream runs.

A live stream is public, so it is the one part of a call that is not end
to end encrypted. Your browser puts the picture and the sound together
from the call it has already decrypted and sends them to your box, which
passes them to the RTMP address. The stream key stays in your browser and
the box, and the box never writes it to its logs.

## Guests

Someone with no account on the box can join one call with a guest link.
**Invite a guest** makes the link and shows it with a **Copy link**
button. Send it to the person you invite. They open it in a browser, give
a name, and join. The others see them as *name (guest)*.

A guest link:

- opens this call only, for 12 hours;
- lets in one guest at a time;
- gives no account, no chat and no access to anything else on the box;
- stops working for the guest once everyone from the room has left.

Guest links come from an official LosOS edge, on the box's public name, so a
box without one cannot make them. The edge makes the link but cannot listen
in. The part after `#` is a secret your browser makes, and a browser never
sends that part to a server. Your browser gives it to the others in the call
in chat's encrypted messages. The guest's browser and each person's browser
use it to check each other, then agree on a key for the two of them with keys
made for this call only, and only then send the call's keys. Someone with the
link but without the part after `#` gets into the call and sees and hears
nothing.

## LosOS in the call \{#losos-in-the-call}

**Add LosOS** adds the box's assistant to the call. It listens, and when
someone says its name it answers out loud, to everyone, in a voice of its own.
Say "LosOS, what is on the list for Friday?" and it answers. For about twenty
seconds after it has answered, the same person can go on without saying the
name. "Stop" silences it, whoever says it, and so does **Stop talking** in its
panel. **Remove LosOS** takes it out of the call.

Its tile has a robot in place of a picture, and every person's call shows
it, so nobody is listened to without knowing.

Calls are end-to-end encrypted, so the box cannot decrypt them, and neither
can an assistant that runs on the box. LosOS therefore joins from the browser
of the person who added it, as a second member of the call, with the keys that
person already has. That browser does the listening and the speaking:

- Whisper, a speech recognizer, turns each person's voice into text. Each
  person's sound comes in a stream of its own, so the text shows who said
  what.
- Kokoro, a speech synthesizer, speaks the answer.
- Both run as WebAssembly on that person's computer. A recent computer does
  this without a delay; on a slow one the answers come later.

The first time, the browser downloads the two models, about 150 MB, from
the box and keeps them. Nothing is fetched from anywhere else. After that
a call starts without a download.

What leaves the browser is the question, as text, to the box's assistant,
LosOS Tag, with the last few minutes of the conversation so that a question
such as "what's your view?" can be answered. The recorded sound stays in the
browser and is deleted as soon as it has been turned into text. When the
person who added LosOS leaves the call or closes the page, LosOS leaves with
them.

The answer is read aloud to everyone in the call, so by default the
assistant does not use the files, mail and rooms of the person who added
it. **May use my files, mail and rooms** in its panel turns that on for
this call.

LosOS understands and speaks English for now. It is on unless you turn off
**Settings → Advanced → `losos.calls.agent.enable`**, and with that off the
box serves no speech models and the button is gone.

## Calling your assistants \{#calling-your-assistants}

Each assistant you make in LosOS Tag is listed as a person in LosOS Chat, and
a chat with one is an ordinary chat, with the phone and the camera button in
its header. Press one and the call starts with the assistant already in it: no
name to say, no **Add LosOS** to press. Press the camera and its tile shows an
animated face, which blinks, looks up while the answer is being prepared and
opens its mouth wider when the voice is louder. Press the phone and it is a
voice call.

Every assistant has a voice that stays the same from call to call, picked from
the name. You just talk. It answers with what you may read yourself, since
only you hear the answer, so **May use my files, mail and rooms** is on from
the start and you can turn it off in its panel. What it can read and may do is
what you set in **Settings → LosOS Tag** for that assistant.

It works the way LosOS in a group call does. It joins from your browser, so
the call stays encrypted, and it needs the same two speech models. It receives
your voice and not your picture: your camera goes to the people in the call
and never to the assistant. When you hang up, it leaves the call.

## What the box can read \{#what-the-box-sees}

The box forwards each frame to the others in the call without opening it. It
can read who is in which call and when, how large the frames are and how often
they come. It never has the picture or the sound, apart from a podcast stream
that someone sends it to pass on.

Adding LosOS changes none of this for the box: it joins from a browser and
holds the same kind of keys, so the box still gets only encrypted frames.
LosOS hears a call only when someone in that call adds it.

Each person's browser makes its own key for the call. Browsers send their keys
to each other in chat's encrypted messages between devices, which the box
passes on but cannot read. The keys change while the call runs:

- When someone joins, everyone moves to the next key, which the new person
  gets. They cannot open anything sent before they came.
- When someone leaves, everyone makes a new random key and gives it only to
  the people who stayed. The person who left cannot open anything sent
  after.
- Every five minutes, everyone moves to the next key anyway.

Keys are kept in the browser's memory only and are deleted when the call ends.
Nothing is saved, so a key found later opens nothing from the call.

One limit is worth knowing. A browser sends its key to the devices in
the call, as the box's chat server lists them. Someone who had taken
over the box's software could list a device of their own. Verify each
other's devices in chat (**Message keys**, then **Verify**) to know that a
device is really the other person's.

## Browsers

A browser needs to be able to encrypt frames to join a call. Current
Firefox, Chrome, Edge and Safari can. A browser that cannot shows no call
buttons, and it never sends a frame without encryption.

## Where calls work

On a box that is on its own network, calls work between computers that
reach the box there. The box takes the media on UDP port 7882
(**Settings → Advanced → `losos.calls.udpPort`**), which is open on its
firewall while calls are on.

On a box that goes through an edge, the media goes through the edge too.
The box keeps one QUIC connection to the edge and opens no port of its
own, and people and guests send their media to a port on the edge. The
frames are as encrypted there as on the box.
