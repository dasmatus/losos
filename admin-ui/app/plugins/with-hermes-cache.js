/* Expo config plugin: Hermes' iOS tarballs, cached before `pod install`.
 *
 * The dev-client iOS lane (ci.yml's `pod install`) resolves hermes-engine
 * against Maven Central, whose react-native-artifacts coordinates redirect to
 * https://repo.reactnative.dev. Two reads happen there: the podspec's
 * `release_artifact_exists` probe, and the tarball downloads themselves. When
 * either returns a non-200 the podspec decides the artifact does not exist
 * and falls back to `BUILD_FROM_GITHUB_MAIN`, which fails on the runner (the
 * run of 2026-12-05 22:25: after `Fetching podspec for 'fast_float'`, with the
 * same tree that had passed 52 minutes earlier). The failure is a network
 * flake, not a dependency one, so nothing in the lockfile can stop it.
 *
 * At prebuild time this plugin converges both debug and release tarballs into
 * a Maven-shaped local mirror under ios/.hermes-maven/maven2, retrying across
 * mirrors. It then points React Native's own override at that mirror:
 * hermes-utils.rb honours ENTERPRISE_REPOSITORY ("the mirror's structure must
 * be the same of the Maven repo") and treats a `file:` URL as an existing
 * artifact (hermes_artifact_exists short-circuits for `file:`), so the podspec
 * keeps its DOWNLOAD_PREBUILD_RELEASE_TARBALL source type — including the
 * build-time swap to the release tarball — but every read is local.
 *
 * The Podfile only takes the mirror when both files are present, so a
 * prefetch that lost the network race leaves the upstream behaviour exactly
 * as it was instead of failing a step that used to work.
 */

import { withDangerousMod, withPodfile } from "expo/config-plugins.js";
import { createRequire } from "node:module";
import { existsSync, mkdirSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const MARKER = "lososHermesMirror";
const ARTIFACTS = "com/facebook/react/react-native-artifacts";

/* repo.reactnative.dev is where repo1.maven.org redirects the RN artifacts;
 * the Google mirror is Maven Central's own replica. The first two attempts on
 * every mirror cover a reset or a 5xx, the mirrors cover a wider outage. */
const MAVEN_MIRRORS = [
  "https://repo.reactnative.dev/maven2",
  "https://repo1.maven.org/maven2",
  "https://maven-central.storage-download.googleapis.com/maven2",
];
const ATTEMPTS_PER_MIRROR = 2;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/* ReactNativePodsUtils.core_version_for_tv_version, mirrored: the tvOS fork's
 * package version carries a suffix ("0.81.5-2") while the Maven coordinates
 * use the upstream core ("0.81.5"). */
function coreVersion(version) {
  const match = /^(.+)-(.+)$/.exec(version);
  if (!match) return version;
  const rc = /0rc(\d+)/.exec(match[2]);
  return rc ? `${match[1]}-rc.${rc[1]}` : match[1];
}

function artifactPath(core, buildType) {
  return `${ARTIFACTS}/${core}/react-native-artifacts-${core}-hermes-ios-${buildType}.tar.gz`;
}

async function fetchArtifact(url) {
  const response = await fetch(url, { signal: AbortSignal.timeout(60_000) });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  const body = Buffer.from(await response.arrayBuffer());
  // A Maven error page can still answer 200 on a misconfigured mirror.
  if (body.length < 1024 * 1024 || body[0] !== 0x1f || body[1] !== 0x8b) {
    throw new Error(`not a gzip tarball (${body.length} bytes)`);
  }
  return body;
}

async function cacheArtifact(relativePath, destination) {
  if (existsSync(destination)) return true;
  for (const mirror of MAVEN_MIRRORS) {
    for (let attempt = 1; attempt <= ATTEMPTS_PER_MIRROR; attempt++) {
      try {
        const body = await fetchArtifact(`${mirror}/${relativePath}`);
        mkdirSync(dirname(destination), { recursive: true });
        // Write beside the target first: a killed prebuild must not leave a
        // partial tarball that the Podfile would then trust.
        const partial = `${destination}.part`;
        writeFileSync(partial, body);
        renameSync(partial, destination);
        console.log(`[hermes-cache] cached ${relativePath} from ${mirror}`);
        return true;
      } catch (error) {
        console.warn(
          `[hermes-cache] ${mirror} attempt ${attempt}: ${error.message}`,
        );
        if (attempt < ATTEMPTS_PER_MIRROR) await sleep(1_000 * attempt);
      }
    }
  }
  return false;
}

function context(modConfig) {
  const projectRoot = modConfig.modRequest.projectRoot;
  const requireFromApp = createRequire(join(projectRoot, "package.json"));
  const packageJson = requireFromApp("react-native/package.json");
  return {
    core: coreVersion(packageJson.version),
    iosRoot: modConfig.modRequest.platformProjectRoot,
  };
}

function withHermesCache(config) {
  config = withDangerousMod(config, [
    "ios",
    async (modConfig) => {
      try {
        const { core, iosRoot } = context(modConfig);
        for (const buildType of ["debug", "release"]) {
          const relativePath = artifactPath(core, buildType);
          const destination = join(
            iosRoot,
            ".hermes-maven",
            "maven2",
            relativePath,
          );
          if (!(await cacheArtifact(relativePath, destination))) {
            console.warn(
              `[hermes-cache] no mirror served ${relativePath}; leaving Hermes to pod install`,
            );
            return modConfig;
          }
        }
      } catch (error) {
        console.warn(`[hermes-cache] skipped: ${error.message}`);
      }
      return modConfig;
    },
  ]);

  return withPodfile(config, (modConfig) => {
    let core;
    try {
      ({ core } = context(modConfig));
    } catch (error) {
      console.warn(`[hermes-cache] Podfile left alone: ${error.message}`);
      return modConfig;
    }
    if (modConfig.modResults.contents.includes(MARKER)) return modConfig;

    const debug = artifactPath(core, "debug");
    const release = artifactPath(core, "release");
    const block = `# ${MARKER}: Hermes tarballs prefetched by
# plugins/with-hermes-cache.js. hermes-utils.rb reads ENTERPRISE_REPOSITORY as
# a Maven-layout mirror and treats file: URLs as present artifacts, so pod
# install resolves hermes-engine without touching the network. Only set when
# both tarballs made it, otherwise the upstream Maven path stays in charge.
_losos_hermes_mirror = File.expand_path(
  ".hermes-maven/maven2",
  File.dirname(File.expand_path(__FILE__)),
)
_losos_hermes_debug = File.join(_losos_hermes_mirror, "${debug}")
_losos_hermes_release = File.join(_losos_hermes_mirror, "${release}")
if File.exist?(_losos_hermes_debug) && File.exist?(_losos_hermes_release)
  ENV["ENTERPRISE_REPOSITORY"] ||= "file://#{_losos_hermes_mirror}"
end

`;
    modConfig.modResults.contents = block + modConfig.modResults.contents;
    return modConfig;
  });
}

export default withHermesCache;
