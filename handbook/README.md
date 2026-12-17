# The LosOS handbook

The owner's manual for a LosOS box, built with [Docusaurus](https://docusaurus.io/).

It is published twice from this one source:

- at <https://losos.dasmat.us> by `.github/workflows/handbook.yml` on every
  push to `main`;
- on every box at `http://<box>/handbook/`, built by `nix/packages.nix`
  (`losos-handbook`) and served by nginx (`modules/containers.nix`), so the
  manual is readable when only the local network is.

```sh
bun install --frozen-lockfile --ignore-scripts
bun run start                     # live preview at http://localhost:3000
bun run build                     # the public site, into build/
LOSOS_HANDBOOK_BASE=/handbook/ bun run build   # what the box serves
bun run typecheck
```

The public site opens on a landing page, `src/pages/index.tsx`, and moves
the Welcome page to `/welcome`. The box's copy has no landing page and keeps
the Welcome page at its root (`docusaurus.config.ts` decides by the base).
Its strings are `losos.home.*` in each locale's `code.json`.

Pages live in `docs/`; the sidebar is generated from the folder tree, with
`_category_.json` naming each folder. `onBrokenLinks` is `throw`, so a dead
link fails the build. Translations go in `i18n/<locale>/`; see the handbook's
own "For developers" page for the two commands.

The layout is the LosOS web UI's own: `src/theme/Layout` puts the pages in
the admin UI's sidebar (`admin-ui/app/src/components/ui/sidebar.tsx`, a
bottom drawer and bottom bar on phones), and the palette, type and radii
are its `tokens.css` and `theme.css`. `src/plugins/web-ui.ts` lets the
handbook import those files as `@/…` and builds Tailwind for them;
`src/web-ui/` holds the three small adapters (links, locale, strings) the
components expect from the admin UI. Change a component or a colour there
and the handbook moves with it.

Docusaurus runs on Bun's runtime (`bunx --bun`), not Node. After changing
the root `bun.lock` (one Bun workspace for every frontend package), refresh
the node_modules `outputHash` in `nix/bun-deps.nix`
(`python3 .github/scripts/fix-hashes.py`).
