/* Prints the release choice for a build job as JSON: "flatpak" for the newest
 * AppImage with its checksum, or "android" for every release APK. */

import { fetchAllReleases, githubToken, repository } from './github';
import { newestFlatpak, publishedAndroid } from './releases';

if (import.meta.main) {
  const kind = Bun.argv[2];
  const releases = await fetchAllReleases(repository(), githubToken());
  if (kind === 'flatpak') {
    const choice = newestFlatpak(releases);
    console.log(JSON.stringify(choice === null ? { found: false } : { found: true, ...choice }));
  } else if (kind === 'android') {
    const choices = publishedAndroid(releases);
    console.log(JSON.stringify({ found: choices.length > 0, releases: choices }));
  } else {
    throw new Error('usage: bun select-assets.ts flatpak|android');
  }
}
