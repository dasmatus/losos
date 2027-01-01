import { SHELL_ME } from './harness.ts';

/** Signed in to a box with LosOS Login, so with an account of their own. */
export const person = { ...SHELL_ME, standalone: true };

const { name, displayName } = person;

/** What a box answers for that person's account page, by path. The LosOS app
 *  has its own rows on syncing there. */
export const accountRoutes: Record<string, unknown> = {
  '/api/account': {
    name,
    displayName,
    email: '',
    factors: { app: false, passkeys: [] },
    passwordSetAt: 1_700_000_000,
    passwordExpiresAt: null,
    rules: { twoFactor: false, passwordDays: 0 },
    locked: [],
  },
  [`/api/profiles/${name}`]: { name, displayName, pronouns: '', about: '', accent: 'teal', accentChosen: false, picture: null, banner: null },
  '/api/settings': { hostName: 'mattbox', computeWindowStart: '23:00', computeWindowEnd: '07:00' },
  '/auth/api/user/factors': { status: 'OK', data: { app: null, passkeys: [], appAvailable: true } },
};
