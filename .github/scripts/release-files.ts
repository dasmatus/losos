/** The files a release has to carry before it may be published. */

export enum ReleasePart {
  Installer = "installer",
  Windows = "windows",
  Mac = "macos",
  Linux = "linux",
  Android = "android",
  Ios = "ios",
  Client = "client",
  Gateway = "gateway",
}

export class ReleaseFiles {
  constructor(
    private readonly tag: string,
    private readonly leftOut: ReadonlySet<ReleasePart> = new Set(),
  ) {}

  /** Reads "android ios". The installer can never be left out: the media, their
   * checksums and their signature are what the release is. */
  static leaveOut(words: string): Set<ReleasePart> {
    const parts = new Set<ReleasePart>();
    for (const word of words.split(/[\s,]+/).filter(Boolean)) {
      const part = Object.values(ReleasePart).find((known) => known === word);
      if (!part) throw new Error(`"${word}" is no part of a release; the parts are ${Object.values(ReleasePart).join(", ")}`);
      if (part === ReleasePart.Installer) throw new Error("a release cannot go out without its installer");
      parts.add(part);
    }
    return parts;
  }

  missing(present: ReadonlySet<string>): string[] {
    return Object.values(ReleasePart)
      .filter((part) => !this.leftOut.has(part))
      .flatMap((part) => this.of(part))
      .filter((name) => !present.has(name));
  }

  private of(part: ReleasePart): string[] {
    switch (part) {
      case ReleasePart.Installer:
        return this.installer();
      case ReleasePart.Windows:
        return this.withSum(`losos-app-windows-x86_64-${this.tag}.exe`);
      case ReleasePart.Mac:
        return this.withSum(`losos-app-macos-${this.tag}.dmg`);
      case ReleasePart.Linux:
        return this.withSum(`losos-app-linux-x86_64-${this.tag}.AppImage`);
      case ReleasePart.Android:
        return this.withSum(`losos-android-${this.tag}.apk`);
      case ReleasePart.Ios:
        return this.withSum(`losos-ios-${this.tag}.ipa`);
      case ReleasePart.Client:
        return [...this.withSum(`losos-linux-x86_64-${this.tag}`), `losos-linux-x86_64-${this.tag}.sha256.sig`];
      case ReleasePart.Gateway:
        return this.withSum(`losos-edge-gateway-installer-${this.tag}.iso`);
    }
  }

  private installer(): string[] {
    return [
      ...this.withSum(`losos-installer-${this.tag}.iso`),
      ...this.withSum(`losos-edge-gateway-${this.tag}.qcow2`),
      `losos-demo-${this.tag}.qcow2.sha256`,
      "SHA256SUMS",
      "SHA256SUMS.sig",
      "losos-secure-boot-db.pem",
      "losos-secure-boot-db.cer",
      "release.json",
    ];
  }

  private withSum(name: string): string[] {
    return [name, `${name}.sha256`];
  }
}
