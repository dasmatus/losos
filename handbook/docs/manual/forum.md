---
title: LosOS Forum and blogs
sidebar_position: 4.75
slug: /manual/forum
---

# LosOS Forum and blogs

LosOS Forum is the box's own place to talk: categories with topics and replies
for things worth keeping, and channels for quick messages. Everyone with an
account on the box also has a blog, which people elsewhere on the fediverse
(Mastodon and other ActivityPub servers) can follow. Both are at
`https://<address>/forum/` and `https://<address>/blog/`, under **Forum**
and **Blogs** in the sidebar.

![LosOS Forum showing the Categories view with General, Announcements, Lounge and Blog comments, and a New category toggle below.](../img/forum.png)

## Who can read and who can write

Anyone who reaches the box can read the Forum and the blogs, without an
account, so search engines can find them too. The pages are drawn on the box
and work the same with JavaScript off.

To write, sign in with LosOS Login. Writing is open while the box reaches an
official edge directly or is part of the main cluster. Behind a local
gateway, or with no edge at all, the pages stay readable and say why
nothing can be posted; the forms come back once the connection does.

## Categories and topics

The front page lists the categories with their newest topic. **Latest** shows
the newest topics across all categories. Open a category and use **New topic** to
start one; replies go at the bottom of the topic. Posts are Markdown.

You can change or remove your own posts. Administrators can also pin a
topic to the top of its category, lock it against replies, remove any post and
add categories. Only administrators start topics in **Announcements**.

## Channels

A channel, such as **Lounge**, is one running conversation. Type a message
and press Enter; Shift+Enter starts a new line. New messages appear by
themselves every few seconds. With JavaScript off the form still sends and
the page shows the new messages when it reloads.

## Your blog

Your blog is at `/blog/<your name>`. Choose **Write a post** to publish a post; the
text is MDX, the same as in LosOS Office and Notes, and the box picks the
address from the title. You can change or take down a post later.

Each post has comments under it. They are a topic in the Forum's **Blog comments** category, so a reply there and a comment under the post are the
same thing.

## On the fediverse

While writing is open and the box has a public name (your own domain, or
the name its edge gives it), each blog is also a fediverse account,
`@<your name>@<public name>`. Search for it from Mastodon and follow it like
any other account. New posts, changes and removals go out to followers;
their replies to a post arrive as comments under it, and a reply its author
deletes goes away here too.

Every request between servers is signed. The box accepts an activity only
when its signature matches the key of the account it claims to come from,
and it never fetches addresses on your own network on someone else's
behalf.

## Other apps

Other apps on the box read and write the Forum with GraphQL. Send a `POST` to
`/api/forum/graphql` with `Content-Type: application/json` and the GraphQL text
as `query` in the body: `{"query": "..."}`. This reads the first 30 comments
under a blog post:

```graphql
query {
  comments(ref: "blog:ana/hello") { posts { author body } }
}
```

Reading needs no account. To write, the request must carry the person's LosOS
Login session cookie; a token in `Authorization` does not work here. This adds
a comment as the signed-in person:

```graphql
mutation {
  comment(input: {
    ref: "blog:ana/hello"
    title: "Hello"
    url: "/blog/ana/hello"
    body: "Nice post."
  }) {
    post { id }
  }
}
```

The first comment on a `ref` opens a topic in **Blog comments**; later ones
reply to it.

A refused request can still answer HTTP 200, so look for `errors`.
`extensions.status` is 401 when nobody is signed in and 409 while writing is
closed. [The box's API](../reference/api.md#errors) explains the format.

## Backups

The Forum, the blogs, their followers and the blogs' signing keys are one
file, `/var/lib/losos-forum/forum.sqlite`, which the box's backup copies and
a restore puts back.

The file is kept by Turso's database engine. A box that kept it with SQLite
before carries every topic, post and follower over at the first start and
leaves the older file beside it as `forum.sqlite.before-turso`. Nothing
deletes that file.
