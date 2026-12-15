---
title: The apps
sidebar_position: 4
slug: /manual/apps
---

# The apps

## LosOS Cloud

Your files, photos, calendars, contacts and boards, at
`https://<address>/cloud/`. Everyone who can sign in with LosOS Login
([Signing in](sign-in-and-spare-key)) gets their own. The Nextcloud desktop
client and phone apps sync with it, and calendar apps reach it over CalDAV
and CardDAV. [LosOS Cloud](losos-cloud) has the details. On the Overview,
the **Files** and **Photos** tiles open it.

## LosOS Repos

Your repositories, at `http://<address>/git/<account>/<repository>.git`.
LosOS Repos is the box's own Git server. A person LosOS Login knows has an
account in it from their first visit, under the same name. A computer clones
and pushes with a token of its own, which git asks for as the password:
`losos repos setup` makes one ([The terminal client](terminal)). The box's own
configuration is the private repository `notshared/losos-config`
([Administration](../in-depth/administration)). Clone addresses follow the
address you reached the box by. Turn it off in the **Store** pane if the box is not for code.

## LosOS Sheets

A spreadsheet that is also a database, at `https://<address>/sheets`. The
grid and a read-only SQL view read the same workbook; an `mdx` column
renders with the box's sanitizer. Excel files import, and a workbook
travels as a `.sheets` (tar.xz) file. [LosOS Sheets](sheets) has the details.

## The Store pane \{#the-apps-pane}

For each app the pane shows whether it is on, and a link. Under them,
LosOS Cloud and LosOS Repos each have a fold of their own, closed until you
open it. Below that, **Find more** searches [Artifact Hub](https://artifacthub.io) for Helm charts. The box
fetches the results, so the search needs the internet. Every row names who
published the chart. Nobody on the LosOS side has checked any of them.

![The Apps pane with one installed app above Find more, and search results from Artifact Hub, each with who published it and an Install or Change button.](../img/apps-find-more.png)

## Add-ons and services

The Apps pane also lists add-ons for the assistants (MCP servers) and, for
an administrator, services from Docker Hub. Only entries the box can run
itself are listed: a package from npm, PyPI or crates.io, or an image. Each
one runs in a container of its own as the `notshared` account, with no
extra privileges and one folder of its own.

An add-on installed into one assistant is that assistant's tool. One
installed on the whole box is a tool of every assistant.

Add-ons come from the community, so they install and run only while the box
reaches an official edge directly. Behind a local edge gateway, or with no
edge at all, you can look through the list, but **Install** waits and the
assistants do not call the add-ons already installed. Services and skills do
not need the edge.

## Settings for everyone

In the LosOS Cloud and LosOS Repos folds, the Store pane has the settings that
hold for every account in each app.

For LosOS Cloud: how many days the trash keeps a deleted file. An empty
field keeps it for 30 days.

For LosOS Repos: whether only signed-in accounts see anything, whether a new
repository starts private or public or like the account's last one, and
whether pushing to a repository that does not exist yet creates it.

![The Apps pane with the settings for everyone in LosOS Cloud and LosOS Repos.](../img/apps-site-settings.png)

Press **Apply** to use them, like every other setting. The box sets them
again each time the app starts, so a change made inside an app does not
last. Each account's own settings stay in the app.

## Installing an app from the search

A row the box can fetch has an **Install** button. It opens a dialog in
two steps.

The first step reads the chart and shows three things.

- **Name on this box.** It starts as the chart's name. It also names the
  app's folder, so it cannot change later.
- **Run it as.** `notshared` or `shared`, the box's two users. A
  `notshared` app keeps its data on the owner's side of the disk, next to
  your files. A `shared` app keeps it on the side the box lends to the
  mesh. The dialog greys `shared` out while the box does not share its disk.
- **Properties.** Every setting in the chart's values file, with its
  default, folded by section. When the chart ships a schema, each setting
  also gets its description and its choices. **As text** shows the whole
  values file to edit instead. A property you change on the form wins over
  the same line in the text.

![The install dialog: the name, the choice between notshared and shared with shared greyed out, and the chart's properties folded by section.](../img/apps-install.png)

The second step asks once more. It says that the box will download and run
code the publisher wrote, as the user you chose, with no admin rights. The
box gets nothing until you press **Install** there.

What runs the app follows from the user. A `notshared` app runs on
rootless Podman, as `notshared` itself, and needs no cluster. A `shared`
app runs in the box's own cluster, because that is the side of the box the
mesh touches. Either way the box changes the chart to run the way LosOS
Git does.

- Every part of the app runs as the chosen user, never as root, with no
  extra privileges and no access to a cluster.
- The storage the chart asks for becomes folders under
  `/home/<user>/data/apps/<name>`.
- The app gets one port of its own from `losos.apps.ports`, 30000 to 30099
  by default, and only your local network can reach it. The port opens as
  soon as the app runs and closes when it stops.

:::note[Charts the box refuses]
The box refuses a chart that needs more than that and says why. Typical
reasons are admin rights, a port below 1024, a port another app already
uses, or a folder of the system. A `notshared` app's services reach each
other by name, on the box itself, so they have to listen on different
ports. A `shared` app built from several services that call each other by
name may not start, because the box's own cluster has no internal network.
A scheduled job (a CronJob) runs only as `shared`.
:::

**Installed apps**, above the search, lists each app with its state.
**Open** goes to the app's port on the address you are using. **Change**
opens the same dialog on the app's current properties. **Remove** asks
first, then takes the app off the box. Its data folder stays, so an install
under the same name finds the data again.

:::note[Running as shared needs a mesh]
A `notshared` app installs on any box. `shared` needs the box's own
cluster, which runs only while the box shares its disk with a mesh
([Where the apps run](../types/app-modes)).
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
It forgets what you enter; the saved app keeps its data on the box.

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
**Installed apps** with the line "made for this box", and have **Open**
and **Remove** but no **Change**, since they have no properties.
