/* Wiping what the browser keeps for offline work.
 *
 * PR 1 keeps only the remembered person (remembered.ts), which api.ts
 * forgets itself. Later PRs add the offline documents and the outbox in
 * IndexedDB; they register here so sign-out and a 401 from the box wipe
 * them too, without api.ts knowing their names. */

type Wipe = () => Promise<void>;
const wipes = new Set<Wipe>();

export function onForgetOfflineData(wipe: Wipe): void {
  wipes.add(wipe);
}

export async function forgetOfflineData(): Promise<void> {
  await Promise.all([...wipes].map((wipe) => wipe().catch(() => undefined)));
}
