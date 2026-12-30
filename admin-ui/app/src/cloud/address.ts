/* What an address of LosOS Cloud says before its code is there. */

/** Whether the address is a page of LosOS Cloud. */
export function inCloud(path: string): boolean {
  return path === "/cloud" || path.startsWith("/cloud/");
}

/** Whether the page is an open document, which takes the window's height. */
export function fillsWindow(path: string): boolean {
  return /^\/cloud\/(edit|office)\//.test(path);
}
