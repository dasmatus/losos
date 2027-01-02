---
title: Repairs with OpenCode
sidebar_position: 3.3
slug: /manual/repairs
---

# Repairs with OpenCode

When an app or a Store service does not start, the box can try the Compose
file its project gives out. If that does not help, it can ask
[OpenCode](https://opencode.ai) what is wrong with the settings, change them
and try again. OpenCode is a program that asks a language model. It has no
other job on LosOS.

This is **off** until an administrator turns it on, for one reason: the model
does not run on your box. OpenCode hosts it, so something about the broken
service leaves the box. The next sections say what does and what never does.

## Turning it on

Repairs need two switches in **Settings → AI**:

1. **Turn off all AI** has to be off. While it is on, OpenCode never runs and
   the Store has no Repair button.
2. **Repair broken services with OpenCode** has to be on.

With **Start repairs by itself**, the box repairs a service as soon as it does
not work. Without it, the box waits until you press **Repair** beside the
service in the Store.

```sh
losos options set ai.disable false
losos options set repair.enable true
losos options set repair.automatic false   # only when I press Repair
```

A company's edge gateway cannot turn repairs on for a box. Only the box's own
administrators can.

## The project's own file comes first

Most projects publish a Compose file. Before any model is asked, the box
looks for it in the image's description on Docker Hub, then in the project's
repository on GitHub. Both learn the name of the image and nothing else.

The box never runs such a file as it is. It reads the whole file first and
leaves it alone if anything in it would get around the box's protections:
more rights, a device, the host's processes or folders, Docker's socket, a
command that reaches for the host, or a setting of Compose the box does not
know. A file that needs other files beside it is left alone too.

From a file that passes, the box takes how the program is set up. It keeps
your passwords, addresses, data and version, makes new passwords where the
file has example ones, and leaves out settings that turn signing in off. The
result goes through the same check as a file you write in the editor.

If the service then works, it runs from that file, and the **Repairs** list
links to the page it is from. If not, the old settings come back and OpenCode
is asked next. This looking asks no model, so the limits below do not hold it
back. It happens once a day for the same settings.

## Private images are never sent

Before any of this, the box looks at every image the service uses. It
asks the image's registry for it with no account, as a stranger would. Only
when the registry is one of the public ones below **and** it answers a
stranger does the repair go on:

Docker Hub, GitHub, Quay, GitLab, Microsoft, Amazon's public gallery, Google,
Kubernetes, LinuxServer.io and Codeberg.

An image from any other registry, one that needs an account, one built on the
box, and one the registry gave no clear answer about all count as private.
The project's file is then not looked for, and OpenCode is not started and
hears nothing about the service, not even its name. No switch changes that.

## What OpenCode gets

- The service's settings: images, variables, commands, ports and the folders
  inside the container.
- The error lines of its log.

The box takes out passwords, keys, addresses, host names, mail addresses and
the names you chose, and puts placeholders there. The values of variables
that look private are not sent, only that they are set. If you graded the
service's log for LosOS Tag as anything but public, the log stays on the box.

The free models are run by several companies. OpenCode's
[list](https://opencode.ai/docs/zen) says which of them keep what they are
asked or train on it. The box asks the ones that do neither first. When those
are at their limit, it goes on to the others.

## What it may change

OpenCode has no access to the box. It runs in a container of its own that
has nothing of the box in it, and it can only search and read the web. It
suggests changes, and the box makes them, if they are allowed:

- a variable, the command, the health check and the port of the page;
- for an app, the version of an image when the app has no data folder yet,
  and where a data folder is inside the container.

It may not turn off signing in or encryption, give the service more rights,
or send it to an address that was not there before. When a password is
missing, the box makes one itself, and OpenCode never sees it.

The box then starts the service with the new settings and watches it for two
minutes. If it still does not work, the old settings come back.

## Limits

A service gets three attempts a day, and the box asks OpenCode at most 20
times a day. The free models have limits of their own. When one refuses or
does not answer, the box asks the next. When all of them refuse, it waits as
long as they say, and the Store shows until when.

## Repairing it yourself

The **Repairs** list in the Store says how each attempt ended, why the service
did not start, and what was changed. When the box could not or may not repair
a service, the reason often says what to change by hand.

**Edit** beside the service, and below an attempt that did not help, opens
its [Compose file](apps#edit-a-compose-file). When you save an app's file
while a repair is running, your version stays and the box does not put the
old one back. The box does not repair a Store service that runs from its own
file, whether you wrote it or a repair took it from the project. The editor
can go back to the Store's settings.
