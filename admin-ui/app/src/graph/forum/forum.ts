/* Made by scripts/graph.ts from backend/src/forum/graph/forum.graphql: change that. */

import { forum, type AskOptions } from "../forum";
import type { Category, CategoryPage, CommentInput, Commented, Comments, Post, ReplyInput, Status, Topic, TopicInput, TopicPage, Written } from "./forum-types";

/** Whether people can write now, and how the fediverse finds the blogs. */
export function status<T = Status>(options: AskOptions = {}): Promise<T> {
  return forum.ask("status", "query status { status { open reason federating host me } }", {}, options);
}

/** Every category anyone may see, in the Forum's order. */
export function categories<T = Category[]>(options: AskOptions = {}): Promise<T> {
  return forum.ask("categories", "query categories { categories { id slug name description kind position topics posts last { topic title author at } } }", {}, options);
}

/** A category and one page of its topics, 30 to a page, counted from 0. */
export function category<T = CategoryPage>(given: { slug: string; page?: number | null }, options: AskOptions = {}): Promise<T> {
  return forum.ask("category", "query category($slug: String!, $page: Int) { category(slug: $slug, page: $page) { category { id slug name description kind position topics posts last { topic title author at } } topics { id category title author created bumped pinned locked replies ref url } } }", given, options);
}

/** A topic and one page of its posts, 30 to a page, counted from 0. */
export function topic<T = TopicPage>(given: { id: number; page?: number | null }, options: AskOptions = {}): Promise<T> {
  return forum.ask("topic", "query topic($id: Int!, $page: Int) { topic(id: $id, page: $page) { topic { id category title author created bumped pinned locked replies ref url } posts { id topic author body html created edited remote } } }", given, options);
}

/** The conversation under something; no topic while nobody has said anything. */
export function comments<T = Comments>(given: { ref: string }, options: AskOptions = {}): Promise<T> {
  return forum.ask("comments", "query comments($ref: String!) { comments(ref: $ref) { topic { id category title author created bumped pinned locked replies ref url } posts { id topic author body html created edited remote } } }", given, options);
}

/** The newest things a person wrote, for someone signed in. */
export function writtenBy<T = Written[]>(given: { name: string }, options: AskOptions = {}): Promise<T> {
  return forum.ask("writtenBy", "query writtenBy($name: String!) { writtenBy(name: $name) { kind title excerpt url at } }", given, options);
}

export function startTopic<T = Topic>(given: { input: TopicInput }, options: AskOptions = {}): Promise<T> {
  return forum.ask("startTopic", "mutation startTopic($input: TopicInput!) { startTopic(input: $input) { id category title author created bumped pinned locked replies ref url } }", given, options);
}

/** Reply in the topic `id`. */
export function reply<T = Post>(given: { id: number; input: ReplyInput }, options: AskOptions = {}): Promise<T> {
  return forum.ask("reply", "mutation reply($id: Int!, $input: ReplyInput!) { reply(id: $id, input: $input) { id topic author body html created edited remote } }", given, options);
}

/** Comment under something. The first comment opens its topic in Blog comments. */
export function comment<T = Commented>(given: { input: CommentInput }, options: AskOptions = {}): Promise<T> {
  return forum.ask("comment", "mutation comment($input: CommentInput!) { comment(input: $input) { topic { id category title author created bumped pinned locked replies ref url } post { id topic author body html created edited remote } } }", given, options);
}
