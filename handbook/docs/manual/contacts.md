---
title: Contacts
sidebar_position: 4.8
slug: /manual/contacts
---

# Contacts

![LosOS Contacts with Eva open: Your contacts and On this box, the book by letter, and Eva's card with Mail, Chat, Call and Video above her address, phone, chat address and mesh address.](../img/contacts.png)

LosOS Contacts is an address book for each person on the box. **Contacts**
in the sidebar opens it at `/contacts`. Your book is yours alone. Other
people on the box, administrators included, cannot read it through the
admin pages or through LosOS Cloud.

## When Contacts is there

Contacts keeps your contacts in [LosOS Cloud](losos-cloud), so it is there
on every box that runs LosOS Cloud, whether or not the box shares its
storage. [Chat](chat) runs on every box that has not switched it off;
[Mail](mail) runs only while the box shares with a mesh it has joined. Without
them, a person's page has no **Mail**, **Chat**, **Call** or **Video** button,
and the book itself stays as it is.

The spare key opens the admin pages but has no address book, so Contacts
asks you to sign in with your own account.

## Where the book is kept

Your contacts are the address books of your LosOS Cloud account, one vCard
per contact. Contacts lists the people in every address book you have,
including one a phone or Thunderbird made. A contact you add here goes into
your first book, **Contacts**. When you edit a contact, Contacts changes the
fields it shows and keeps the rest of the card as your phone wrote it, such
as groups, ringtones and related names. Photos stay in the card, and the
page shows them as a small square picture.

## The book

- **Your contacts** lists the people you added or imported, by name, with
  the first letter as a heading. **Search** matches names, nicknames,
  organisations, email addresses, phone numbers, chat addresses and tags, with
  or without accents.
- **On this box** lists everyone else with an account on the box, so you
  can reach them without adding them first. **Add to contacts** copies one
  into your book.
- Click a person to open their page: their email addresses, phone numbers,
  chat address, mesh address, postal addresses, birthday, websites and
  notes. Each line has a **Copy** button.
- Phone numbers are all written the same way, such as `+421 905 123 456`,
  however they were saved or imported. For a number without a country code, a
  small classifier in your browser reads the contact's name: when the name
  looks Slovak, the number is shown with +421. In Slovakia, going by the
  page's language or the browser's time zone, only a name that is clearly
  foreign keeps its number as it was typed. Short numbers such as 112 stay as
  they are, and the saved card changes only when you edit the number.
- Right-click a person in the list for the same actions without opening
  the page; see [the right-click menu](admin-pages#the-right-click-menu).

## Reaching someone

A person's page has a button for each way to reach them:

- **Mail** opens a new message to their first address. It is there when
  the box runs [Mail](mail) and the contact has an email address.
- **Chat** opens your direct conversation with them, or starts one.
- **Call** and **Video** open that conversation and start a
  [call](calls).

Chat, Call and Video are there when the box runs Chat, and need the contact's chat address, such as
`@eva:mattbox.local`. Everyone on this box has one; for a contact, put it in
**Chat (Matrix ID)**.

The other apps use the book too. Mail's **To** and **Cc** fields and Chat's
**Message someone** suggest your contacts as you type, beside the people on
the box. Someone who is on the box and also in your book shows up once, as
your contact.

## From a name or a picture \{#from-a-name}

Click someone's name or picture in Chat, Mail, Calendar, LosOS Repos,
Moderation or Users, and their card opens where you are. It starts with a
small version of their profile and then shows what you have in common:

- **Chat** lists your direct messages and the rooms you are both in.
- **Mail** lists the newest messages between you. Mail in the bin or in junk is
  not shown.
- **Forum** lists what they wrote on the forum and on their blog.

The card shows only what you can already open yourself. An app that is not
running on the box, or that has nothing from the two of you, is left out.

**Add to contacts** puts them in your book with one click, with their picture,
email address and chat address. When they are in it already, the button
opens their page instead.

## A profile page of your own \{#profile-page}

Everyone on the box has a profile page. To open yours, click your name at the
bottom of the sidebar and choose **Your profile**. **Arrange your page** in
**Settings > Your account** opens it ready to edit. For anyone else, use
**See the whole profile** on their card.

On your page, **Arrange your page** turns on the editing:

- **Accolades** are things you are proud of, serious or silly. **Add** asks for
  an emoji, what it is for, and the story if there is one. The first three
  also show on the card your name opens, so move your favourites up.
- **In a few words** is a box for anything else, under a title you choose.
- **Forum** and **Repositories** are filled in automatically with what you
  wrote and with your repositories in LosOS Repos. People see only the
  repositories they may open.

The arrows move a part up or down, and the crossed-out eye hides it. Hidden
parts are listed at the end of the page until you add them back. Everyone
signed in to the box can see your page; use **Report** on someone else's page
if what they wrote is not all right.

## Adding and editing

**New contact** opens the editor. Only the name is required. **More fields**
adds a nickname, a job title, postal addresses, websites, a birthday, a mesh
address (`name@box`, for sharing files with someone on another box) and a
note. Each email address and phone number can be marked as home, work,
mobile and so on. **Add a photo** takes a picture from your computer.

## Tags \{#tags}

A tag is a word of your own for someone, like **Family**, **Work** or
**Neighbour**. In the editor, **More fields** has a **Tags** field: type a
word and press **Add** or Enter, and take it off again with the × on its chip.
A person's page shows their tags under their name, and search finds them too.

You can make a tag without leaving [Chat](chat): in **Message someone**, the
tag button beside a person opens the same dialog. If they are not in your
book yet, saving the first tag adds them with it.

Tags are stored as the vCard's `CATEGORIES`, so they sync to your phone with
the rest of the card. They stay private to your account.

## Importing and exporting

**Import** takes a `.vcf` file from your phone or from another address book:
vCard 4.0, 3.0 or 2.1, with one contact or many. Photos inside the file are
imported too. The import updates a contact that is already in your book rather
than adding it twice. The file's own identifier decides when it has one,
otherwise the name together with the first email address or phone number.

**Export** downloads your whole book as one `.vcf` file, in vCard 3.0 (which
every phone reads) or 4.0. A person's page and the right-click menu also
export one contact on its own.

## On your phone and computer

Phones and desktop address books sync with the same address books over
CardDAV. Set them up as in
[Calendars and contacts](losos-cloud#calendars-and-contacts). A contact you
add on the phone shows up in Contacts, and one you change in Contacts
reaches the phone on its next sync. Import and export are still there for a
one-off move from somewhere else.
