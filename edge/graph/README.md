# losos-edge-graph

The edge's GraphQL schema, and the requests a box makes with it. The registrar
serves the schema at `POST /graphql`, beside its older JSON routes. lososd reads
the same files to turn a call of a route into a GraphQL request.
[`backend/graph`](../../backend/graph) runs the schema; every LosOS
service uses it.

## The files

| File | Holds |
|---|---|
| `graphql/*.graphql` | the types and fields, one purpose per file |
| `graphql/kept.json` | the routes that stay REST, each with its reason |
| `graphql-manage/` | the same two for the edge's `/manage/` page, served at `POST /manage/api/graphql` |
| `src/lib.rs` | `EdgeGraph`: the files as one schema, and `ask`, which makes a request |
| `src/ask.rs` | the request, and the edge's answer read back as the route's status and body |
| `src/shape.rs` | what each type holds, to select all of it |
| `src/who.rs` | the box's id and token, which travel in `extensions` |
| `src/manage.rs` | `ManageGraph`: the manage page's schema |

A field calls its route inside the registrar, so the route decides who may call
it and what it answers. The schema adds no rule of its own.

## Adding a route

1. Add the route to the registrar as usual.
2. Add a field for it. One that only reads goes on `Query`, any other on
   `Mutation`. A POST that only reads says so: `@route(is: "POST /x", reads:
   true)`:

   ```graphql
   extend type Mutation {
     "What it does, in a sentence."
     domainsAdd(input: DomainInput!): Domains! @route(is: "POST /domains/add")
   }
   ```

   `input` is the JSON body without `appliance_id` and `token`. A `{name}` in
   the path is an argument of that name. A route that answers with no body is
   `Boolean!`.
3. Give the answer a type. Use `JSON` only for a map whose keys are not known,
   or are no GraphQL names. Mark a field `!` only when the route always sends
   it.
4. In `graphql/`, mark a field `@omitted` when the route leaves the key out
   instead of sending null. The box's side then leaves it out too. In
   `graphql-manage/` there is no `@omitted`: a browser reads both as null, and
   the generator of its client takes no other directive than `@route`.
5. A route that must stay REST goes into `kept.json` with its reason instead.
6. A new `.graphql` file also goes into `EdgeGraph::text` or
   `ManageGraph::text`.

## What catches a mistake

- `cargo test -p losos-edge-graph`: the schema parses, a key that was left out
  stays out, a refusal keeps its words, and the token stays out of the query.
- `cargo test -p losos-registrar`: every route the registrar serves is a field
  or kept, and the answers are the same both ways. The manage page's half is
  `cargo test -p losos-registrar --test manage graph`.
