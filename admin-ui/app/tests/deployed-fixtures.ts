/* What GET /api/services answers with (backend/plugins/services), for the
 * checks that stub it: the apps and the Store's services on the box. */

import type { Deployed } from '../src/lib/deployed.ts';

export type { Deployed };

export const deployedApp = (id: string, over: Partial<Deployed> = {}): Deployed => ({
  key: `app:${id}`,
  kind: 'app',
  id,
  name: id,
  runAs: 'notshared',
  state: 'running',
  message: null,
  frontPort: 30001,
  ...over,
});

export const deployedService = (id: string, name: string, over: Partial<Deployed> = {}): Deployed => ({
  ...deployedApp(id),
  key: `service:${id}`,
  kind: 'service',
  name,
  frontPort: 30002,
  ...over,
});
