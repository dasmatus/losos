# GraphQL and adding a route

lososd serves its JSON routes as GraphQL at `/api/graphql`. Each root field
calls one route. LosOS Repos has a schema of its own, at the
[end of this page](#add-a-losos-repos-route). [Decision 0005](decisions/0005-graphql-over-the-routes.md)
says why, and [the handbook](../handbook/docs/reference/api.md) shows how to
call it.

| Where | What |
| --- | --- |
| `backend/graph/` | `losos-graph`: reads the schema, checks the request, runs it. Contains no box route |
| `backend/graphql/*.graphql` | the box's schema, one file per area |
| `backend/src/forum/graph/*.graphql` | the schema of LosOS Forum and the blogs, which `losos-forum` serves at `/api/forum/graphql` |
| `backend/graphql/kept.json` | the routes that are not a field, each with its reason |
| `backend/src/graph.rs` | sends a field's call to lososd's own port, as the same caller |
| `backend/src/http/routes_store/graph.rs` | the two routes, `GET` and `POST /api/graphql` |
| `backend/src/logs/logs.graphql`, `logs/graph.rs` | the log reader's own endpoint, `/api/logs/graphql`, which answers while lososd is down |
| `backend/src/calls/calls.graphql`, `calls/server/graph.rs` | the calls server's own endpoint, `/calls/api/graphql` |
| `backend/src/graph_http.rs` | the HTTP half those two share |

## Add a lososd route

1. Write the route. New ones go in a plugin under `backend/plugins/`.
2. Give it a line in `backend/sections.json`, which says who may call it.
   The key is the method and the path as it is registered,
   `"GET /api/jobs/{id}/logs": "admin"`. A route with no line is admin only.
   nginx reads the file too.
3. Give it a line in `backend/agents.json`: a tool under `tools`, or under
   `never` with the reason AI tools do not get it. `public` and `internal`
   routes need none.
4. Give it a field in `backend/graphql/`, or a line in `kept.json` with the
   reason it has none.
5. Run `bun run graph` in `admin-ui/app/`. It writes the typed functions the
   pages call, and a unit test fails when they are out of date.

```sh
cargo test --manifest-path backend/Cargo.toml --lib graph
cargo test --manifest-path backend/Cargo.toml --lib agents
```

The first fails when a route is in neither place or has two fields. The second
fails when one is missing from `agents.json`.

## Write the field

```graphql
extend type Query {
  "A job's state and the end of what it wrote."
  jobLogs(id: String!): Job! @route(is: "GET /api/jobs/{id}/logs")
}
```

- **Query or Mutation.** A `GET` goes in `Query`, anything else in
  `Mutation`. A `POST` that only reads goes in `Query` with
  `@route(is: "POST /api/…", reads: true)`.
- **Name.** The name of the route's tool in `agents.json`, in camel case:
  `job_logs` is `jobLogs`. A test fails when the two differ.
- **Arguments.** One named in the path fills it. `{path:.*}` takes the rest
  of the path, slashes included, from the argument `path`. In a mutation, or
  a `POST` that reads, `input` is the JSON body and `text` is a body of plain
  text. Every other argument goes into the query string. A null one outside
  the path is left out.
- **Types.** Spell the fields as the JSON does. Only object and input types
  are allowed: no enums, interfaces or unions. Byte counts and Unix times are
  `Float`, because `Int` stops at 32 bits. `JSON` is for a value whose shape
  is not known.
- **`!`.** Only for a value the route always sends. When such a value is
  missing, the caller gets an error in its place.
- **Descriptions.** A sentence on every root field, and on any other field
  whose name does not say enough. Introspection shows them.

A type may be declared once across all the files, and a file has the same
200 line limit as any other. lososd reads the schema when it starts, and a
schema with an error prevents it from starting. The tests find such an error
first.

A field needs no check of its own. Do not add one: the route refuses the call
and the refusal reaches the caller.

After a change to a schema, run `bun run graph` in `admin-ui/app`. It writes
the web UI's queries into `src/graph/`, and `tests/graph.unit.ts` fails when
they are out of step.

The logs and the calls have schemas of their own. The route a field names
there is only a label its service matches: nothing serves it over HTTP, and
it needs no line in `sections.json`, `agents.json` or `kept.json`.

A change to a `.graphql` file runs CI's Rust, evaluation and web UI lanes. A
change to `backend/graph` runs the Rust lane.

## LosOS Cloud, knowledge bases and Office

Three more endpoints work the same way, each over its own service's routes:

| Endpoint | Schema and `kept.json` | Who may ask |
| --- | --- | --- |
| `/cloud/api/graphql` | `backend/graphql-cloud/` | the person signed in, or an app password |
| `/kb/api/graphql` | `backend/graphql-kb/` | anyone |
| `/office/api/graphql` | `backend/graphql-office/` | the person signed in, on the local network |

Someone not signed in gets 4 calls, 200 fields, 300,000 values and 64 KiB a
request, and no introspection.

`backend/src/cloud/graph/` calls the routes inside the process. From outside
it answers 404 to every route that is not in `kept.json`. A new route needs a
field or a line there, and no test notices one that has neither. A new
`.graphql` file also goes into the list in `backend/src/cloud/graph.rs`, or
in `backend/src/office/host.rs` for the folder.

After any schema change, the box's included, run `bun run graph` in
`admin-ui/app` and commit `src/graph/`. A unit test fails when it is out of
date.

## Add a LosOS Repos route

LosOS Repos, its issue tracker and LosOS Wiki have a schema of their own in
`backend/src/forge/graph/schema/`, served at `/repos/api/graphql`. The rules
for writing a field are the same. The routes behind it have no address of
their own: `backend/src/forge/graph/door.rs` calls them inside the process,
as whoever asked.

1. Write the route under `backend/src/forge/`. It decides who may call it.
2. Give it a field in the schema. If it needs an address, because it answers
   file bytes for example, put it in `backend/src/forge/graph/kept.rs` and
   its reason in `kept.json` beside it.
3. Run `bun run graph` in `admin-ui/app`, which writes the pages' client in
   `src/graph/`.

```sh
cargo test --manifest-path backend/Cargo.toml --lib forge::graph
```
