import {clamp, smooth, span} from './math';

/* When things happen in the river, as pure arithmetic: the scene reads it as
 * the page scrolls, and the build reads it for browsers without scripts
 * (src/plugins/no-js/). */

/** The story takes the first part of the scroll, the flood the rest. */
export const storyAt = (at: number): number => clamp(at / 0.78);

export const floodAt = (at: number): number => span(at, 0.81, 0.885);

/** How far the camera has climbed from the sea to the lake. */
export const climbAt = (story: number): number => smooth(span(story, 0.56, 0.7));

/** How far a middling window's camera hangs back at the end, clear of the words. */
export const backAt = (story: number): number => 190 * span(story, 0.86, 1);

/** The camera's height at sea and at the lake, on a wide window and a tall one. */
export const heights = {sea: 285, wideLake: 10, tallLake: -160};
