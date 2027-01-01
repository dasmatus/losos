---
title: The apps
sidebar_position: 4
slug: /manual/apps
---

# The apps

## LosOS Cloud

Your files, photos, calendars, contacts and boards, at
`https://<address>/cloud/`. Everyone who can sign in with LosOS Login
([Signing in](sign-in-and-spare-key)) gets their own. The LosOS app syncs
with it, and calendar apps reach it over CalDAV
and CardDAV. [LosOS Cloud](losos-cloud) has the details. On the Overview,
the **Files** and **Photos** tiles open it.

## LosOS Repos

Your repositories, at `http://<address>/git/<account>/<repository>.git`.
LosOS Repos is the box's own Git server. A person LosOS Login knows has an
account in it from their first visit, under the same name. A computer clones
and pushes with a token of its own, which git asks for as the password:
`losos repos setup` makes one ([The terminal client](terminal)). The box's own
configuration is the private repository `notshared/losos-config`
([Administration](../in-depth/administration)). Clone addresses use the address
you opened the box with. Turn it off in the **Store** pane if the box is not
for code.

## LosOS Sheets

A spreadsheet that is also a database, at `https://<address>/sheets`. An
`mdx` column renders with the box's sanitizer. Excel files import, and a
workbook is exported as a `.sheets` (tar.xz) file. [LosOS Sheets](sheets) has
the details.

## The Store pane \{#the-apps-pane}

**Store** in the sidebar opens onto your own apps, the apps that run on the
box, a few things you could add, and the settings of LosOS Cloud and LosOS
Repos. **Make an app** is at the top. Everything else has a page of its own
under Store in the sidebar:

- **Installed** lists all that came from the Store, where it went and when.
- **MCP / assistants** holds add-ons for the assistants.
- **System services**, **Automation**, **Files** and **Media** hold services
  the box can run. **System services** has all of them, grouped by what they
  are for.
- **Skills** and **Templates** hold instructions for the assistants and
  documents for LosOS Office.
- **Sharing** holds the skills and settings people on the box have shared.

To look for something across all of them, use the box's search
(`Ctrl` + `Shift` + `P`). The list of services is part of LosOS and is there
without the internet. The lists of add-ons and skills come from the internet
and the box keeps them. If one source does not answer, the page shows the
rest at once and names the one it could not read, with **Try again**.

![The Store: your apps, the apps on the box, more to add, and the pages under Store in the sidebar.](../img/apps.png)

## Add-ons and services

The Store has add-ons for the assistants (MCP servers) and, for an
administrator, services. Only entries the box can run
itself are listed: a package from npm, PyPI or crates.io, or an image. Each
one runs in a container of its own, by default as the `notshared` account, with no
extra privileges and one folder of its own.

The services are taken from the list at
[awesome-selfhosted.net](https://awesome-selfhosted.net), whose names and
descriptions are licensed under
[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). The Author
column links to the account on GitHub, or another forge, that has the source
code of the service. Each one was
started the way a box starts it, and only those whose page answered are
offered. A service is left out when a LosOS app does the same job, such as
file sync, chat, mail, Git hosting, notes, photos or office documents, and
when it needs a port that LosOS uses.

An add-on installed into one assistant is that assistant's tool. One
installed on the whole box is a tool of every assistant.

A service asks which account it runs as. **You** (`notshared`) is the
default and always there: its files are in your own encrypted folder.
**Mesh** (`shared`) is offered while the box shares its storage in a mesh,
and **Local gateways** (`kindashared`) while it shares with the gateways of
its own network; the service's files are then in that account's folder. A
side that is off cannot be chosen, and the box refuses it too. When a side
goes off later, its services stop and start again when it comes back.
A service runs on that account's own [Docker](../in-depth/docker.md).
A service with a web page gets a port from `losos.apps.ports` like an app,
and you open it from [Apps and services](#installed-apps).
Add-ons always run as `notshared`.

Add-ons come from the community, so they install and run only while the box
reaches an official edge directly. Behind a local edge gateway, or with no
edge at all, you can look through the list, but you cannot install from it, and
the assistants do not call the add-ons already installed. Services and skills
do not need the edge.

## Settings for everyone

At the end of the Store's first page, LosOS Cloud and LosOS Repos each have a
collapsible section with the settings that hold for every account in that app.

For LosOS Cloud: how many days the trash keeps a deleted file. An empty
field keeps it for 30 days.

For LosOS Repos: whether only signed-in accounts see anything, whether a new
repository starts private or public or like the account's last one, and
whether pushing to a repository that does not exist yet creates it.

![The Store with the settings for everyone in LosOS Cloud and LosOS Repos.](../img/apps-site-settings.png)

Press **Apply** to use them, like every other setting. The box sets them
again each time the app starts, so a change made inside an app does not
last. Each account's own settings stay in the app.

## Apps and services \{#installed-apps}

Every app on the box runs as a stack on the Docker of the account it belongs
to, and never as root. An update that does not work goes back to the version
before it by itself.
An app in the LosOS app format ([The app format](../in-depth/app-format))
runs as `notshared`, the owner's side of the disk.

- It gets no extra privileges and no access to the mesh.
- Its storage is folders under `/home/<user>/data/apps/<name>`. When at least
  three boxes share their storage, those folders are
  [kept on three boxes](../in-depth/docker-volumes.md#apps), encrypted by yours.
- It gets one port of its own from `losos.apps.ports`, 30000 to 30099 by
  default, and only your local network can reach it. The port opens as
  soon as the app runs and closes when it stops.

**Apps and services** on the Store's first page lists each app and each
service from the Store with its state and the account it runs as.

- The state is **Installing**, **Starting**, **Running**, **Not working** or
  **Stopped**, and the list follows it without a reload. Point at **Not
  working** to read why.
- **Open** goes to its page, on its own port of the address you are using.
  It is there while the app or the service runs and has a page.
- **Edit** opens its [Compose file](#edit-a-compose-file). Only an
  administrator can edit a service.
- The pin puts it under **Pinned** in the sidebar ([Pins](admin-pages#pins)).
- **Remove** takes it off the box. An app asks first. The data folder stays,
  so an install under the same name finds the data again. Only an
  administrator can remove a service.

The list is hidden while there is nothing in it. The **Installed** page and
the box's search show the same state and page.

### Edit a Compose file \{#edit-a-compose-file}

A Compose file says which image an app or a service runs, with which settings
and which folders. When one shows **Not working**, you can correct the file
yourself:

1. Press **Edit** in its row. The page shows why it does not work, and below
   it the file. A service from the Store that nobody has changed shows the
   file LosOS runs it from.
2. Change the file. The editor suggests keys as you type
   ([Help while you write code](../reference/code-editors.md)). Files the
   Compose file needs beside it are tabs of their own; **Add a file** makes
   one.
3. The box checks the text while you write. If it would not run it, the page
   says why and **Save and restart** is off.
4. Press **Save and restart**.

If a version you saved does not start, the one before it keeps running where
there was one. **Load the version that worked** then puts the last file that
ran back into the editor.

A service you changed keeps your file until you press **Use the Store's
version**. Its data stays either way.

To add an app of your own, press **Add from Compose** at the top of the
Store, give it a name and write its file in the
[LosOS app format](../in-depth/app-format).

:::warning[Passwords in the file]
The file of a service can hold passwords the box made for it. Only
administrators can open it.
:::

:::note[Apps from older boxes]
A box that once installed Helm charts lists them here too. They keep
running, and **Remove** takes them off; installing them again goes through
the store.
To turn installing off, set `losos.apps.enable` to false on the
**Advanced** pane.
:::

## Statistics

**Settings › Statistics** shows how often your installed apps were asked
for. You see the requests of the last hour, minute by minute, and how many
of them ended in an error. You also see how much the box sent and how long
the slowest answers took. Each app is listed with its port. The counts
start again when the box restarts.

![Settings › Statistics: the requests, server errors, data sent and open connections of the last hour, a bar for each minute, and the answers sorted by kind.](../img/statistics.png)

The **Statistics** widget puts the last hour on the Overview. Add it under
**Add a widget**, and click it to open the page.

## Your apps

Small apps of your own, a shopping list, a chore chart, a reading list,
that you describe and the AI on the box writes
([Build with AI](../in-depth/widget-builder)). They are under **Your
apps** on the Store page. **Make an app** opens the editor. Describe the app
on the **Build with AI** tab, or write its code on the **Code** tab. The
preview beside it is the real app, so you can use it before you save it.
It does not store what you enter; the saved app keeps its data on the box.
The **Code** tab suggests the components, their props and the readings as you
type, and marks mistakes
([Help while you write code](../reference/code-editors.md)).

Each saved app has its own page. An app is one React component built from
the LosOS components, which the box checks and compiles when you save. It
runs only in your browser, in a sandboxed frame with no access to the box
beyond its own data. **Change** opens it in the editor again, and
**Delete** removes it from the box with everything entered into it.

Each app also has a private repository of its own on LosOS Repos, named
after it (`app-chores` for an app called Chores), and every save is a
commit there. **Source** on the app's page opens it. Clone it, change
`app.jsx` and push. Within a minute the box checks the change the way it
checks a save, and the app runs it. If the change does not compile, the app
stays as it was, its page says why, and the box adds a commit that puts the
app back, so your next `git pull` shows that too. Files you add to the
repository stay there, and the app's data is not in it. The repository
stays on LosOS Repos when you delete the app; delete it there if you want it
gone. With LosOS Repos off, the box keeps the versions itself.

## Apps made for the box

Apps can also come as a Compose file in the
[LosOS app format](../in-depth/app-format), one you write or one a program
sends for you. They run as `notshared`, show in
**Apps and services**, and **Edit** opens their file
([Edit a Compose file](#edit-a-compose-file)).
