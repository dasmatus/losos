/* Made by scripts/graph.ts from backend/src/forum/graph/forum.graphql: change that. */

export interface Status {
  /** Whether people can write. */
  open: boolean;
  /** `noEdge`, `secondaryPath` or `unknownTier` while they cannot. */
  reason: string | null;
  /** Whether posts go out to the fediverse now. */
  federating: boolean;
  /** The name the fediverse knows the box by. */
  host: string | null;
  /** The signed-in person's name. */
  me: string | null;
}

export interface Category {
  id: number;
  slug: string;
  name: string;
  description: string;
  /** `topics` (a board of threads) or `channel` (one live conversation). */
  kind: string;
  position: number;
  topics: number;
  posts: number;
  last: Last | null;
}

export interface Last {
  topic: number;
  title: string;
  author: string;
  at: number;
}

export interface CategoryPage {
  category: Category;
  topics: Topic[];
}

export interface Topic {
  id: number;
  /** The slug of its category. */
  category: string;
  title: string;
  author: string;
  /** In seconds. */
  created: number;
  /** When the newest post came, in seconds. */
  bumped: number;
  pinned: boolean;
  locked: boolean;
  replies: number;
  /** What the topic is the conversation under. */
  ref: string | null;
  url: string | null;
}

export interface Post {
  id: number;
  topic: number;
  author: string;
  /** The words as they were written. */
  body: string;
  /** The words as the page shows them. */
  html: string;
  /** In seconds. */
  created: number;
  /** In seconds. */
  edited: number | null;
  /** For a reply from another server, the address of the note it was. */
  remote: string | null;
}

export interface TopicPage {
  topic: Topic;
  posts: Post[];
}

export interface Comments {
  topic: Topic | null;
  posts: Post[];
}

export interface Commented {
  topic: Topic;
  post: Post;
}

export interface Written {
  /** `topic`, `reply`, `message` (in a channel) or `article`. */
  kind: string;
  /** The topic's, the channel's or the article's title. */
  title: string;
  /** The start of the words, on one line. */
  excerpt: string;
  url: string;
  /** In seconds. */
  at: number;
}

export interface TopicInput {
  /** The slug of a category that takes topics. */
  category: string;
  title: string;
  body: string;
}

export interface ReplyInput {
  body: string;
}

export interface CommentInput {
  /** A name for what is commented on, such as `blog:ana/hello`. */
  ref: string;
  /** The topic's title, when this is the first comment. */
  title: string;
  /** Where the thing is read. */
  url?: string | null;
  body: string;
  /** Refused unless it is the signed-in person. */
  author?: string | null;
}
