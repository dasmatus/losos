/* The pages the GitHub badges open: /get/<device>/ sends the visitor on to the
 * newest release that has the app's file for that device. A box links here,
 * since it cannot know the releases that came after it.
 *
 * Usage: bun scripts/app-releases.ts <site directory>
 *   GITHUB_REPOSITORY  owner/name (default dasmatus/losos)
 *   GH_TOKEN           optional, raises the API's rate limit */

import {AppDevice} from '../../admin-ui/app/src/lib/app-stores';
import {newestWith, releases, type Release} from './releases';

/** The name a release gives the app's file for one device. */
export function appFile(device: AppDevice, tag: string): string {
  switch (device) {
    case AppDevice.Android:
      return `losos-android-${tag}.apk`;
    case AppDevice.Apple:
      return `losos-ios-${tag}.ipa`;
    case AppDevice.Linux:
      return `losos-app-linux-x86_64-${tag}.AppImage`;
    case AppDevice.Windows:
      return `losos-app-windows-x86_64-${tag}.exe`;
    case AppDevice.Mac:
      return `losos-app-macos-${tag}.dmg`;
  }
}

/** Where one device's badge leads: every release, if none has its file. */
export function appRelease(all: Release[], repo: string, device: AppDevice): string {
  return newestWith(all, repo, (tag) => appFile(device, tag)) ?? `https://github.com/${repo}/releases`;
}

/** A page that moves on by itself, without a script. */
export function redirect(to: string): string {
  return `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<meta name="robots" content="noindex">
<meta http-equiv="refresh" content="0; url=${to}">
<title>LosOS on GitHub</title>
<a href="${to}">${to}</a>
</html>
`;
}

if (import.meta.main) {
  const site = Bun.argv[2];
  if (site === undefined) throw new Error('usage: bun scripts/app-releases.ts <site directory>');
  const repo = Bun.env.GITHUB_REPOSITORY ?? 'dasmatus/losos';
  const all = await releases(repo, Bun.env.GH_TOKEN);
  for (const device of Object.values(AppDevice)) {
    const to = appRelease(all, repo, device);
    await Bun.write(`${site}/get/${device}/index.html`, redirect(to));
    console.log(`/get/${device}/ leads to ${to}`);
  }
}
