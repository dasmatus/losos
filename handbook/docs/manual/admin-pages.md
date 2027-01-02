---
title: The admin pages
sidebar_position: 1
---

# The admin pages

The admin pages are the box's own web page at `http://<address>/`. The box
serves them to your local network only, even when an edge publishes the box.
Every tab asks you to sign in with your own name and password on LosOS
Login, the box's sign-in page at `https://<address>/auth/`, before it shows
anything you can change.

## The sections

The sidebar on the left holds every place on this page, with the things you
pinned under them. Collapsed, it shows only the icons. On a phone a bar along
the bottom of the screen replaces the sidebar, within reach of your thumb: the
first four places this person may open, then **More**, which brings the whole
sidebar up from the bottom. Flick it down to close it. Chat and Mail come
before the box's own places in that order, so a box that runs them puts them
in the bar ahead of Store and Storage.

Which entries you see depends on the box and on your account: an app that is
not running has no entry, and a person who may not open a pane does not see
it. A folded entry opens by itself when the page is on one of its entries.

![The Overview: the sidebar on the left, the box's name and whether it is answering, the app tiles, the storage card and the board.](../img/overview.png)

| Section       | What is there                                                                                                                   |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| **Overview**  | A greeting, your recent files, a quick message, your repositories with pull requests open, the issues assigned to you, and your widgets. |
| **Store**     | The apps on this box with their settings, the store, and the apps installed from it.                                            |
| **Documents** | On a box that edits a folder of documents, those documents in LosOS Office.                                                     |
| **Cloud**     | LosOS Cloud, while it runs: files with Notes, Recent, Favorites, Shared with you, Photos, Trash and Devices folded under it.       |
| **Storage**   | How full the disk is, what uses the space, and the reserve to claim. On a box in the mesh that is paired with others, administrators also see their **Combined storage**. |
| **Mesh**      | Joining other boxes, the boxes this one is paired with (**Hive**), the hours in which this one may lend what it does not use, **Market** with disk sharing, and **Machines**.                     |
| **Diagrams**  | LosOS Diagrams: diagrams, plans and boards as cards on a canvas with no fixed size, edited together.                                        |
| **Wiki**      | LosOS Wiki, every wiki on this box.                                                                                              |
| **Chat**      | LosOS Chat, while chat runs on the box.                                                                                          |
| **Mail**      | LosOS Mail, while the box shares its storage.                                                                                    |
| **Contacts**  | LosOS Contacts, while LosOS Cloud runs.                                                                                          |
| **Calendar**  | LosOS Calendar, while LosOS Cloud runs.                                                                                          |
| **Mesh CI**   | Workflows on this box, while Mesh CI runs.                                                                                       |
| **Settings**  | The panes listed below, folded under one entry. Storage, Mesh and Store have their own entries in the sidebar, not under this one.       |

**Settings** holds these panes, in this order: Network, Look, Hardware,
Statistics, Security, Your account, Users, Moderation, Access tokens,
Credentials, Problems, LosOS Tag, AI, Advanced, History, Logs, Backup, About and
Reset. Which of them you see depends on your sections; an administrator sees
all of them, and Your account, Users and Moderation need a box that signs
people in itself.

<img src={require("../img/overview-phone.png").default} alt="The Overview on a phone: Overview, Apps, Storage and Mesh in a bar along the bottom, everything else under More." width="260" /> <img src={require("../img/overview-phone-sheet.png").default} alt="The same phone with More pressed: every section in a sheet that rises from the bottom." width="260" />

## Search

The magnifier at the top of the sidebar opens one list that finds pages,
conversations, apps, files, notes, repositories and issues, and does things: a
new event, a backup, a call. Ctrl+Shift+P on any admin page opens it too
(Cmd+Shift+P on a Mac), as does Ctrl+K (Cmd+K on a Mac), and so does typing a
colon anywhere outside a text field. It finds:

- the sections and settings panes, by name or by a word such as "gpu" or
  "hostname", in the language on screen or in English
- your conversations in LosOS Chat, by name, and people to write to;
  the names stay in this browser until you sign out, and messages are not
  searched
- the apps in LosOS Cloud, and LosOS Repos
- files and folders in LosOS Cloud, by name
- [notes](notes-and-knowledge-bases#find-a-note), by name and by the words
  in them, and their tags after a `#`
- LosOS Sheets and your workbooks, by name
- repositories in LosOS Repos
- issues in LosOS Repos, by their words or their key such as `BT-12`; with
  nothing typed, the open issues given to you
- text inside files, once you type three letters: in your LosOS Cloud files,
  and on the main branch of every repository in LosOS Repos
- your pins
- [what you can do](#actions-in-the-search), on this page or in another app

The arrow keys move through the list, Enter opens the highlighted entry and
Escape closes the list. Files and repositories open in their own app, and
Ctrl+Enter or Cmd+Enter opens one in a new tab.

### Actions in the search

- The buttons and switches of the page you are on come first, or the open
  app's own list: every tool of LosOS Office, the File menu of LosOS Diagrams,
  the status and priority of an open issue.
- What an app can start is offered on every page. Pick "New event" while you
  are in Storage, and the box opens Calendar with the new event ready to fill
  in. The same goes for a new document, note, folder, contact, issue,
  repository or diagram, an email, a chat, a room, a backup, a disk, a person or
  an access token.
- "Call" or "Video call" with a person's name rings them in LosOS Chat.
- The light or dark theme, the language, the tour, this handbook and signing
  out are there too.

Type `>` first to see actions alone. You are only offered what this box runs
and you may use. An action from the list does what its button does, so one
that asks before it deletes still asks. Enter never picks a switch or a red
button by itself: move to it with the arrow keys, or click it.

:::note[File search needs the box's app password]
File search uses an app password the box gets from LosOS Cloud when the
owner's password is set, which the wizard does. Without it, the list says so
in place of the files; see [How the box lists your files](#pins) below.
:::

To search inside your LosOS Cloud files, the box keeps an index of their
text. It checks for new and changed files every two minutes and reads only
those. It reads plain text and code, Markdown, CSV, JSON and HTML,
OpenDocument files, Word, Excel and PowerPoint files in their current
formats (.docx, .xlsx, .pptx), and PDFs. Pictures, audio, video and archives
are skipped, and only the first megabyte of text in each file is kept.
Right after the first start the list says the box is still reading your
files. The index stays on the box, a factory erase deletes it, and
`losos.search.enable` on the Advanced pane turns it off. LosOS Repos needs no index. Each search reads the repositories
directly.

## The right-click menu

Right-click on the admin pages, in LosOS Cloud, Mail or Contacts, and a
menu lists what you can do with the thing under the pointer. On a touch
screen, press and hold. From the keyboard, Shift+F10 or the Menu key opens
it for whatever has the focus, and the arrow keys move through it.

- **Empty space**: Back, Forward, Reload, the search, the light or dark
  theme, and this handbook.
- **Picked text**: Copy, and a search for the words.
- **A link**: open it in a new tab, or copy its address.
- **An app tile or a pin**: open it in a new tab, pin it or unpin it.
- **A file or folder in LosOS Cloud**: open, download, rename, move, copy,
  earlier versions, star, share, copy its link, delete. With several files ticked,
  the menu works on all of them. The space around the list offers a new
  folder and uploads, and a file in the trash offers restore or delete for
  good.
- **A message in Mail**: open, reply, reply all, forward, mark as read or
  unread, flag, archive, move to another folder, delete.
- **A person in Contacts**: mail, chat, call or video, edit, export as
  `.vcf`, delete. Someone listed under **On this box** offers **Add to
  contacts** instead of the last three.

![The menu on empty space of the Overview, with Appearance open on Light, Dark and the browser's choice.](../img/context-menu-page.png)

![The menu of a file in LosOS Cloud: Open, Download, Rename with F2, Move, Copy, Versions, Add to favorites, Share, Copy link, Make an issue and Delete with Del.](../img/context-menu-file.png)

The keys shown beside an item work without the menu too. In LosOS Cloud,
F2 renames the ticked file and Delete moves it to the trash (Cmd+Backspace
on a Mac). Text fields keep the browser's own menu, for spelling and paste.
The menu lists only what this box can do. It leaves out an item for a
feature the box does not have, rather than greying it.

## The bar over a selection

Select words in a LosOS Office Markdown document or presentation, or in a
note, and a small bar comes up above them once you let go of the mouse.
Pick cards or arrows in Diagrams and it comes up above those. It offers
what you would most likely do next, so you do not have to look for it in
the toolbar.

- **Text you can edit** (LosOS Office, and Notes in **Edit**): **Ask AI**,
  bold, italic, strikethrough, highlight and code, a link to a web page, a
  link to another note, a mention of a person or a file, and Copy. A
  pressed button shows the mark is already there; press it again to take
  it off. A link asks for its address in the bar itself, and a link to a
  note or a mention offers names as you type.
- **A note you are reading**: **Ask AI**, Copy, and a copy of the link to
  the section the words are in.
- **Cards and arrows in Diagrams**: **Ask AI** when the cards have text, a
  colour, editing the text of one card, an arrow between two cards,
  grouping, duplicating and deleting. Each one does the same as the
  canvas's own keys and panels, so one undo takes it back. Ask AI reads the
  text of the cards, the names of the groups, what stands in a picked group
  and the arrows between the cards.

With Mail or Chat on the box, the bar over text also sends the words by
mail or in a chat. **Ask AI** shows only while the box's AI is turned on
(the master switch on [Settings → AI](./ai.md) is off, and the matching
feature is on);
on text you can edit, **Replace selection** puts the answer in place of the
words.

From the keyboard, Alt+F10 moves into the bar, the arrow keys move along
it, and Enter or Space presses a button. Escape goes back to the text or
the diagram and hides the bar until you select something else. Typing over
the selection hides it too.

## Pins

Pin the apps, files, repositories and issues you open most, and they are
listed under **Pinned** in the sidebar. A pin opens in its own app: a file or
folder in LosOS Cloud, a repository on LosOS Repos, an issue or a project in
LosOS Repos's [issues](./issues.md), an app on the Overview, or an app you
installed from the search on its own port. The box keeps the list, so every
browser you sign in from shows the same pins.

- On the Overview, point at an app tile and click the pin at its corner. A
  pinned tile keeps the pin, in colour.
- On the Store page, the pin is beside each app and service on the box.
  Such a pin opens its page. While it does not run, the pin has a dot, says
  the state when you point at it, and leads to the Store.
- The pencil beside **Pinned** opens the full list. There you move a pin up or
  down, unpin it, and pin from four tabs: **Apps**, **Files**, which lists the
  folders of LosOS Cloud, **Repositories**, and **Issues**, which finds an
  issue by its words or its key.
- On an issue or a project in LosOS Repos, the pin at the top pins it. An
  issue shows its title in the sidebar.
- Point at a pin in the sidebar and click the crossed-out pin to unpin it.
  The [search](#search) finds pins too.
- Right-click a file, folder, repository or issue in the search, an issue
  in a list or on a board of LosOS Repos, an app tile on
  the Overview, or a pin in the sidebar, and choose **Pin to sidebar** or
  **Unpin from sidebar**. On a touch screen, press and hold instead.

![The Overview with six pins under Pinned in the sidebar, and the pinned Calendar and Notes tiles marked.](../img/pins-overview.png)

![The pins list with its Files tab open on the Documents folder of LosOS Cloud.](../img/pins-dialog.png)

:::note[How the box lists your files]
The box lists your files with an app password it asks LosOS Cloud for when
the owner's password is set, which the wizard does. The app password shows
up in LosOS Cloud's security settings as "LosOS admin page". Revoking it
there stops the listing, and file search, until the owner's password is set
again, through the spare-key route in
[Forgot the password](../troubleshooting/forgot-password#you-have-the-spare-admin-key). The sidebar holds 24 pins.
:::

## The tour

The first time you reach these pages after setup, a short tour opens over
the Overview: six steps on every box, and one more for each feature this
box has ([The first run](../start/first-run) lists them). Someone you added
gets a shorter tour of their own the first time they sign in, with only
what they can use. **Take the tour** under Settings, About, or in the menu
under your name, opens it again. With "reduce motion" set in your system,
each step shows a still picture instead of a moving one.

## The mesh banner

Some features run only on a box that shares its storage and has joined a
mesh. Until both are true, a banner over every page says that some features
may not be available, with a link to **Mesh** to join one, or to **Market**
to share the disk. **Dismiss** hides it in that browser. It goes away by
itself once the box has joined, and comes back if the box leaves the mesh.

## Notifications

Short status messages appear at the top right: a change being applied, a
change that was applied, a widget added. A question that needs your answer,
such as resetting the box or using the reserve, opens a dialog instead. The
safe choice comes first.

The bell at the bottom of the sidebar keeps what you may need later: errors,
messages, missed calls and reminders, the end of an Apply, and changes to who
can sign in, such as a device you signed out. Your own small changes, such as
a saved profile, only show for a moment. What you can do about a notification
is an icon on it, both at the top right and under the bell: reply, call, open,
or the handbook page for an error. Rest the pointer on an icon for its name.
On a shared computer, each person sees only their own.

![A settings pane with a change not applied yet: the apply bar at the bottom with Discard and Apply.](../img/settings-apply-bar.png)

## A game while you wait

Some things take minutes: applying a change, LosOS Cloud setting itself up on
the first start, LosOS Login starting, an app being installed. While one of
them runs, **Play while you wait** beside its progress opens a small game
under it, one of five picked at random: Upstream, Eel, Merge, Bricks and
Pairs. The progress stays on screen above the game. Nothing starts until you
press a key or tap, there is no sound, and the game pauses when you switch to
another tab. When the wait is over the game stops and says so, and **Close
game** removes it. With "reduce motion" set in your system only Merge and
Pairs come up, since nothing in them moves between turns. This browser keeps
your best score for each game.

## Theme and language

Your menu at the top right, under your name, has **Appearance** ("match the
browser", light or dark) and **Language** (the browser's, English, Slovak or
German). It is the same menu on every page of the box: the admin pages, LosOS
Cloud, Office, Mail, Chat and LosOS Repos. A page you have not signed in to
has both in the menu of one button in its bar. This browser stores both.

![The Overview in German and in the dark theme.](../img/overview-de-dark.png)

## Sign out

**Sign out** ends your sign-in on LosOS Login too, so the next visit asks for
your name and password again. If you opened the pages with the spare key, it
deletes the key from this tab instead, and closing the tab does the same. See
[Sign-in and the spare key](sign-in-and-spare-key).

## What the admin pages cannot do

There is no file browser and no terminal. Your files are in LosOS Cloud; the
**Files** tab of the pins list shows folders only so you can pin from them.
The box has no shell, so neither do the pages. The box reports on itself
through the Overview and the Storage, Logs, Problems and About panes. When
those are not enough, [When something goes wrong](../troubleshooting) says
what else there is.
