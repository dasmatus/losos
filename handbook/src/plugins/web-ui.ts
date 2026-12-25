import tailwind from '@tailwindcss/postcss';
import type {Plugin} from '@docusaurus/types';

/* The handbook draws its frame with the LosOS web UI's own components
 * (admin-ui/app/src/components/ui/: the sidebar, its phone sheet, the
 * bottom bar, the toggle group) and its search popup (src/palette/), imported where they live rather than
 * copied, so the two cannot drift apart.
 *
 * Those files import each other as `@/…`, the SPA's alias for its src/.
 * Three of them are the SPA's own app state (its router links, its message
 * catalogue and the language store); here they resolve to the handbook's
 * adapters in src/web-ui/, which answer the same calls from Docusaurus.
 * Every package the components need resolves the way the handbook's own
 * imports do (its node_modules, else the workspace's hoisted one at the
 * root), so React is one copy whatever the SPA has installed.
 *
 * PostCSS gets Tailwind, which reads the components' classes and the
 * SPA's theme (src/css/web-ui.css). Runs at build time on Bun. */
export default async function webUi(): Promise<Plugin> {
  const at = (relative: string): string => Bun.fileURLToPath(new URL(relative, import.meta.url));
  const site = at('../../');
  const adminSrc = at('../../../admin-ui/app/src');
  const adapters = at('../web-ui/');
  const shared = [
    'react',
    'react-dom',
    '@base-ui/react',
    '@keyline-icons/react',
    'class-variance-authority',
    'clsx',
    'tailwind-merge',
  ];
  // Where each one is installed: the handbook's own copy, else the root's.
  const dirs = await Promise.all(
    shared.map(async (name) => {
      const own = `${site}node_modules/${name}`;
      return [name, (await Bun.file(`${own}/package.json`).exists()) ? own : `${site}../node_modules/${name}`];
    }),
  );
  return {
    name: 'hb-web-ui',
    configureWebpack() {
      return {
        resolve: {
          alias: {
            '@/lib/site$': `${adapters}site.tsx`,
            '@/lib/i18n$': `${adapters}i18n.ts`,
            '@/lib/i18n-react$': `${adapters}i18n-react.tsx`,
            '@': adminSrc,
            ...Object.fromEntries(dirs),
          },
        },
      };
    },
    configurePostCss(options) {
      options.plugins.unshift(tailwind());
      return options;
    },
  };
}
