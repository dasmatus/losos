/* Pure helpers for the pinned Freedesktop runtime version and its updates. */

export type RuntimeBranch = {
  branch: string;
  endOfLife: boolean;
};

const runtimeRef = /^runtime\/org\.freedesktop\.Platform\/x86_64\/(\d{2}\.\d{2})$/;

export function runtimeBranches(refs: string[]): string[] {
  const found = new Set<string>();
  for (const ref of refs) {
    const match = runtimeRef.exec(ref.trim());
    if (match?.[1] !== undefined) found.add(match[1]);
  }
  return [...found];
}

function branchNumber(branch: string): number | null {
  const match = /^(\d{2})\.(\d{2})$/.exec(branch);
  if (match === null) return null;
  return Number(match[1]) * 100 + Number(match[2]);
}

export function isNewer(candidate: string, current: string): boolean {
  const left = branchNumber(candidate);
  const right = branchNumber(current);
  return left !== null && right !== null && left > right;
}

export function isEndOfLife(info: string): boolean {
  return /^End-of-life:/im.test(info);
}

export function newestSupportedBranch(current: string, available: RuntimeBranch[]): string | null {
  const newer = available
    .filter(({ branch }) => isNewer(branch, current))
    .sort((left, right) => (branchNumber(right.branch) ?? 0) - (branchNumber(left.branch) ?? 0));
  for (const candidate of newer) {
    if (!candidate.endOfLife) return candidate.branch;
  }
  return null;
}

export function replaceRuntimeVersion(text: string, from: string, to: string): string {
  const escaped = from.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return text.replace(new RegExp(`(?<![0-9.])${escaped}(?![0-9.])`, 'g'), to);
}

export function referencesRuntime(path: string, pin: string): boolean {
  if (path === pin) return true;
  return (
    path.startsWith('packaging/app-repos/') ||
    path.startsWith('docs/') ||
    path.startsWith('.github/workflows/')
  );
}
