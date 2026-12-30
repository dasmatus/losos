/// <reference types="bun" />
import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';
import {themeConfig} from './theme-config';

// Docusaurus's second CSS minifier (clean-css) cannot read @starting-style
// and breaks the rules around it, the search popup's among them.
Bun.env.USE_SIMPLE_CSS_MINIFIER = 'true';

/* The LosOS handbook: the owner's manual for a box, written so it can be read
 * from the local network alone.
 *
 * The same source builds twice:
 *
 *   - the public site at https://losos.dasmat.us (GitHub Pages, deployed by
 *     .github/workflows/handbook.yml), with baseUrl "/";
 *   - the copy every box serves itself at http://<box>/handbook/, built by
 *     handbook/package.nix (losos-handbook) and served by nginx from
 *     modules/containers.nix, with baseUrl "/handbook/".
 *
 * The two differ in these two environment variables and in what sits at the
 * root. The public site opens on a landing page (src/pages/index.tsx) that
 * says what LosOS is to someone who has never seen a box, and its Welcome
 * page moves to /welcome. On the box the root stays the Welcome page and
 * there is no landing page: the reader there already owns the box, and the
 * About pane's "Handbook" link should open the manual, not an advert for it.
 * Everything else, the search index included, is static: a box has no
 * internet to promise and the manual is most needed exactly when nothing
 * else answers.
 *
 * This runs on Bun at build time: no browser APIs, no JSX here. */
const url = Bun.env.LOSOS_HANDBOOK_URL ?? 'https://losos.dasmat.us';
const baseUrl = Bun.env.LOSOS_HANDBOOK_BASE ?? '/';
// The box's copy is the only build under another base (handbook/package.nix).
const landing = baseUrl === '/';

const config: Config = {
  title: 'LosOS handbook',
  tagline: 'A box for your files that looks after itself',
  favicon: 'img/losos.png',

  future: {
    v4: true,
    // The v4 flags would turn the Rspack-based "faster" bundler on, which
    // needs @docusaurus/faster and its native binaries. The default webpack
    // build is slower by a minute and has no native dependency, which is
    // what lets the same source build inside the Nix sandbox on the box.
    faster: false,
  },

  url,
  baseUrl,
  // The newest release with an installer ISO (scripts/iso-release.ts), for
  // the front page's download buttons.
  customFields: {isoRelease: Bun.env.LOSOS_ISO_RELEASE},

  organizationName: 'dasmatus',
  projectName: 'losos',

  // A link that goes nowhere is a bug in a manual, not a warning.
  onBrokenLinks: 'throw',
  onBrokenAnchors: 'throw',
  markdown: {
    hooks: {
      onBrokenMarkdownLinks: 'throw',
    },
    // On the public site the landing page takes /, so the docs page that
    // claims it (docs/index.md, and any translation of it) moves aside.
    // Keyed on the slug rather than the file, so a translated copy follows.
    parseFrontMatter: async (params) => {
      const result = await params.defaultParseFrontMatter(params);
      if (landing && result.frontMatter.slug === '/') {
        result.frontMatter.slug = '/welcome';
      }
      return result;
    },
  },

  // Every page has a Slovak and a German copy (see
  // docs/reference/for-developers.md, "Translating"). A locale without a
  // translated page would show the English page under its own chrome.
  i18n: {
    defaultLocale: 'en',
    locales: ['en', 'sk', 'de'],
    localeConfigs: {
      en: {label: 'English', htmlLang: 'en'},
      sk: {label: 'Slovenčina', htmlLang: 'sk'},
      de: {label: 'Deutsch', htmlLang: 'de'},
    },
  },

  presets: [
    [
      'classic',
      {
        docs: {
          // The docs sit at the root, beside the landing page rather than
          // under it, so every address is short enough to read off a screen.
          routeBasePath: '/',
          sidebarPath: './sidebars.ts',
          editUrl: 'https://github.com/dasmatus/losos/tree/main/handbook/',
          showLastUpdateTime: false,
        },
        blog: false,
        // src/pages holds only the landing page, which the box leaves out.
        pages: landing ? {} : false,
        theme: {
          customCss: './src/css/custom.css',
        },
      } satisfies Preset.Options,
    ],
  ],

  // Marks a browser that runs scripts before the first paint, so it never sees
  // the controls made for one without them (src/css/plain.css).
  headTags: [
    {
      tagName: 'script',
      attributes: {},
      innerHTML: "document.documentElement.setAttribute('data-hb-js', '')",
    },
  ],

  // Every page's title and address for the search page without JavaScript.
  // The no-js one gives a browser without it the sidebar's controls and the
  // landing pages' motion.
  plugins: ['./src/plugins/page-list.ts', './src/plugins/web-ui.ts', ['./src/plugins/no-js/index.ts', {landing}]],

  themes: [
    [
      // Offline full-text search: a lunr index built into the bundle, so the
      // search works on a box that cannot reach the internet. Algolia would
      // not. The popup is the web UI's (src/search/), which has its own keys;
      // of this package's pages only /search is used.
      '@easyops-cn/docusaurus-search-local',
      {
        hashed: true,
        searchBarShortcut: false,
        docsRouteBasePath: '/',
        indexBlog: false,
        language: ['en', 'de'],
        highlightSearchTermsOnTargetPage: true,
      },
    ],
  ],

  themeConfig,
};

export default config;
