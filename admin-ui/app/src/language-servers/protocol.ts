/* What a page and a language server's worker say to each other over their
 * port. The page is src/repos/hints/server.ts. */

/** A parameter's name: the line from 1, the column in UTF-16 units from 0,
 *  and the words to show there. */
export type Hint = readonly [line: number, column: number, text: string];

/** The first message to the frame, with the port: the worker's code, the
 *  server's package and the repository's code (both `.tar.gz`). */
export interface Start {
  code: string;
  server: ArrayBuffer;
  sources: ArrayBuffer;
}

export interface Ask {
  id: number;
  path: string;
}

/** An answer to a question; `ready` comes once, before the first. After
 *  `broken` the worker is of no more use. */
export type Said = { ready: true } | { id: number; hints: readonly Hint[] } | { broken: string };
