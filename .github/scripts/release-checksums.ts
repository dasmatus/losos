/** Compares a release's files with the checksum lists published beside them. */
export class ReleaseChecksums {
  /** `digests` is GitHub's own SHA-256 of each file, by the file's name. */
  constructor(private readonly digests: ReadonlyMap<string, string>) {}

  static isList(name: string): boolean {
    return name === "SHA256SUMS" || name.endsWith(".sha256");
  }

  /** What one list says about a file that the release has with other bytes: two
   * runs' files are mixed, or an upload broke. A file the release does not
   * have (the demo disk, which is on GHCR) is passed over. */
  wrong(list: string, text: string): string[] {
    const lines = text.split("\n").filter((line) => line.trim() !== "");
    if (lines.length === 0) return [`${list} is empty`];
    return lines.flatMap((line) => {
      const entry = /^([0-9a-f]{64}) [ *](.+)$/.exec(line.trim());
      if (!entry) return [`${list} has a line that is no checksum: ${line}`];
      const digest = this.digests.get(entry[2]);
      return digest === undefined || digest === `sha256:${entry[1]}` ? [] : [`${entry[2]} is not the file ${list} was made for`];
    });
  }
}
