/* The android-apk action's build, from admin-ui/app: `tauri android build`
 * with three tries. Maven Central and the plugin portal answer 429 or "not
 * found" now and then, and Gradle remembers a failed lookup, so a retry
 * first asks again with --refresh-dependencies. */

enum Tries {
  Count = 3,
  PauseSeconds = 30,
}

class ApkBuild {
  constructor(
    private readonly args: string[],
    private readonly version: string,
  ) {}

  /** `-c {"version":…}` for a release tag, read the way build.rs reads it. */
  async versionConfig(): Promise<string[]> {
    if (this.version === "") return [];
    Bun.env.LOSOS_VERSION = this.version.replace(/^v/, "");
    const { lososSemver } = await import(`${Bun.env.PWD}/losos-version.cjs`);
    return ["-c", JSON.stringify({ version: lososSemver() })];
  }

  async buildWithRetries(): Promise<boolean> {
    const config = await this.versionConfig();
    for (let attempt = 1; attempt <= Tries.Count; attempt += 1) {
      const built = await Bun.$`bunx @tauri-apps/cli@2.13.0 android build ${this.args} ${config}`.nothrow();
      if (built.exitCode === 0) return true;
      console.log(`::warning::the APK build failed (attempt ${attempt}/${Tries.Count})`);
      await Bun.sleep(attempt * Tries.PauseSeconds * 1000);
      await Bun.$`./gradlew --refresh-dependencies --no-configuration-cache help`.cwd("src-tauri/gen/android").nothrow();
    }
    return false;
  }
}

if (!(await new ApkBuild((Bun.env.APK_ARGS ?? "").split(/\s+/).filter(Boolean), Bun.env.APK_VERSION ?? "").buildWithRetries())) {
  throw new Error(`the APK build failed ${Tries.Count} times`);
}
