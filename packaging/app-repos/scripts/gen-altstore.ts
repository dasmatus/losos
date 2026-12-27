/* Builds the AltStore source for the AltStore job with the handbook's own
 * generator, so /altstore/source.json and /altstore.json cannot drift. */

import { buildSource } from '../../../handbook/scripts/altstore-source';
import { fetchAllReleases, githubToken, repository } from './github';

if (import.meta.main) {
  const out = Bun.argv[2] ?? 'out';
  const repo = repository();
  const source = buildSource(await fetchAllReleases(repo, githubToken()), repo);
  const versions = source.apps[0].versions.length;
  if (versions === 0) {
    await Bun.write(`${out}/status.json`, `${JSON.stringify({ produced: false })}\n`);
    console.log('::notice::no published release carries an iOS .ipa; keeping the previous AltStore source');
  } else {
    await Bun.write(`${out}/altstore/source.json`, `${JSON.stringify(source, null, 2)}\n`);
    await Bun.write(`${out}/status.json`, `${JSON.stringify({ produced: true, versions })}\n`);
    console.log(`${out}/altstore/source.json: ${versions} iOS versions`);
  }
}
