/* The typeface's files (nix/slop-sans, named by src/styles/type.css) in the
 * build. LOSOS_FONTS is their folder, which nix/packages.nix sets; a build
 * without it draws the text in the system's face. */

enum Folder {
  Site = "assets/",
  Guest = "calls/guest/assets/",
}

const from = Bun.env["LOSOS_FONTS"];
const names = from ? [...new Bun.Glob("*").scanSync(from)] : [];

/** Each font file as [served path, source], for build.ts and dev.ts. The
 *  guest call page has its own copy: strangers cannot reach /assets/. */
export function fontFiles(): [string, string][] {
  return Object.values(Folder).flatMap((folder) =>
    names.map((name): [string, string] => [`${folder}${name}`, `${from}/${name}`]),
  );
}

/** Point the guest page's stylesheets at that copy. */
export async function guestFonts(outputs: Bun.BuildArtifact[]) {
  for (const out of outputs) {
    if (!out.path.endsWith(".css")) continue;
    const css = await Bun.file(out.path).text();
    await Bun.write(out.path, css.replaceAll(`/${Folder.Site}slop-sans`, `/${Folder.Guest}slop-sans`));
  }
}
