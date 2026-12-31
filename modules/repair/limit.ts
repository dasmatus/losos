// OpenCode waits inside when a model refuses, for hours if it is told to.
// This says how long and ends it, so that the box can ask the next model
// (backend/repair-core/src/events.rs) and keep to the time the refusal names.
export const LososRepair = async () => ({
  event: async ({ event }: { event: { type: string; properties: any } }) => {
    if (event.type !== "session.status") return;
    const { type, message, next } = event.properties.status;
    if (type !== "retry") return;
    process.stdout.write(`${JSON.stringify({ type: "limit", message, next })}\n`);
    process.exit(75);
  },
});
