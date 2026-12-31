---
title: LosOS in Telegram
sidebar_position: 10.2
slug: /manual/telegram
---

# LosOS in Telegram

The LosOS app also runs inside Telegram, as a Mini App: a web page that a
Telegram bot opens. It has the app's own start screens, and then shows your
box's web pages, the same ones a browser shows. You sign in at LosOS Login on
the box.

There is no shared LosOS bot. You make your own, and it needs no server.

## Make the bot

1. In Telegram, open [@BotFather](https://t.me/BotFather), send `/newbot`, and
   pick a name. It answers with a token. Whoever has the token controls the
   bot, so do not share it.
2. Save the token in a file on a computer that has [Bun](https://bun.sh) and a
   copy of the LosOS repository. Then run this in the repository:

   ```sh
   bun packaging/telegram/set-up.ts < token.txt
   ```

   It gives the bot its **Open** button and its description in English, Slovak
   and German. The script neither prints the token nor keeps it. Delete
   `token.txt` afterwards.
3. Open your bot in Telegram and press **Open**.

For a link that opens the app straight away, send @BotFather `/mybots`, pick
the bot, and under **Bot Settings** > **Configure Mini App** give
`https://losos.dasmat.us/telegram/` as its address. Then
`https://t.me/<bot>?startapp` opens the app, and
`https://t.me/<bot>?startapp=switch` opens it and asks which box you want.

## Open your box

The app asks for your box once and opens the same one next time. To open
another, choose **Switch box** in the menu under your picture, or **Settings**
in Telegram's own menu for the app.

Telegram opens a box only over https and only with a certificate the device
trusts, so what you can reach depends on where you are:

| Where you are | What to type | What opens |
| --- | --- | --- |
| On the box's network | `<name>.local` or the box's address, once the [box's certificate](../start/first-run#step-1-trust-this-box) is installed on the device | Every page, as in a browser |
| Anywhere else | The box's public address, if it has an [edge](../in-depth/master-proxy) | LosOS Cloud and LosOS Repos |

The admin pages stay closed from outside, in Telegram as in a browser.

An app cannot search the network from inside Telegram, so it does not list the
boxes near you. You type the name.

In Telegram for the web, the box opens in a new browser tab, because a box
does not let another site show its pages in a frame.

## What Telegram can see

The box's pages run in Telegram's own web view, on Telegram's app. Telegram's
servers do not carry the pages: your device talks to the box directly. But the
Telegram app itself controls that web view and could read what it shows. If
that is not acceptable for your files, use the
[LosOS app](offline-and-installing) or a browser instead.

The start page does not read who you are on Telegram. It keeps the list of
your boxes on the device, in the web view's own storage.
