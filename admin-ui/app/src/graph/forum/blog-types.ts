/* Made by scripts/graph.ts from backend/src/forum/graph/blog.graphql: change that. */

export interface Published {
  article: Article;
  /** Where the post is read. */
  url: string;
}

export interface Article {
  id: number;
  author: string;
  slug: string;
  title: string;
  summary: string;
  /** The MDX as it was written. */
  body: string;
  /** The post as the page shows it. */
  html: string;
  /** In seconds. */
  published: number;
  /** In seconds. */
  updated: number | null;
}

export interface ArticleInput {
  title: string;
  /** Left out, the box makes one from the title. */
  slug?: string | null;
  summary?: string | null;
  body: string;
}
