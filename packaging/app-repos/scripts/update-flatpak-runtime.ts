/* Bumps the pinned Freedesktop runtime when Flathub has a newer supported
 * stable branch, updating every file that names the old version. */

import {
  isEndOfLife,
  isNewer,
  newestSupportedBranch,
  referencesRuntime,
  replaceRuntimeVersion,
  runtimeBranches,
  type RuntimeBranch,
} from './flatpak-runtime';

const pinPath = 'packaging/app-repos/flatpak/runtime-version';

function decode(bytes: Uint8Array): string {
  return new TextDecoder().decode(bytes);
}

function run(args: string[]): string {
  const result = Bun.spawnSync(args, { stdout: 'pipe', stderr: 'pipe' });
  const stderr = decode(result.stderr).trim();
  if (result.exitCode !== 0) {
    throw new Error(`${args.join(' ')} failed (${result.exitCode}): ${stderr}`);
  }
  return decode(result.stdout);
}

function flatpak(args: string[]): string {
  return run(['flatpak', args[0] ?? '', '--user', ...args.slice(1)]);
}

async function readPin(): Promise<string> {
  const current = (await Bun.file(pinPath).text()).trim();
  if (!/^\d{2}\.\d{2}$/.test(current)) {
    throw new Error(`${pinPath} does not hold a runtime branch: ${current}`);
  }
  return current;
}

function flatpakBranches(current: string): RuntimeBranch[] {
  const refs = flatpak([
    'remote-ls',
    '--all',
    '--runtime',
    '--columns=ref',
    'flathub',
  ]).split('\n');
  return runtimeBranches(refs)
    .filter((branch) => isNewer(branch, current))
    .map((branch) => ({
      branch,
      endOfLife: isEndOfLife(
        flatpak([
          'remote-info',
          'flathub',
          `runtime/org.freedesktop.Platform/x86_64/${branch}`,
        ]),
      ),
    }));
}

function trackedFiles(): string[] {
  const listed = run(['git', 'ls-files', '--cached', '--others', '--exclude-standard', '-z']);
  return listed.split('\0').filter(Boolean);
}

async function bumpFiles(current: string, target: string): Promise<string[]> {
  const changed: string[] = [];
  for (const path of trackedFiles()) {
    if (!referencesRuntime(path, pinPath)) continue;
    const file = Bun.file(path);
    if (!(await file.exists())) continue;
    const bytes = new Uint8Array(await file.arrayBuffer());
    if (bytes.subarray(0, 8192).includes(0)) continue;
    const before = decode(bytes);
    const after = replaceRuntimeVersion(before, current, target);
    if (after === before) continue;
    await Bun.write(path, after);
    changed.push(path);
  }
  return changed;
}

async function output(key: string, value: string): Promise<void> {
  const path = Bun.env.GITHUB_OUTPUT;
  if (path === undefined || path === '') return;
  const file = Bun.file(path);
  const existing = (await file.exists()) ? await file.text() : '';
  const prefix = existing === '' || existing.endsWith('\n') ? existing : `${existing}\n`;
  await Bun.write(path, `${prefix}${key}=${value}\n`);
}

async function main(): Promise<void> {
  const current = await readPin();
  const target = newestSupportedBranch(current, flatpakBranches(current));
  if (target === null) {
    console.log(`Flatpak runtime is current at ${current}`);
    await output('changed', 'false');
    return;
  }
  const changed = await bumpFiles(current, target);
  if (changed.length === 0) {
    throw new Error(`no file names the current Flatpak runtime ${current}`);
  }
  console.log(`Flatpak runtime ${current} -> ${target}`);
  for (const path of changed) console.log(`  updated ${path}`);
  await output('changed', 'true');
  await output('old', current);
  await output('new', target);
}

if (import.meta.main) await main();
