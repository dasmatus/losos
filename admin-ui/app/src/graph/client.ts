/* Asks a GraphQL endpoint for one root field. How a request travels, and
 * what a refusal becomes, is the area's own (`box.ts` and its like): they
 * sign people in and out in different ways. */

/** One refused field, as the endpoint answers it. */
export interface GraphError {
  message: string;
  /** The route's HTTP status and whatever else its body said. */
  extensions?: Record<string, unknown> | null;
}

export interface GraphAnswer {
  data?: Record<string, unknown> | null;
  errors?: GraphError[];
}

export interface Way<Options> {
  /** Posts the JSON body and reads the answer. */
  send(body: string, options: Options): Promise<GraphAnswer>;
  /** The error a refused field throws. */
  refusal(status: number, message: string, details: Record<string, unknown>, options: Options): Error;
}

export class Graph<Options> {
  constructor(private readonly way: Way<Options>) {}

  /** What `field` answers in `document`, which may ask for others too. */
  async ask<T>(field: string, document: string, variables: object, options: Options): Promise<T> {
    const data = await this.run<Record<string, T>>(document, variables, options);
    return data[field] as T;
  }

  /** The whole answer of a document written by hand. */
  async run<T>(query: string, variables: object, options: Options): Promise<T> {
    const answer = await this.way.send(JSON.stringify({ query, variables }), options);
    const [refused] = answer.errors ?? [];
    if (refused !== undefined) throw this.thrown(refused, options);
    return answer.data as T;
  }

  /** An error with no status is the service's own answer not fitting its
   *  schema, which is the service's fault: a 500. */
  private thrown({ message, extensions }: GraphError, options: Options): Error {
    const { status, ...details } = extensions ?? {};
    return this.way.refusal(typeof status === "number" ? status : 500, message, details, options);
  }
}
