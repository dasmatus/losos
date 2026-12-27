import { expect, test } from 'bun:test';

import {
  isEndOfLife,
  isNewer,
  newestSupportedBranch,
  referencesRuntime,
  replaceRuntimeVersion,
  runtimeBranches,
} from './flatpak-runtime';

test('runtimeBranches keeps stable x86_64 Platform branches only', () => {
  const branches = runtimeBranches([
    'runtime/org.freedesktop.Platform/x86_64/21.08',
    'runtime/org.freedesktop.Platform/x86_64/22.08',
    'runtime/org.freedesktop.Platform/x86_64/22.08',
    'runtime/org.freedesktop.Platform/aarch64/22.08',
    'runtime/org.freedesktop.Sdk/x86_64/22.08',
    'runtime/org.freedesktop.Platform/x86_64/1.6',
    'app/org.example.App/x86_64/stable',
  ]);
  expect(branches.sort()).toEqual(['21.08', '22.08']);
});

test('newestSupportedBranch chooses a newer supported branch', () => {
  expect(isNewer('22.08', '21.08')).toBe(true);
  expect(isNewer('21.08', '21.08')).toBe(false);
  expect(isNewer('20.08', '21.08')).toBe(false);
  expect(
    newestSupportedBranch('21.08', [
      { branch: '20.08', endOfLife: false },
      { branch: '23.08', endOfLife: true },
      { branch: '22.08', endOfLife: false },
    ]),
  ).toBe('22.08');
});

test('newestSupportedBranch never downgrades or proposes an EOL branch', () => {
  expect(
    newestSupportedBranch('22.08', [
      { branch: '21.08', endOfLife: false },
      { branch: '22.08', endOfLife: true },
    ]),
  ).toBeNull();
  expect(
    newestSupportedBranch('22.08', [
      { branch: '23.08', endOfLife: true },
      { branch: '24.08', endOfLife: true },
    ]),
  ).toBeNull();
});

test('isEndOfLife reads the remote-info status line', () => {
  expect(isEndOfLife('Branch: 24.08\nEnd-of-life: no longer supported\n')).toBe(true);
  expect(isEndOfLife('Branch: 22.08\nCommit: abc\n')).toBe(false);
});

test('replaceRuntimeVersion changes standalone versions only', () => {
  expect(replaceRuntimeVersion('x86_64/20.08 and 20.08\n', '20.08', '21.08')).toBe(
    'x86_64/21.08 and 21.08\n',
  );
  expect(replaceRuntimeVersion('2020.08 120.08 20.08.1\n', '20.08', '21.08')).toBe(
    '2020.08 120.08 20.08.1\n',
  );
});

test('referencesRuntime covers the pin, scripts, workflow and docs', () => {
  const pin = 'packaging/app-repos/flatpak/runtime-version';
  expect(referencesRuntime(pin, pin)).toBe(true);
  expect(referencesRuntime('packaging/app-repos/scripts/build-flatpak.sh', pin)).toBe(true);
  expect(referencesRuntime('.github/workflows/app-repos.yml', pin)).toBe(true);
  expect(referencesRuntime('docs/app-repos.md', pin)).toBe(true);
  expect(referencesRuntime('packaging/unrelated/file.ts', pin)).toBe(false);
});
