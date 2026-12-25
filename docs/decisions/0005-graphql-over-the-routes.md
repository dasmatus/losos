# 0005 · GraphQL over the routes

Status: accepted

## Context

lososd answers about 240 JSON routes. The admin pages, `losos`, AI
tools and people's scripts all call them, and each caller learns the shape
of an answer from somewhere else: TypeScript types, a doc comment, the Rust.
A page that needs four answers makes four requests.

Who may call a route is decided in one place, around the route itself:
`backend/sections.json`, the guest and mute lists, what a person lets their
AI tools do, schizo mode, the throttle and the audit log. An API that bypassed
the routes would need all of it again.

## Decision

lososd serves its JSON API as one GraphQL schema, at `GET` and
`POST /api/graphql`. `backend/graph` (`losos-graph`) is the engine and contains
no code specific to the box, so other LosOS services can use it.
`backend/graphql/` holds the box's schema and `backend/src/graph.rs`
connects the two.

- **The schema is written by hand.** It is SDL, one `.graphql` file per area,
  and `backend/build.rs` joins the files. Each field of `Query` and
  `Mutation` names its route, `@route(is: "GET /api/state")`. The files are
  the contract, with a sentence for each field, and a client generator can
  read them without building any Rust.
- **A field calls its route, not the function behind it.** The call goes over
  loopback with the caller's own sign-in headers. A route in a WebAssembly
  plugin or a relay to the edge is called the same way as one in lososd.
- **The checks stay on the route.** `/api/graphql` checks only whether the
  caller is signed in. Everything else is decided when the field's route is
  called, so a field can do what its route can do for that person and no
  more. A refusal comes back as an error with the route's own sentence and
  its HTTP status in `extensions.status`.
- **The schema is built when lososd starts**, with async-graphql's dynamic
  schema. Derives would need a Rust type for each answer, and many routes
  have none: they build JSON by hand, come from a plugin or pass on the edge's
  answer. Derives would also generate code for every type in a crate that
  has to build in little memory. async-graphql still does the parsing, the
  validation, the introspection and the execution.

### What stays outside

`backend/graphql/kept.json` lists every route that is not a field, with its
reason:

- standard protocols, whose clients expect them as they are. CAS is one.
  Git, WebDAV, CalDAV and Matrix have their own addresses outside `/api/`;
- file and picture bytes, in either direction;
- live streams;
- pages without JavaScript and the forms they send;
- what a caller needs before sign-in, such as the health check and the claim;
- what only nginx asks lososd;
- calls by a computer with a token of its own, and the envelope that a
  terminal's calls travel in.

### Limits

One request may call 32 routes, 4 of them at once. It may select 4,000
fields with fragments written out, 16 levels deep. The size is counted
before validation, because a few hundred bytes of nested fragments can expand
to millions of fields. The query may hold 64 KiB outside its strings,
since the parser takes some 200 bytes of memory for each byte there. Its
arguments may come to 64 MiB, a variable counted wherever it is named, since
the validation copies it there. The answer has a limit of its own, a million values, because a short query inside
a long list comes to many. It is reckoned from the route's answer and the
fields asked for, before any of it is made. A request for the schema may
select 400 fields. Where a service answers people who are not signed in,
they get 200 fields, 300,000 values and no schema (`Allowance::anyone`).

lososd reads a body of up to about 28 MiB: the largest message LosOS Mail
sends, and 256 KiB for the query. `POST` takes `application/json` only, a
type a form on another site cannot send along with the cookie. `GET` refuses
a mutation.

## Consequences

- Each field costs one more HTTP call over loopback, and one more pass
  through the sign-in and section checks. Two fields on the same route are
  two calls.
- A field gets the route's whole answer and drops what was not asked for.
  GraphQL saves the caller bytes and requests. It saves the box no work.
- The schema and the Rust can come to differ, since nothing generates one from
  the other. lososd's tests fail when a route in `backend/sections.json` is
  neither a field nor in `kept.json`, when it has two fields, when the schema
  names an unknown route, and when a field's name differs from the AI tool's for
  the same route. They also fail when the files make no schema.
- `nix/tests/graphql.nix` boots a box and compares every read with its
  route: missing keys, wrong types and forbidden nulls. A read with a required
  argument needs a line in `nix/tests/graphql/asked.py`, and the test fails
  without one. It also makes about a third of the changes and reads them back
  by REST. It does not run in CI. In what it leaves out, a missing value the
  schema marks as required becomes an error that names the field. Whoever changes an
  answer changes the `.graphql` file with it.
- A new route needs one more line. [graphql.md](../graphql.md) says which.
