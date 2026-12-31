import type { parseTriggerDelivery } from "@neon/functions/triggers";

/** Stands in for Neon's parser, so that the tests need no install: the header
 * has to be there and name the invocation in the body. */
export const fakeParse = (async (request: Request) => {
  const id = request.headers.get("x-neon-trigger-invocation-id");
  if (id === null) return { ok: false, error: "missing_header" };
  const { invocation_id, trigger, data } = (await request.json()) as {
    invocation_id: string;
    trigger: { type: string };
    data: { scheduled_at: string };
  };
  if (id !== invocation_id) return { ok: false, error: "invocation_id_mismatch" };
  return { ok: true, invocation: { type: trigger.type, data: { scheduledAt: data.scheduled_at } } };
}) as unknown as typeof parseTriggerDelivery;
