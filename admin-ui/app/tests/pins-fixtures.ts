/* The box the pin checks (pins.browser.ts) stub: its settings, apps,
 * LosOS Cloud folders, repositories and tracker, and the pins it holds. */

export const SETTINGS = {
  sharingMyStorage: false,
  hostName: 'mattbox',
  gpuEnable: false,
  proxyEnable: false,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: '23:00',
  computeWindowEnd: '07:00',
  hardeningApparmor: false,
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};

export const PINNED: Pin[] = [
  { kind: 'tile', app: 'photos' },
  { kind: 'file', id: 42, path: '/Documents/plan.pdf', folder: false },
  { kind: 'repo', owner: 'notshared', name: 'site' },
  { kind: 'app', release: 'jellyfin' },
];

export const APPS = {
  available: true,
  apps: [
    {
      release: 'jellyfin',
      kind: 'compose',
      title: null,
      runAs: 'notshared',
      frontPort: 30001,
      appPort: 8096,
      phase: 'running',
      message: null,
      updatedAt: 0,
    },
  ],
};

export const FOLDERS: Record<string, { name: string; path: string; id: number; folder: boolean; size: number }[]> = {
  '/': [
    { name: 'Documents', path: '/Documents', id: 10, folder: true, size: 4096 },
    { name: 'Photos', path: '/Photos', id: 11, folder: true, size: 900000 },
    { name: 'notes.md', path: '/notes.md', id: 12, folder: false, size: 812 },
  ],
  '/Documents': [
    { name: 'Tax', path: '/Documents/Tax', id: 20, folder: true, size: 1000 },
    { name: 'plan.pdf', path: '/Documents/plan.pdf', id: 42, folder: false, size: 120000 },
    { name: 'budget.ods', path: '/Documents/budget.ods', id: 43, folder: false, size: 9000 },
  ],
};

export const REPOS = {
  available: true,
  repos: [
    { owner: 'notshared', name: 'losos-config', private: true, description: "This box's NixOS configuration." },
    { owner: 'notshared', name: 'site', private: false, description: 'My web page' },
  ],
};

// LosOS Repos's tracker, which the page asks as the person signed in, not
// through lososd: names for issue and project pins, and the issue search.
export const ISSUES = [
  { key: 'WEB-12', title: 'Dark mode for the photo grid', state: { name: 'In progress', category: 'started' } },
  { key: 'WEB-7', title: 'Share links expire', state: { name: 'Todo', category: 'unstarted' } },
];
export const PROJECTS = [{ key: 'WEB', name: 'Website' }];

export type Pin =
  | { kind: 'tile'; app: string }
  | { kind: 'app'; release: string }
  | { kind: 'file'; id: number; path: string; folder: boolean }
  | { kind: 'repo'; owner: string; name: string }
  | { kind: 'issue'; key: string }
  | { kind: 'project'; key: string };
