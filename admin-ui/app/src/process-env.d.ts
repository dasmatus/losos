/* web-platform.ts reads `process.env.LOSOS_FORCE_PLATFORM` defensively (a
 * test runner may set it; a browser has no `process`). The SPA's tsconfig
 * loads no Node types, so this is the one name it needs, declared as
 * possibly absent, for editors that read the tsconfig. */
declare var process: { env?: Record<string, string | undefined> } | undefined;
