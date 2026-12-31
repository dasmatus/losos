/* What GET /api/repairs answers with (backend/src/repair.rs), for the checks
 * that stub it. */

import type { RepairAttempt, Repairs } from '../src/graph/box/repairs-types.ts';

/** 30 December 2026, 12:00 UTC. */
export enum Moment {
  At = 1_798_632_000,
}

export const attempt = (over: Partial<RepairAttempt> = {}): RepairAttempt => ({
  kind: 'service',
  id: 'installed-2',
  name: 'Jellyfin',
  at: Moment.At,
  byHand: true,
  state: 'done',
  code: 'repaired',
  image: null,
  model: 'hy4-flash-free',
  cause: 'The folder for its cache was not set.',
  changes: [{ service: 'jellyfin', set: 'environment', name: 'JELLYFIN_CACHE_DIR', removed: false }],
  sources: ['https://jellyfin.org/docs/general/administration/configuration'],
  ...over,
});

export const repairs = (over: Partial<Repairs> = {}): Repairs => ({
  enabled: true,
  automatic: false,
  asksLeft: 20,
  paused: null,
  models: [],
  running: null,
  attempts: [],
  ...over,
});
