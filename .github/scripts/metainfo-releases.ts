/** The releases in the LosOS app's AppStream metainfo. App stores show the one
 * in the tagged source, so a release has to be listed before its tag exists. */
export class MetainfoReleases {
  static path(): string {
    return "packaging/app-repos/flatpak/us.dasmat.losos.companion.metainfo.xml";
  }

  constructor(private readonly text: string) {}

  /** The file with `version` listed first. One that is listed already only gets the new date. */
  with(version: string, date: string): string {
    const listed = `<release version="${version}" date="`;
    if (this.text.includes(listed)) {
      const start = this.text.indexOf(listed) + listed.length;
      return this.text.slice(0, start) + date + this.text.slice(start + date.length);
    }
    if (!this.text.includes("  <releases>\n")) throw new Error(`${MetainfoReleases.path()} has no <releases>`);
    return this.text.replace("  <releases>\n", `  <releases>\n${MetainfoReleases.entry(version, date)}`);
  }

  private static entry(version: string, date: string): string {
    return `    <release version="${version}" date="${date}">
      <url type="details">https://github.com/dasmatus/losos/releases/tag/v${version}</url>
      <description>
        <p>The libraries the app is built from are newer.</p>
      </description>
    </release>
`;
  }
}
