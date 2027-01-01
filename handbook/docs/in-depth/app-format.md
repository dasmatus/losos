---
title: App format
sidebar_position: 4.8
mdx:
  format: md
---

# App format

![The Store: your apps, the apps on the box, and the pages under Store in the sidebar.](../img/apps.png)

An app for a LosOS box is one Compose file and the files beside it. The box
runs it as a stack on `notshared`'s own [Docker](docker.md), one Swarm service
per service of the file, and needs no other box for it. The same format is
used for apps from two sources:

- apps an owner, or a program working for them, sends to the box,
- the box's own apps, declared in Nix with `losos.apps.builtin`.

The box no longer installs Helm charts. A chart an older box installed
keeps running until it is removed.

[Your own editor](../reference/code-editors.md#in-your-own-editor) can suggest
the keys below while you write the file.

## The file

```yaml
x-losos:
  port: 8080            # the port the app's page listens on
services:
  web:
    image: docker.io/library/nginx:1.27-alpine
    command: ["nginx", "-g", "daemon off;", "-c", "/site/nginx.conf"]
    volumes:
      - ./site:/site:ro       # a folder the app ships
      - data:/var/lib/board   # the app's data
  db:
    image: docker.io/library/postgres:17
    environment:
      PGPORT: "5433"
    volumes:
      - db:/var/lib/postgresql/data
volumes:
  data: {}
  db: {}
```

`x-losos` is the box's own block:

| Key | Meaning |
|---|---|
| `port` | The port the app's page listens on. The **Open** link and the LAN forward go there. Without it the box picks a port named in `ports` or `expose`, preferring a service called `web` or `ui`. |
| `images` | Image archives in the Nix store, loaded before the app starts. For apps built with Nix; an app from elsewhere pulls its images from a registry. |

## What the box does to it

Every service runs:

- on the box's own network (`network_mode: host`), so `ports` and `expose`
  only tell the box where the app listens;
- as uid 1000 inside the container and as one of `docker-notshared`'s own
  sub-ids outside it, never as `notshared` itself. `notshared` can open
  the app's data folder and read every file the app does not keep private;
- with no capabilities and `no-new-privileges`;
- restarted unless it was stopped, unless the file says otherwise;
- with its labels as written, except those under `traefik.` or `losos.`,
  which are dropped.

Traefik on the box opens the app on its LAN port from a route file the box
writes, and lets only the local network in.

Services do not wait for each other: Swarm starts them all at once and
starts one again when it ends, so `depends_on` has no effect. `restart: "no"`
is for a service that runs once and ends.

Services find each other by name: each service name resolves to `127.0.0.1`.
Because they share one network, they must listen on different ports, all from
1024 up, and none of the ports the box keeps for itself (its web server, its
admin API on 8082, LosOS Repos's 3000, PostgreSQL's 5432, Redis's 6379, the
cluster's ports, the forward range 30000 to 30099).

Volumes:

| In the file | On the box |
|---|---|
| `name:/path`, with `name` under `volumes:` | `/home/notshared/data/apps/<app>/<name>`, kept when the app is removed |
| `./path:/path` | a file or folder the app ships, read-only |
| `/path` alone | an anonymous volume in Docker's store, deleted with the container |
| `type: tmpfs` | memory |

With three or more boxes that share their storage, all of an app's named
volumes are [kept on three of them](docker-volumes.md#apps), with nothing to
write in the file. `driver: losos` is accepted and changes nothing. The box
chooses the size and the number of copies.

`secrets:` and `configs:` with a `file:` the app ships become Swarm secrets
and configs. A service reads them at `/run/secrets/<name>` and `/<name>`. A
secret is encrypted in Swarm's own store and is never stored on the disk as a
file of the container. It may be 500 KB, a config 1000 KB, and neither may be
empty. `env_file` must name a file the app ships.

The box refuses, with a sentence naming the service and the key:
`privileged`, `cap_add`, `devices`, `pid` or `ipc`, any `network_mode` but
`host`, `build` (apps are not built on the box), `extends`,
`volumes_from`, `sysctls`, a path outside the app (`/etc`, `../`), a named
volume with a driver other than `losos` or `local`, with `driver_opts` or
marked `external`, a port below 1024 or one the box keeps, and a port another
app uses.

Before any of that, the box reads every key and value of the file, at any
depth, and refuses one that names something that gives access to a container
engine: a Docker, Podman or containerd socket (`docker.sock`, `/run/podman`,
`/run/containerd`), the daemon ports 2375 and 2376, or `DOCKER_HOST`,
`CONTAINER_HOST` or `PODMAN_HOST`. A container that can reach one can start
another with the whole box mounted, so no app may, not even in a label or a
command.

It also refuses text that could be read as more than its own value in the
lists the box reads a stack from: a line break or other control character
anywhere but in a `command` word, an `entrypoint` word after the first or an
`environment` value, an `image` that is not an image reference, a `platform`
that is not `os/arch`, and a `depends_on` that names no service of the app. A
script over several lines in `command` is fine.

## Health checks and updates

A service with a `healthcheck` counts as running only once its check passes.
Without one, the image's own check is used, and without that the container
only has to keep running. The app is `running` when every service is, and when
something answers on its port.

A new version of an app replaces only the services that changed. Secrets,
configs and shipped files are named by what they hold, so a changed password
also replaces the services that read it, and no other.

| The service | How it is replaced |
|---|---|
| has no port and keeps no data | The new copy starts first, and the old one stops once the new one works. |
| listens on a port or keeps data | The old copy stops first. On the box's own network the two could not listen on one port, and must not write one folder. |

If the new version does not start, or its check fails, the box goes back to
the version before it by itself: files, secrets and settings included. The
app is then `failed` with that reason, while the old version runs on.

An update uses the image the box already has. With `pull_policy: always` it is
fetched again first, for a tag such as `latest` that later names a newer
image. Going back always starts the image that ran before, even when its tag
now names another one.

## Installing one

Send the file and the files beside it to [the box's API](../reference/api.md)
with the mutation `appInstallCompose`. The first block is the query, the second
its `variables`:

```graphql
mutation Install($input: ComposeAppInput!) {
  appInstallCompose(input: $input) { release phase }
}
```

```json
{
  "input": {
    "release": "board",
    "title": "Board",
    "compose": "x-losos:\n  port: 8080\nservices: ...",
    "files": { "site/nginx.conf": "...", "site/index.html": "..." }
  }
}
```

`release` names the app and its data folder: a lower-case letter, then up to
39 lower-case letters, digits or dashes. The files are text, at most 500 of
them and 4 MiB together. The answer is the app's record with
`phase: "installing"`; the query `appsList` shows it `running` or `failed`, with
the reason. Sending the same name again replaces the app and keeps its data
and its port.

The app gets a port from `losos.apps.ports`, reachable from the local
network only. **Remove** on the **Store** pane, or the mutation `appRemove`,
stops it and closes the port. The data folder stays.

## The box's own apps

A module ships one of the box's apps like this:

```nix
losos.apps.builtin.board = {
  compose = {
    "x-losos" = {
      port = 8091;
      images = [ boardImage ]; # a pkgs.dockerTools image
    };
    services.web = {
      image = "localhost/board:1";
      volumes = [ "data:/var/lib/board" ];
    };
    volumes.data = { };
  };
  files = ./board-files; # or null
  path = "/board/";
};
```

At every boot `losos-builtin-board.service` prepares it like an installed app
and starts it. With `path`, the box's nginx serves it there, with the prefix
stripped, to the LAN only unless `lanOnly = false`; `locationConfig` adds
nginx lines to that location. Its name cannot be taken by an installed app,
and the **Store** pane cannot remove it.

:::caution[Who sends a request]
An app on the host network listens on a port every process on the box can
reach, the other apps included. It must not take a header nginx sets, such
as who is signed in, as proof. A service that needs that runs on a Unix
socket only nginx can open, outside this format.
:::

## Where it is stored

| What | Where |
|---|---|
| The app's record and the files as sent | `/var/lib/losos/apps/<app>/` (root only) |
| The apps repo: each app's Compose file and files, one commit per install, update and removal | `/var/lib/losos-podman/notshared/apps/<app>/` (a Git repository of `notshared`'s own) |
| The stack that runs now, root's copy | `/var/lib/losos-stacks/held/app-<app>/current/stack.json` |
| The files its services mount, one folder per version | `/var/lib/losos-stacks/notshared/<app>/` |
| Images, secrets and configs | `/var/lib/losos-docker/notshared` |
| The app's data | `/home/notshared/data/apps/<app>/` |
| The unit that runs it | `losos-docker-notshared.service`: Docker starts its stacks again by itself |
| The job log of the last install | `/var/lib/losos/apps/<app>/job.log` |

An app from a box that still ran apps on Podman is moved over once, at the
first start of the new version, with its data and its port.

The rules are `backend/apps-core/src/compose/`; the units are `modules/apps/`;
`losos-stack` in `modules/stacks.nix` sends a stack to Docker and checks that
it runs. `nix/tests/apps.nix` boots a box and runs one app of each kind on it,
and `nix/tests/apps-update.nix` updates one, breaks one and changes a
password.

The apps repo is apart from the box's configuration in `/etc/nixos`, and
`notshared` owns it, so the history of what the owner ran is in the owner's
account and not in the box's configuration. A chart is kept there as the
Compose file the box made of it. The box's own apps are not in it: they are
part of the configuration. An app's files can contain its passwords, so nobody
but `notshared` (and root) can read the repo.
