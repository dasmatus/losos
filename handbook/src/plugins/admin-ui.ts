import path from 'node:path';
import tailwindcss from '@tailwindcss/postcss';
import type {LoadContext, Plugin, PostCssOptions} from '@docusaurus/types';

/* Point the handbook at the admin UI's own components.
 *
 * The sidebar is not a lookalike: the pages import the React components from
 * admin-ui/app/src directly, so a change there reaches both surfaces. The
 * alias for "@/lib/site" comes first and is exact: that one module has a
 * handbook stand-in, because the admin UI routes through react-router and
 * the handbook must not. Every other "@/..." name resolves inside
 * admin-ui/app/src.
 *
 * The second half is the styling. The admin components are Tailwind, and
 * their theme lives in styles/theme.css; src/css/ported.css imports it and
 * asks Tailwind to scan the component and library folders. This plugin adds
 * the Tailwind PostCSS step to Docusaurus's own chain; no preflight is
 * included, so Infima keeps ownership of the handbook's base styles. */
export default function adminUi(context: LoadContext): Plugin {
  const siteDir = context.siteDir;
  return {
    name: 'losos-admin-ui',
    configureWebpack() {
      return {
        resolve: {
          alias: {
            '@/lib/site': path.resolve(siteDir, 'src/lib/site.tsx'),
            '@': path.resolve(siteDir, '../admin-ui/app/src'),
          },
          // Dependencies come from the handbook's own install, not from a
          // second tree beside the admin UI.
          modules: [path.resolve(siteDir, 'node_modules'), 'node_modules'],
        },
      };
    },
    configurePostCss(options: PostCssOptions): PostCssOptions {
      options.plugins.push(tailwindcss());
      return options;
    },
  };
}
