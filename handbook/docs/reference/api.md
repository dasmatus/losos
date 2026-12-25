---
title: The box's API
sidebar_position: 1.5
slug: /reference/api
---

# The box's API

A script can read and change what the admin pages show. The box has one
address for it, `/api/graphql`, and it uses
[GraphQL](https://graphql.org/learn/): you name the values you want and get
those back as JSON. Like the admin pages, it answers on the local network only.

## Sign in

Send a token in the `Authorization` header. Two kinds work:

- **Your own sign-in.** Sign in once with `losos login`
  ([The terminal client](../manual/terminal.md)). `losos auth token` then prints
  a token that is valid for up to an hour. The script can do what you can do on
  the admin pages.
- **The spare admin key.** It does not run out and it can change anything on
  the box, so keep it out of scripts other people can read.

A token from the Access tokens pane does not work here. The box takes one only
inside a call signed with the GPG key the token belongs to.

The examples use the box's certificate, so `curl` can check that it is
connected to your box. Download it once and check its fingerprint as
[Certificate warning](../troubleshooting/certificate-warning.md) describes.
Replace `mattbox.local` with the address you gave `losos login`.

```sh
BOX=https://mattbox.local
curl -o losos-ca.crt http://mattbox.local/setup/losos-ca.crt
TOKEN=$(losos auth token)
```

## Read something

A read is a query. This one asks for the storage mode and how full the disk is:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ boxState { mode } storage { usedBytes totalBytes } }'
```

```json
{
  "data": {
    "boxState": { "mode": "local" },
    "storage": { "usedBytes": 48318382080, "totalBytes": 394927149056 }
  }
}
```

A query can go in a `GET`, as here, or in a `POST` like the one below. A `GET`
never changes anything: the box refuses a mutation sent that way.

## Change something

A change is a mutation. It goes in a `POST` with a JSON body, and the values
go in `variables`. This one runs a [job](../manual/jobs.md) on a box of your
Docker Swarm, which only an administrator may do. First ask which boxes there
are:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ jobs { boxes { node name ready } } }'
```

Then put the `node` of one of them in `job.json`:

```json
{
  "query": "mutation Run($input: JobStartInput!) { jobStart(input: $input) { id state } }",
  "variables": {
    "input": {
      "node": "the node from the answer above",
      "image": "docker.io/library/alpine:3",
      "command": ["echo", "hello"],
      "vcpu": 1,
      "memoryMib": 128,
      "maxSeconds": 60
    }
  }
}
```

```sh
curl -s "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' \
  --data @job.json
```

The answer has the job's `id`. `jobLogs(id: "…")` reads its state and what it
wrote.

Several mutations in one request run one after another, in the order you wrote
them. When one fails, the box still runs the ones after it. Send them one at a
time if the second depends on the first.

## Errors

A field that fails is left out of `data` and listed under `errors`. The other
fields still answer. `message` says why, `path` names the field and
`extensions.status` is a number with the meaning of an HTTP status:

```json
{
  "data": { "boxState": { "mode": "local" } },
  "errors": [
    {
      "message": "…",
      "path": ["jobs"],
      "extensions": { "status": 403 }
    }
  ]
}
```

| `extensions.status` | What it means |
| --- | --- |
| 400 | The box did not accept a value |
| 403 | You may not do this |
| 404 | There is no such thing |
| 409 | Not possible the way the box is set up now |
| 502, 503 | Something the field needs did not answer |

An error in the query itself, such as a misspelled field, has no
`extensions.status`.

The response is HTTP 200 even when a field failed, so a script has to look for
`errors`. The box uses the HTTP status when it does not run the request at all:

| HTTP status | Why |
| --- | --- |
| 400 | The body or the query string is not a GraphQL request |
| 401 | The token is missing, wrong or has run out |
| 403 | You are not on the local network |
| 405 | A mutation came in a `GET` |
| 413 | The body is over about 28 MiB |
| 415 | The `POST` was not sent as `application/json` |
| 429 | Too many wrong tokens. `Retry-After` says how many seconds to wait |

One request can hold up to 32 fields at the top level and 4,000 in all, nested
up to 16 deep. Split anything larger.

## See what there is

The box describes its own API. This lists everything you can read:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ __schema { queryType { fields { name description } } } }'
```

Put `mutationType` in place of `queryType` for what you can change. To see the
values one type has, ask for it by name:

```graphql
{ __type(name: "Job") { fields { name description type { name kind ofType { name } } } } }
```

For an input, such as `JobStartInput`, write `inputFields` in place of `fields`.

A GraphQL program such as Insomnia or Altair reads the whole description
itself. Give it the address and the `Authorization` header, and it completes
field names as you type.

The description is that of the version the box runs. An update can add fields
or change them.

## What is not in it

Files and pictures go over their own addresses, and so do live updates and
[the logs](../manual/logs.md). The files, calendars, contacts and photos in
LosOS Cloud have a GraphQL address of their own, `/cloud/api/graphql`. The
token above does not work there. Sign in with your LosOS Login name and an app
password: `curl -u 'name:app-password'`.
LosOS Cloud answers WebDAV and CalDAV, and LosOS Repos answers Git. See
[Addresses and ports](addresses-and-ports.md).

LosOS Forum and the blogs have a GraphQL address of their own: see
[Other apps](../manual/forum.md#other-apps).
