import { afterAll, beforeEach, expect, test } from "bun:test";
import { $ } from "bun";

const sum = "a".repeat(64);
const registry = "https://ghcr.io/v2/dasmatus/losos-demo-qcow2";
const root = (await $`mktemp -d`.text()).trim();
afterAll(async () => {
  await $`rm -rf ${root}`.quiet();
});
beforeEach(async () => {
  await $`rm -rf ${root} && mkdir -p ${root}/path`.quiet();
});

const program = "#!/bin/sh\nprintf '%s\\n' \"$0\" \"$@\" > \"$ROOT/asked\"\n";
const programSum = new Bun.CryptoHasher("sha256").update(program).digest("hex");

// curl and wget, as far as the scripts go: a pass (not on the first try), the
// manifest with aria2c in it, the program, and a note of any other address.
function web(out: string, kept: string): string {
  const layers = [{ digest: `sha256:${kept}`, annotations: { "org.opencontainers.image.title": "aria2c" } }];
  return `#!/bin/sh
all="$*"; words="$(printf '%s\\n' "$0" "$@")"; file=-
while [ $# -gt 0 ]; do [ "$1" = ${out} ] && file="$2"; shift; done
[ "$file" = - ] && file=/dev/stdout
case "$all" in
  *ghcr.io/token*) [ -e "$ROOT/tried" ] || { touch "$ROOT/tried"; exit 22; }; echo '{"token":"pass"}' > "$file" ;;
  */manifests/main-x86_64*) echo '${JSON.stringify({ layers })}' > "$file" ;;
  */losos/images/blobs/*) cat "$ROOT/program" > "$file" ;;
  *) echo "$words" > "$ROOT/asked" ;;
esac
`;
}

async function asked(demo: string, url: string, tools: string[], kept = programSum): Promise<string[]> {
  await Bun.write(`${root}/program`, program);
  await Bun.write(`${root}/path/aria2c`, program);
  await Bun.write(`${root}/path/curl`, web("-o", kept));
  await Bun.write(`${root}/path/wget`, web("-O", kept));
  await $`chmod +x ${root}/path/aria2c ${root}/path/curl ${root}/path/wget`;
  const script = `set -euo pipefail
    log() { :; }; die() { echo "$*" >&2; exit 1; }
    sha256_file() { sha256sum "$1" | cut -d' ' -f1; }
    have() { case " ${tools.join(" ")} " in *" $1 "*) ;; *) return 1 ;; esac; }
    source ${import.meta.dir}/${demo}/stage2-fetch.sh
    source ${import.meta.dir}/${demo}/stage2-images.sh
    download_file ${url} /images/disk.qcow2 disk.qcow2 ${sum}`;
  await $`bash -c ${script}`.env({ ...Bun.env, ROOT: root, DIR: root, PATH: `${root}/path:${Bun.env.PATH}` });
  return (await Bun.file(`${root}/asked`).text()).trim().split("\n");
}

for (const demo of ["box-edge-box", "edgeless"]) {
  for (const tool of ["aria2c", "curl", "wget"]) {
    // Without a usable aria2c to fetch, curl and wget do the download themselves.
    test(`${demo}: ${tool} asks the registry itself, with a pass`, async () => {
      const words = await asked(demo, registry, tool === "aria2c" ? [tool, "curl"] : [tool], sum);
      expect(words.slice(0, 3)).toEqual([`${root}/path/${tool}`, "--header", "Authorization: Bearer pass"]);
      expect(words.at(-1)).toBe(`${registry}/blobs/sha256:${sum}`);
    });

    test(`${demo}: ${tool} sends no pass to a release file`, async () => {
      const words = await asked(demo, "https://e/gateway.qcow2", [tool], sum);
      expect(words).not.toContain("--header");
      expect(words.at(-1)).toBe("https://e/gateway.qcow2");
    });
  }

  for (const tool of ["curl", "wget"]) {
    test(`${demo}: a missing aria2c is fetched with ${tool} and used`, async () => {
      await $`touch ${root}/tried`;
      const words = await asked(demo, registry, [tool]);
      expect(words[0]).toBe(`${root}/bin/aria2c`);
      expect(words).toContain("16");
      expect(words.at(-1)).toBe(`${registry}/blobs/sha256:${sum}`);
    });
  }
}
