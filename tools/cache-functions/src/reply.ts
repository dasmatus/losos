/** Answers in JSON that any page may read: all of it is public. */
export class Reply {
  static json(body: unknown, status = 200): Response {
    const age = status === 200 ? "public, max-age=600" : "no-store";
    return Response.json(body, {
      status,
      headers: { "Access-Control-Allow-Origin": "*", "Cache-Control": age },
    });
  }

  static error(message: string, status: number): Response {
    return Reply.json({ error: message }, status);
  }

  /** Runs `work`; a failure goes to the log and not to the caller. */
  static async or503(work: () => Promise<Response>): Promise<Response> {
    try {
      return await work();
    } catch (error) {
      console.error(error);
      return Reply.error("Not available right now", 503);
    }
  }
}
