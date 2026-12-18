import {themes as prismThemes} from 'prism-react-renderer';
import type * as Preset from '@docusaurus/preset-classic';

/* The handbook's look, for docusaurus.config.ts: the colour mode, the
 * sidebar, the top bar and footer laid out like the admin UI's, and code
 * highlighting. */
export const themeConfig = {
  image: 'img/losos.png',
  colorMode: {
    respectPrefersColorScheme: true,
  },
  docs: {
    sidebar: {
      // No hide button under the menu: the page is 72rem wide at most and
      // the panel is part of its shape, as the SPA's is.
      hideable: false,
      autoCollapseCategories: false,
    },
  },
  navbar: {
    // The admin UI puts its logo beside a chip naming the box; here the
    // chip names the handbook (custom.css draws .navbar__title as that chip).
    title: 'Handbook',
    logo: {
      alt: 'LosOS',
      src: 'img/losos.png',
    },
    // No page links in the bar: the SPA's TopBar carries none (its
    // navigation is the sidebar), so the chapters are reached from the
    // sidebar here too. Right-hand side, in the SPA's order: the language
    // picker, the three-way theme control, and a plain text link where the
    // SPA has "Sign out".
    items: [
      {type: 'localeDropdown', position: 'right'},
      {
        href: 'https://github.com/dasmatus/losos',
        label: 'GitHub',
        position: 'right',
      },
    ],
  },
  footer: {
    style: 'light',
    links: [
      {
        title: 'This handbook',
        items: [
          {label: 'Getting started', to: '/start/what-is-losos'},
          {label: 'Types of setup', to: '/types'},
          {label: 'When something goes wrong', to: '/troubleshooting'},
        ],
      },
      {
        title: 'For developers',
        items: [
          {label: 'In depth', to: '/in-depth'},
          {label: 'Source', href: 'https://github.com/dasmatus/losos'},
          {label: 'Releases', href: 'https://github.com/dasmatus/losos/releases'},
        ],
      },
    ],
    copyright: `LosOS. Every box serves this handbook at /handbook/, with or without the internet.`,
  },
  prism: {
    theme: prismThemes.github,
    darkTheme: prismThemes.dracula,
    additionalLanguages: ['bash', 'nix', 'powershell', 'json'],
  },
} satisfies Preset.ThemeConfig;
