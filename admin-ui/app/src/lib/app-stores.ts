/* Where the LosOS app can be had, and which of them suits this device. */

/** Every address a button of get-app.tsx opens. */
export enum StoreLink {
  /** F-Droid opens this address itself; without F-Droid the page explains it.
   *  The fingerprint is the repository's own, fdroid/repo/fingerprint.txt. */
  FDroid = "https://fdroid.link/#https://losos.dasmat.us/fdroid/repo?fingerprint=C130ED3DB3560E2EEC370655C3C809B309337AD3AA0C656259556D3DE461D9C8",
  /** AltStore PAL answers altstore:// too, so this names Classic (2.2 on). */
  AltStore = "altstore-classic://source?url=https%3A%2F%2Flosos.dasmat.us%2Faltstore.json",
  SideStore = "sidestore://source?url=https%3A%2F%2Flosos.dasmat.us%2Faltstore.json",
  FlatPark = "https://flatpark.org/apps/us.dasmat.losos.companion/",
  FlatpakRemote = "https://losos.dasmat.us/flatpak/losos.flatpakrepo",
  /** Each leads to the newest GitHub release that has that device's file. The
   *  public site makes the pages (handbook/scripts/app-releases.ts), because
   *  GitHub's own "latest" can be a release whose files are not up yet. */
  GitHubAndroid = "https://losos.dasmat.us/get/android/",
  GitHubApple = "https://losos.dasmat.us/get/apple/",
  GitHubLinux = "https://losos.dasmat.us/get/linux/",
  GitHubWindows = "https://losos.dasmat.us/get/windows/",
  GitHubMac = "https://losos.dasmat.us/get/mac/",
}

export enum AppDevice {
  Android = "android",
  Apple = "apple",
  Linux = "linux",
  Windows = "windows",
  Mac = "mac",
}

/** The device this browser runs on. An iPad may call itself a Mac, but it
 *  has a touch screen and no Mac does. */
export function thisDevice(nav: Pick<Navigator, "userAgent" | "platform" | "maxTouchPoints"> = navigator): AppDevice {
  if (/iPhone|iPad|iPod/.test(nav.userAgent)) return AppDevice.Apple;
  if (nav.platform === "MacIntel" && nav.maxTouchPoints > 1) return AppDevice.Apple;
  if (/Android/.test(nav.userAgent)) return AppDevice.Android;
  if (/Linux|X11/.test(nav.userAgent)) return AppDevice.Linux;
  if (/Macintosh/.test(nav.userAgent)) return AppDevice.Mac;
  return AppDevice.Windows;
}
