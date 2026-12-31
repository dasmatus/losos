/* Which screen a presentation goes to (src/cloud/office/present/screens.ts):
 * the one people watch is never the laptop's own, and a window under
 * Wayland is known by the place it claims. */

import assert from './assert.ts';
import { audienceScreen, choosesScreens, speakerScreen, type ScreenSeen } from '../src/cloud/office/present/screens.ts';

const seen = (label: string, left: number, width: number, height: number, rest: Partial<ScreenSeen> = {}): ScreenSeen => ({
  label,
  left,
  width,
  height,
  top: 0,
  isInternal: false,
  isPrimary: false,
  availLeft: left,
  availTop: 0,
  availWidth: width,
  availHeight: height,
  devicePixelRatio: 1,
  ...rest,
});
const on = (currentScreen: ScreenSeen, ...others: ScreenSeen[]) => ({ screens: [currentScreen, ...others], currentScreen });
const at = (userAgent: string, screenX: number) => ({ navigator: { userAgent }, screenX, screenY: 0 }) as unknown as Window;

const laptop = seen('Built-in display', 0, 1920, 1080, { isInternal: true, isPrimary: true, devicePixelRatio: 2 });
const projector = seen('Projector', 1920, 1280, 720);
assert.equal(audienceScreen(on(laptop, projector)), projector, 'a small projector still beats a sharp laptop');
assert.equal(speakerScreen(on(laptop, projector), projector), laptop);

const panel = seen('eDP-1', 0, 1920, 1080);
const monitor = seen('HDMI-A-1', 1920, 2560, 1440, { isPrimary: true });
assert.equal(audienceScreen(on(panel, monitor)), monitor, 'the panel is known by its connector');
assert.equal(speakerScreen(on(panel, monitor), monitor), panel);

const small = seen('A', 0, 1920, 1080, { isPrimary: true });
const big = seen('B', 1920, 2560, 1440);
assert.equal(audienceScreen(on(small, big)), big, 'the bigger of two monitors');
const twin = seen('C', 1920, 1920, 1080);
assert.equal(audienceScreen(on(small, twin)), twin, 'of two alike, the one that is not the primary');

assert.equal(choosesScreens(on(big, small), at('X11; Linux x86_64', 0)), false, 'at 0, 0 on a screen that starts elsewhere');
assert.equal(choosesScreens(on(big, small), at('X11; Linux x86_64', 1920)), true);
assert.equal(choosesScreens(on(big, small), at('Windows NT 10.0', 0)), true);

console.log('present-screens: ok');
