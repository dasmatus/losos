/* The two Neon Functions and the bucket beside the cache proxy, for `neon deploy`. */
import { defineConfig } from "@neon/config/v1";

export default defineConfig({
  functions: {
    history: { name: "Cache history", source: "src/history.ts" },
    releases: { name: "Release list", source: "src/releases.ts" },
  },
  buckets: {
    uploads: { access: "private" },
  },
  triggers: {
    // The proxy keeps itself awake from 07:00 to 19:00 UTC (render.yaml), so
    // a run at this time does not start it from sleep.
    "daily-totals": { type: "schedule", function: "history", cron: "45 18 * * *" },
  },
});
