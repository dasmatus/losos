/* What the stubbed box answers in the tour's browser checks
 * (tour.browser.ts, tour-people.browser.ts): its settings, and one answer
 * per feature the tour asks about (src/tour/features.ts), with the step
 * titles each kind of box should show. */

import type { Route } from 'playwright';

export const TOKEN = 'a'.repeat(64);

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

export const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* What a box with every feature answers, one answer per feature. */
export const ME = { name: 'matus', displayName: 'Matus', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], standalone: false };
export type Option = ReturnType<typeof option>;
export const option = (name: string, current: boolean) => ({ name, group: name.split('.')[0], editor: { kind: 'bool' }, nixType: 'boolean', description: '', default: false, defaultText: null, current, danger: false, fixed: null, readOnly: false, set: null });
export const options = (...rows: Option[]) => ({ available: true, version: 1, options: rows, stray: [], excluded: {} });
export const DOMAINS = { available: true, eligible: true, reason: null, target: null, addresses: [], max_domains: 3, domains: [], names: ['mattbox.boxes.losos.dasmat.us'], wallet: null };
export const FULL = {
  me: { ...ME, standalone: true, shared: ['chat'], picture: null },
  options: options(option('office.enable', true), option('inference.lend.enable', false), option('builder.enable', true)),
  domains: DOMAINS,
  repos: true,
};
/* Someone who uses the box without running it. */
export const EVA = { name: 'eva', displayName: 'Eva', groups: ['losos-account'], admin: false, spareKey: false, sections: ['account'], standalone: true, shared: ['chat'], picture: null, role: 'member' };
export const MEMBER = [
  'Welcome to this box',
  'Write together',
  'Keep your code in Repos',
  'Chat and calls',
  'Put a face to your name',
  'One sign-in for every app',
  'Find this tour again',
];
export const STOCK = ['Your apps, on your box', 'Add more apps', 'See where the space goes', 'Lend it while you sleep', 'It updates itself at night', 'Find this tour again'];
export const ALL = [
  'Your apps, on your box',
  'Add more apps',
  'Write together',
  'Keep your code in Repos',
  'See where the space goes',
  'Lend it while you sleep',
  'Lend memory to AI models',
  'Chat and calls',
  "Get paid at this box's name",
  'Describe a widget, get a widget',
  'Put a face to your name',
  'Bring your people',
  'It updates itself at night',
  'Find this tour again',
];
