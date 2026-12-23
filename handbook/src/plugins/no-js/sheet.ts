export const here = (path: string): Bun.BunFile => Bun.file(Bun.fileURLToPath(new URL(path, import.meta.url)));

/** Where the sidebar gives way to the bottom bar: phoneLayout() in the web
 * UI's sidebar.tsx. The stylesheets under css/ write it as (--phone). */
const phone =
  '((max-width:767.98px) and (not ((min-width:600px) and (min-aspect-ratio:4/5) and (max-aspect-ratio:5/4))))';

/** A stylesheet that moves only where scrolling can drive it and the reader
 * did not ask for less motion. Elsewhere the still page stays. */
export const moving = (...rules: string[]): string =>
  `@supports (animation-timeline:view()){@media (prefers-reduced-motion:no-preference){${rules
    .join('\n')
    .replaceAll('(--phone)', phone)}}}`;
