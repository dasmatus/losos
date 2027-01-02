/** The name in the address of a repository like `https://host/owner/name`,
 *  or `owner/name` for one on GitHub. Empty for a person's. */
export function nameIn(address: string): string {
  const [clean = ""] = address.trim().split(/[?#]/u);
  const path = clean.replace(/^(?:\w+:\/\/)?(?:git@)?[^/:@]+\.[^/:@]+(?::\d+)?[/:]/u, "");
  const known = /(?:github\.com|codeberg\.org|bitbucket\.org)[/:]/u.test(clean) || path === clean;
  const parts = (path.split("/-/")[0] ?? "").split("/").filter((part) => part !== "");
  if (parts.length < 2) return "";
  const name = known ? parts[1] : parts.at(-1);
  return (name ?? "").replace(/\.git$/u, "");
}
