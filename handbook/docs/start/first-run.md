---
title: The first run
sidebar_position: 3
---

# The first run

The first time you open the box's address, the admin pages show a five-step
setup, one page per step. Do it soon after the install, from a computer on your own network.
Whoever finishes the wizard first owns the box. It also works in a browser
[without JavaScript](../manual/without-javascript#setting-up-a-new-box).

## Step 1: Trust this box

The box serves HTTPS with a certificate it made itself. That certificate is not
on your browser's list of trusted certificates, so the browser does not trust it
yet. Everything after this step should be sent over the encrypted connection,
including the password you are about to set. That is why the wizard asks you to
install the certificate first.

<img src={require("../img/wizard-step1-trust.png").default} alt="Step 1 of the wizard: the device picker, the certificate download, and how to check the file against the box's own screen." width="520" />

1. Press **Get the certificate**. The file is `losos-ca.crt`.
2. Check the file against **the box's own screen**, which shows the
   certificate's fingerprint under the address. The wizard says where your
   device shows it: *Thumbprint* on the **Details** tab in Windows, *SHA-256*
   in Keychain Access on a Mac and in the certificate's details on a phone.
   On Linux, run
   `openssl x509 -in losos-ca.crt -noout -fingerprint -sha256`.
3. If the two match, add the file as a trusted certificate authority. The
   wizard names the buttons for your device. If they do not match, delete the
   file and stop: something else on your network answered for the box.

:::note[Why the screen, and not the page]
The page and the file both reach you over a connection that is not encrypted
yet. Anything on your network that could swap the file could also swap the
fingerprint on the page. It cannot change what the box's screen shows. Plug a
monitor in for this once if the box runs without one.
:::

Then restart the browser and reopen the page at `https://<name>.local` or
`https://<address>`. You can also skip this step and come back to it later.
If it goes wrong, see the
[certificate warning](../troubleshooting/certificate-warning) page.

## Step 2: One password for everything

Choose a **sign-in name** and set the **owner password**. The name is lower
case. It starts with a letter, then letters, digits, `.`, `_` or `-`, at most
32 characters. The password needs at least 12 characters with a lower-case
letter, an upper-case letter, a digit and a symbol such as `-` or `!`. The
wizard ticks each rule as you type. You become the box's first
administrator, and you sign in to the admin pages on LosOS Login, the box's
sign-in page at `https://<box>/auth/`, with this name and password. You sign in
to LosOS Cloud and LosOS Repos with the same password.

<img src={require("../img/wizard-step2-password.png").default} alt="Step 2 with a sign-in name and a password typed in: each of the four password rules is ticked as it is met." width="520" />

The step waits until LosOS Cloud has finished its own first start, which takes
a few minutes on a fresh box. Meanwhile the page shows "waiting for" and the
reason. It continues on its own.

<img src={require("../img/wizard-step2-waiting.png").default} alt="Step 2 while LosOS Cloud is still installing itself: the page says what it is waiting for and continues on its own." width="520" />

## Step 3: Keep the spare key

:::warning[The spare key is shown once]
The page shows the **spare admin key** once: 64
characters, with **Copy** and **Print** buttons. Print it or write it down and
keep it away from the box. It signs you in to the admin pages when LosOS Login
is not answering. The page cannot show it again. See
[Sign-in and the spare key](../manual/sign-in-and-spare-key).
:::

Under the key is **Your LosOS Cloud account**, the account you type in the
desktop and phone apps, with the password you just set.

<img src={require("../img/wizard-step3-spare-key.png").default} alt="Step 3: the spare admin key with Copy the key and Print, and your LosOS Cloud account under it." width="520" />

## Step 4: Add a passkey

A **passkey** signs you in on this device with your face, your fingerprint or
your screen lock. **Create passkey** makes one, and **Not now** leaves it. You
can add one later from the security settings. The phone and computer apps
keep using the password. Browsers make passkeys on encrypted pages only, so
on a page opened over plain http the step says that a passkey can wait.

<img src={require("../img/wizard-step4-passkey.png").default} alt="Step 4: Back, Not now and Create passkey." width="520" />

## Step 5: Nearly home

The wizard signs you in to LosOS Login with the name and password from
step 2, so you type nothing more. On a new box LosOS Login starts only once
the password is set, and the page waits for it with a note saying so. Then
your desktop appears behind the card, already signed in: the admin pages'
overview with your name in the top bar. **Let's go** enlarges it to the whole
window. From here on, see [The admin pages](../manual/admin-pages).

![Step 5: the signed-in desktop behind the card, which says "Welcome home" and "You are signed in as matus", with Back and Let's go.](../img/wizard-step5-desktop.png)

If you reload the page on this step, it asks for the password once more,
because it never stores it. LosOS Login signs people in over https only. On a
page opened over plain http, the card has a **Sign in** button that opens the
encrypted page, where you type your password. The browser may warn about the
certificate first. **Let's go** stays on the http page, signed in with the
spare key. A box without LosOS Login opens with the spare key too.

The first time, a short tour opens over the overview. Each step shows a
small moving picture of the page, with the sidebar entry where that feature is.
Every box has six steps: the overview, adding apps, storage,
lending the box at night, the nightly update and where to find the tour
again. The tour checks what else the box has and adds a step for each:
Office, LosOS Repos, lending memory to AI models, a name to be paid at,
chat and calls, Build with AI, profile pictures and adding people.
A box with none of these sees the six steps.
**Skip the tour** closes it, and that browser does not open it by
itself again. **Take the tour** under Settings, About, or in the menu under your
name, opens it again.

The people you add get a tour of their own the first time they sign in,
with nothing about running the box: a welcome, then a step for each of
Office, LosOS Repos, chat and calls, profile pictures and their own
password that this box has and they can open, and last, where to find
the tour again. It is kept per person, so one person skipping it does not
skip it for the next. Without JavaScript, **Take the tour** in the menu
under your name opens the same steps as a list of links.

![The tour's first step over the overview: a picture of the page with its greeting, recent files, quick message, open pull requests and what is assigned to you, "1 of 6", and Skip the tour and Next.](../img/tour-1.png)

![The tour's second step.](../img/tour-2.png)

![The tour's third step.](../img/tour-3.png)

