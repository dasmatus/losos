/* The handbook's pictures of the admin pages and the wizard, taken from a
 * built dist/ against a stubbed lososd, so every screen shows the current UI
 * and the current logo without a box.
 *
 *   bun run build && bun tests/handbook-screens.ts /tmp/handbook-screens [name]
 *
 * Each entry in SHOTS is one PNG: a path, a box state (the stub's answers),
 * a theme and a locale, and optionally what to click before the picture and
 * which part of the page to keep (`crop`). An entry with `langs` is taken in
 * English, Slovak and German, the last two as <name>-sk and <name>-de, for
 * the handbook's translated pages; its clicks name buttons through the UI's
 * own catalogue (src/i18n), so they find them in every language.
 * The stubbed answers are the shapes tests/*.browser.ts use; nothing here is
 * read by the app in production. A second argument narrows the run to the
 * names that contain it. The PNGs are 2x; the handbook carries them
 * downscaled (handbook/docs/reference/for-developers.md, "Pictures"). */

import type { Page, Route } from "playwright";
import { launch, serve } from "./harness.ts";
import { initSync as initMdx, page as renderMdxPage } from "../src/mdx/pkg/losos_mdx.js";

/* The same wasm renderer the box uses for a changed page's HTML, and the
 * registry of each page's blocks, for shots that stub the pages plugin. */
initMdx({
  module: await Bun.file(new URL("../src/mdx/pkg/losos_mdx_bg.wasm", import.meta.url)).bytes(),
});
const PAGES_REGISTRY = await Bun.file(new URL("../src/pages/blocks.json", import.meta.url)).text();
const renderedPage = (source: string, id: string): string =>
  (JSON.parse(renderMdxPage(source, PAGES_REGISTRY, id)) as { html: string }).html;

type Rect = { x: number; y: number; width: number; height: number };

const [outDir = "/tmp/handbook-screens", only = "", platformArg = ""] =
  Bun.argv.slice(2);
const platform = (
  process.env.SCREENSHOT_PLATFORM ||
  platformArg ||
  "web"
).toLowerCase();
// The workflow collects from <out>/<platform> for every target, web
// included, so the shots must land in that subdirectory here too.
const platformOut = `${outDir}/${platform}`;
// Every matrix lane renders the same web desk through the platform override
// stamped below, including windows and apple. There is no skipped platform.
// TV is the 10-foot view (src/tv/), not the desk photographed again. Shots
// marked onlyPlatform: "tv" force that view and a 1080p window; every other
// shot is the desk and is skipped when the matrix asks for tv, so a set of
// arrows is not pointed at a sidebar that is not there.

const TOKEN =
  "7c1e4a9d02f6b38e5d71c0a4e9b2f86d3a5c17e0b94d62f8c3e1a07d5b9f4c26"; // a fixture, not a key
const PASSWORD = "Correct-horse battery staple 1";
const BOX_ADDRESS = "192.168.1.23";
const AT = "http://mattbox.local";
const NOW = Date.UTC(2026, 9, 8, 9, 30); // 2026-10-08 09:30Z, so dates in shots are stable

const SETTINGS = {
  sharingMyStorage: false,
  hostName: "mattbox",
  gpuEnable: false,
  proxyEnable: false,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: "23:00",
  computeWindowEnd: "07:00",
  hardeningApparmor: false,
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};
const JOINED = {
  ...SETTINGS,
  proxyEnable: true,
  clusterEnable: true,
  shareCompute: true,
};

const EDGE_NONE = {
  reachable: false,
  official: false,
  edges: [],
  lanSearched: true,
  configuredUrl: null,
  checkedAt: 1760000000,
  discovery: { state: "none", lastLookedAt: 1760000000 },
};
const EDGE_SEARCHING = {
  reachable: false,
  official: false,
  edges: [],
  lanSearched: false,
  configuredUrl: null,
  checkedAt: null,
  discovery: { state: "searching", lastLookedAt: null },
};
/** A box built with losos.edgeless: it looks for no edge, so no host is named. */
const EDGE_EDGELESS = {
  reachable: false,
  official: false,
  edges: [],
  lanSearched: false,
  configuredUrl: null,
  checkedAt: 1760000000,
  edgeless: true,
};
const EDGE_OFFICIAL = {
  ...EDGE_NONE,
  reachable: true,
  official: true,
  discovery: { state: "found", lastLookedAt: 1760000000 },
  edges: [
    {
      name: "losos-edge.dasmat.us",
      url: "https://losos-edge.dasmat.us",
      source: "configured",
      official: true,
    },
  ],
};
const EDGE_COMPANY = {
  ...EDGE_NONE,
  reachable: true,
  discovery: { state: "found", lastLookedAt: 1760000000 },
  edges: [
    {
      name: "office edge",
      url: "http://edge.local:8443",
      source: "lan",
      official: false,
    },
  ],
};
const EDGE_BOTH = {
  ...EDGE_OFFICIAL,
  edges: [EDGE_COMPANY.edges[0], EDGE_OFFICIAL.edges[0]],
};
/* The company edge in use, and the owner has let it manage the box. */
const EDGE_MANAGED = {
  ...EDGE_COMPANY,
  path: {
    name: "office edge",
    url: "http://edge.local:8443",
    source: "lan",
    tunnel: "edge.local:2333",
  },
  manage: {
    candidate: { name: "office edge", url: "http://edge.local:8443" },
    refused: null,
    managedBy: "http://edge.local:8443",
    active: true,
  },
};
/* Two LAN gateways: the connected one with a checkmark, and another
 * under Available on this network. No baked-in public host. */
const EDGE_LIST = {
  reachable: true,
  official: false,
  lanSearched: true,
  configuredUrl: null,
  checkedAt: 1760000000,
  discovery: { state: "found", lastLookedAt: 1760000000 },
  preferredUrl: "http://office.local:8443",
  path: {
    name: "office",
    url: "http://office.local:8443",
    source: "lan",
    tunnel: "office.local:2333",
    tier: "secondary",
    member: "office",
    cluster: "office",
  },
  cluster: "office",
  edges: [
    {
      name: "office",
      url: "http://office.local:8443",
      source: "lan",
      official: false,
      tier: "secondary",
      member: "office",
      cluster: "office",
      latencyMs: 12,
      version: "0.6.0",
    },
    {
      name: "garage",
      url: "http://garage.local:8443",
      source: "lan",
      official: false,
      tier: "secondary",
      member: "garage",
      cluster: "lab",
      latencyMs: 48,
    },
  ],
};
const EDGE_LIST_GONE = {
  ...EDGE_LIST,
  edges: [EDGE_LIST.edges[0]],
};
/* What the company edge's manage page lists (src/manage/). */
const MANAGED_BOXES = {
  boxes: [
    { id: "design-box", hostname: "design-box", seenAgoSecs: 4, managed: true },
    { id: "mattbox", hostname: "mattbox", seenAgoSecs: 9, managed: true },
    {
      id: "reception",
      hostname: "reception",
      seenAgoSecs: 420,
      managed: false,
    },
  ],
};

const STORAGE = {
  totalBytes: 480 * 1024 ** 3,
  usedBytes: 131 * 1024 ** 3,
  lentBytes: 0,
  reserveBytes: 48 * 1024 ** 3,
};
const STORAGE_SHARED = { ...STORAGE, lentBytes: 96 * 1024 ** 3 };
const STORAGE_FULL = { ...STORAGE, usedBytes: 421 * 1024 ** 3 };

const BACKUP_SET = {
  target: {
    endpoint: "https://s3.eu-central-1.amazonaws.com",
    bucket: "mattbox-backups",
    prefix: "losos",
    region: "eu-central-1",
    accessKeyId: "AKIAIOSFODNN7EXAMPLE",
    hasSecret: true,
    storageClass: "glacier",
  },
  last: {
    time: NOW / 1000 - 6 * 3600,
    snapshot: "9f2c".repeat(16),
    files: 18324,
    bytes: 47_244_640_256,
  },
  job: null,
  erase: null,
  lastErase: null,
  graceSeconds: 900,
};
const BACKUP_COUNTDOWN = {
  ...BACKUP_SET,
  erase: {
    phase: "waiting",
    backup: true,
    startedAt: NOW / 1000 - 400,
    deadline: NOW / 1000 + 731,
    secondsLeft: 731,
    cancellable: true,
    message: "",
    outside: {
      hadEdge: false,
      domainsRemoved: 0,
      listingsClosed: 0,
      leftEdge: false,
      problems: [],
      erasedAt: 0,
    },
  },
};

const LIMITS = {
  widgets: 24,
  nameChars: 60,
  widgetBytes: 131072,
  files: 12,
  fileNameChars: 40,
  fileKinds: ["html", "css", "js", "mjs", "json", "svg", "txt", "md"],
  imageBytes: 8388608,
  veil: { min: 20, max: 90 },
};
const HAND_WIDGET = {
  id: "w1",
  name: "Greeting",
  span: "half",
  files: [
    {
      name: "index.html",
      content: [
        '<link rel="stylesheet" href="style.css">',
        '<div class="big" id="out">…</div>',
        '<div id="free"></div>',
        '<script src="app.js"></script>',
      ].join("\n"),
    },
    {
      name: "app.js",
      content: [
        'losos.metric("box.settings").then((m) => {',
        '  document.getElementById("out").textContent = "Hello from " + m.hostName;',
        "});",
        'document.getElementById("free").textContent = "Drawn in its own sandbox, in the " + losos.theme + " theme.";',
      ].join("\n"),
    },
    {
      name: "style.css",
      content: [
        "body { font-family: system-ui, sans-serif; margin: 0; color: var(--ink); }",
        ".big { font-size: 28px; font-weight: 600; color: var(--accent); }",
      ].join("\n"),
    },
  ],
};
const LOOK_PLAIN = {
  version: 1,
  background: { kind: "none" },
  veil: 60,
  widgets: [],
  shipped: ["tide", "grid", "dusk"],
  limits: LIMITS,
};
const LOOK_TIDE = {
  ...LOOK_PLAIN,
  background: { kind: "shipped", name: "tide" },
  widgets: [HAND_WIDGET],
};

/* GET /api/domains: no official edge in reach (the default, matching
 * EDGE_NONE), an official edge and a box Stripe has not checked, and a
 * checked box with one domain live and one waiting for its CNAME. */
const DOMAINS_OFF = { available: false, reason: "noOfficialEdge" };
const DOMAINS_UNVOUCHED = {
  available: true,
  eligible: false,
  reason: "stripeAccount",
  target: null,
  addresses: ["203.0.113.7", "2001:db8::7"],
  max_domains: 5,
  domains: [],
};
const DOMAINS_READY = {
  ...DOMAINS_UNVOUCHED,
  eligible: true,
  reason: null,
  target: "3f9a1c0e7b2d4a55.boxes.losos.dasmat.us",
  domains: [
    {
      domain: "cloud.novak-family.eu",
      status: "live",
      txt_name: "_losos-challenge.cloud.novak-family.eu",
      txt_value: "losos-domain-v1=6b0d2f9e41c7a83d5e12f04b9a7c6d18",
      txt_found: true,
      points_here: true,
      problem: null,
      checked_at: 1791451800,
      verified_at: 1791448200,
    },
    {
      domain: "git.novak-family.eu",
      status: "waiting",
      txt_name: "_losos-challenge.git.novak-family.eu",
      txt_value: "losos-domain-v1=6b0d2f9e41c7a83d5e12f04b9a7c6d18",
      txt_found: true,
      points_here: false,
      problem: "notPointing",
      checked_at: 1791451800,
      verified_at: null,
    },
  ],
};

const MARKET_OFF = { available: false };
const MARKET_UNOFFICIAL = { available: false, reason: "noOfficialEdge" };
const MARKET_OPEN = {
  available: true,
  listings: [
    {
      id: "lst_ab12",
      kind: "storage",
      unit: "GiB-month",
      unit_price: 12,
      currency: "eur",
      available: 400,
    },
    {
      id: "lst_cd34",
      kind: "compute",
      unit: "vCPU-hour",
      unit_price: 90,
      currency: "eur",
      available: 120,
    },
  ],
  account: {
    fee_bps: 400,
    currency: "eur",
    seller_onboarded: false,
    seller_ready: false,
    can_sell_storage: true,
    can_sell_compute: false,
    listings: [],
    entitlements: { storage_gib: 0, compute_vcpu_hours: 0, next_expiry: null },
    purchases: [],
    sales: [],
  },
};

/* A seller a month into selling: one listing a buyer has paid for until
 * 30 October, that buyer's sale held, an earlier sale ready to pay out, and
 * one purchase of its own whose seller went offline, partly refunded. */
const SLOT_END = Date.UTC(2026, 9, 30, 9, 30) / 1000;
const slotOrder = (id: string, extra?: Record<string, unknown>) => ({
  id,
  listing_id: "lst_held",
  kind: "storage",
  unit: "GiB-month",
  quantity: 40,
  amount: 2000,
  fee: 80,
  seller_net: 1920,
  currency: "eur",
  status: "paid",
  created_at: SLOT_END - 30 * 86400,
  paid_at: SLOT_END - 30 * 86400,
  expires_at: SLOT_END,
  expired: false,
  volume: null,
  ...extra,
});
const MARKET_SLOTS = {
  ...MARKET_OPEN,
  account: {
    ...MARKET_OPEN.account,
    seller_onboarded: true,
    seller_ready: true,
    listings: [
      {
        id: "lst_held",
        kind: "storage",
        unit: "GiB-month",
        unit_price: 50,
        capacity: 100,
        available: 60,
        active: true,
        locked_until: SLOT_END,
      },
    ],
    sales: [
      slotOrder("ord_sale1", {
        card: { step: "held" },
        payout_at: SLOT_END + 86400,
      }),
      slotOrder("ord_sale2", {
        quantity: 20,
        amount: 1000,
        fee: 40,
        seller_net: 960,
        expires_at: NOW / 1000 - 3 * 86400,
        card: { step: "held" },
      }),
    ],
    purchases: [
      slotOrder("ord_bought", {
        kind: "compute",
        unit: "vCPU-hour",
        quantity: 20,
        card: { step: "settled", reason: "sellerOffline", refund: 1401 },
      }),
    ],
    payouts: {
      held: 1920,
      ready: 960,
      paying: 0,
      next_at: SLOT_END,
      auto_after_secs: 86400,
    },
    offline_refund_secs: 86400,
    direct_pay: false,
  },
};

/* A box on an official edge that settles in USDC on Base and Solana and
 * runs AI models on the memory boxes lend: one model running for this box
 * for three hours, its balance under a day of runway, and this box lending
 * 16 GiB to the group that serves it. */
const USDC_MAINNET = {
  test: false,
  chain_id: 8453,
  solana: "solana",
  ens_chain_id: null,
  chains: [
    {
      network: "base",
      name: "Base",
      family: "evm",
      chain_id: 8453,
      usdc: "0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913",
      pay: `0x${"7a".repeat(20)}`,
      treasury: `0x${"3c".repeat(20)}`,
    },
    {
      network: "solana",
      name: "Solana",
      family: "solana",
      chain_id: null,
      usdc: "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
      pay: "Esc7oWpF3x1QfXo4pYbJjLW1kY5nqH8TzCtqGm2RA9dV",
      treasury: "Trs9vH4dQ1mWb6KxJ3cNfR8sLpZ2gYtE5uAoXk7nB1q",
    },
  ],
};
const MARKET_AI = {
  ...MARKET_OPEN,
  account: {
    ...MARKET_OPEN.account,
    currency: "usd",
    seller_onboarded: true,
    seller_ready: true,
    usdc: USDC_MAINNET,
  },
};
const LLM_STARTED = NOW / 1000 - 3 * 3600;
const LLM = {
  available: true,
  network: "base",
  feeBps: 400,
  models: [
    {
      id: "llama-3-3-70b",
      name: "Llama 3.3 70B",
      needMib: 46080,
      context: 8192,
      priceIn: "600000",
      priceOut: "900000",
      licence: "Llama 3.3 Community",
      lentMib: 61440,
      group: "ready",
      boxes: 4,
    },
    {
      id: "qwen3-32b",
      name: "Qwen3 32B",
      needMib: 22528,
      context: 8192,
      priceIn: "300000",
      priceOut: "450000",
      licence: "Apache-2.0",
      lentMib: 61440,
    },
    {
      id: "deepseek-r1",
      name: "DeepSeek R1",
      needMib: 409600,
      context: 4096,
      priceIn: "2000000",
      priceOut: "4000000",
      licence: "MIT",
      lentMib: 61440,
    },
  ],
  meters: [
    {
      id: "mtr_5c1e0a9b7d3f42e8a6b01c9d",
      model: "llama-3-3-70b",
      network: "base",
      state: "open",
      wallet: `0x${"4e".repeat(20)}`,
      spendPerHour: "500000",
      boxes: 4,
      group: "ready",
      requests: 9,
      tokensIn: 12400,
      tokensOut: 3100,
      billedE6: "10230000000",
      paid: "0",
      createdAt: LLM_STARTED,
    },
  ],
  wallets: [
    {
      network: "base",
      wallet: `0x${"4e".repeat(20)}`,
      balance: 8000000,
      asked: 0,
      notBefore: 0,
      available: "7989770",
      runwaySecs: 57526,
      low: true,
    },
  ],
  lending: {
    paid: "4210000",
    owed: "380000",
    model: "llama-3-3-70b",
    group: "ready",
    lentMib: 16384,
  },
  noticeSecs: 172800,
  minSpendPerHour: "10000",
  maxSpendPerHour: "100000000",
};
const LENDING = {
  "inference.lend.enable": "true",
  "inference.lend.memoryMiB": "16384",
};

const CONFIG = {
  enabled: true,
  repository: {
    owner: "notshared",
    name: "losos-config",
    url: "/repos/notshared/losos-config",
    clone: "http://mattbox.local/repos/notshared/losos-config.git",
    viaServer: true,
  },
  head: { sha: "b".repeat(40), branch: "main" },
  log: [
    {
      sha: "b".repeat(40),
      when: "2026-10-07T10:12:00+02:00",
      subject: "Change hostName, cluster.enable",
    },
    {
      sha: "c".repeat(40),
      when: "2026-10-06T18:40:00+02:00",
      subject: "Change hardening.usbguard",
    },
    {
      sha: "a".repeat(40),
      when: "2026-10-06T03:00:00+02:00",
      subject: "losos install",
    },
  ],
  sync: {
    state: "ok",
    detail: "In step with LosOS Repos.",
    syncedAt: "2026-10-07T10:12:30+02:00",
    remoteHead: "b".repeat(40),
  },
  upstream: {
    url: "https://github.com/dasmatus/losos.git",
    branch: "main",
    report: {
      state: "ok",
      detail:
        "Took dasmatus/losos main at a088a5cb03; the box builds it at the next update.",
      syncedAt: "2026-10-07T03:12:00+02:00",
      remoteHead: "a088a5cb03e9d1d0d770e6e1fd4bbfe17d5d5143",
    },
  },
};

const RESULTS = {
  sources: ["Artifact Hub"],
  results: [
    {
      id: "jellyfin",
      name: "jellyfin",
      version: "2.0.0",
      summary: "A media server for your films and music.",
      source: "utkuozdemir",
      homepage: "https://jellyfin.org",
      chart: {
        repo: "https://utkuozdemir.org/helm-charts",
        name: "jellyfin",
        version: "2.0.0",
      },
    },
    {
      id: "immich",
      name: "immich",
      version: "0.9.3",
      summary: "Photo and video backup from your phone.",
      source: "immich",
      homepage: "https://immich.app",
      chart: {
        repo: "https://immich-app.github.io/immich-charts",
        name: "immich",
        version: "0.9.3",
      },
    },
    {
      id: "vaultwarden",
      name: "vaultwarden",
      version: "0.31.8",
      summary: "A password manager server.",
      source: "guerzon",
      homepage: "https://github.com/dani-garcia/vaultwarden",
      chart: {
        repo: "https://guerzon.github.io/vaultwarden",
        name: "vaultwarden",
        version: "0.31.8",
      },
    },
  ],
};

/* One app installed from the search, and what the box reads out of a chart
 * for the install dialog. */
const APPS = {
  available: true,
  sharedAvailable: false,
  apps: [
    {
      release: "vaultwarden",
      chart: RESULTS.results[2]!.chart,
      runAs: "notshared",
      values: {},
      valuesYaml: null,
      frontPort: 30000,
      appPort: 8080,
      phase: "running",
      message: null,
      updatedAt: 1791451800,
    },
  ],
};
const CHART = {
  chart: RESULTS.results[0]!.chart,
  release: "jellyfin",
  valuesYaml:
    'image:\n  repository: docker.io/jellyfin/jellyfin\n  tag: ""\nservice:\n  type: ClusterIP\n  port: 8096\npersistence:\n  config:\n    enabled: true\n    size: 5Gi\n  media:\n    enabled: true\n    size: 25Gi\nmetrics:\n  enabled: false\n',
  values: {
    image: { repository: "docker.io/jellyfin/jellyfin", tag: "" },
    service: { type: "ClusterIP", port: 8096 },
    persistence: {
      config: { enabled: true, size: "5Gi" },
      media: { enabled: true, size: "25Gi" },
    },
    metrics: { enabled: false },
  },
  schema: {
    type: "object",
    properties: {
      service: {
        type: "object",
        properties: {
          port: {
            type: "integer",
            description: "The port Jellyfin listens on.",
          },
          type: { enum: ["ClusterIP", "NodePort"] },
        },
      },
    },
  },
};

/* The UI's message catalogue, so a click can name a button in the language
 * the shot is taken in: T(lang)(key, vars) is what t(key, vars) draws. */
type Lang = "en" | "sk" | "de";
type Translator = (
  key: string,
  vars?: Record<string, string | number>,
) => string;
const { MESSAGES } = await import("../src/i18n/index.ts");
const T =
  (lang: Lang): Translator =>
  (key, vars = {}) => {
    const text = MESSAGES[key as keyof typeof MESSAGES]?.[lang];
    if (typeof text !== "string")
      throw new Error(`no ${lang} string for ${key}`);
    return text.replace(/\{(\w+)\}/g, (_, name) => String(vars[name] ?? ""));
  };
const LOCALES = { en: "en-US", sk: "sk-SK", de: "de-DE" };

const DOC = (await Bun.file("tests/fixtures/options.json").json()) as {
  version: number;
  options: { name: string; [key: string]: unknown }[];
  excluded: string[];
};
const options = (overrides: Record<string, string | null> = {}) => ({
  available: true,
  version: DOC.version,
  options: DOC.options.map((option) => ({
    ...option,
    set: overrides[option.name] ?? null,
  })),
  stray: [],
  excluded: DOC.excluded,
});
/* GET /api/site: Cloud, Git, and the AI switches an edge may set. */
const SITE_OPTION =
  /^(cloud\.trashDays|git\.site\..+|ai\..+|assistant\.enable|builder\.enable|tag\.enable|inference\.lend\.enable|calls\.agent\.enable|cloud\.photos\.faces)$/;
const site = (overrides: Record<string, string | null> = {}) => {
  const doc = options(overrides);
  return {
    ...doc,
    options: doc.options.filter((o) => SITE_OPTION.test(o.name)),
    excluded: {},
  };
};

/* Six pins, as an owner would have them after a week: two pages of LosOS
 * Cloud, a file, a folder, a repository and an app installed from the search. */
const PINS = [
  { kind: "tile", app: "files" },
  { kind: "tile", app: "photos" },
  { kind: "file", id: 42, path: "/Documents/plan.pdf", folder: false },
  { kind: "file", id: 11, path: "/Photos/Holidays 2026", folder: true },
  { kind: "repo", owner: "notshared", name: "site" },
  { kind: "app", release: "jellyfin" },
];
const FOLDERS: Record<
  string,
  { name: string; path: string; id: number; folder: boolean; size: number }[]
> = {
  "/": [
    { name: "Documents", path: "/Documents", id: 10, folder: true, size: 4096 },
    { name: "Photos", path: "/Photos", id: 11, folder: true, size: 900000 },
    { name: "notes.md", path: "/notes.md", id: 12, folder: false, size: 812 },
  ],
  "/Documents": [
    { name: "Tax", path: "/Documents/Tax", id: 20, folder: true, size: 1000 },
    {
      name: "budget.ods",
      path: "/Documents/budget.ods",
      id: 43,
      folder: false,
      size: 9000,
    },
    {
      name: "plan.pdf",
      path: "/Documents/plan.pdf",
      id: 42,
      folder: false,
      size: 120000,
    },
    {
      name: "recipes.md",
      path: "/Documents/recipes.md",
      id: 44,
      folder: false,
      size: 3100,
    },
  ],
};
const REPOS = {
  available: true,
  repos: [
    {
      owner: "notshared",
      name: "losos-config",
      private: true,
      description: "This box's NixOS configuration.",
    },
    {
      owner: "notshared",
      name: "site",
      private: false,
      description: "My web page",
    },
  ],
};

/* A board the owner arranged: the five built-ins, as the gallery adds them. */
const BOARD = {
  version: 1,
  widgets: ["uptime", "disk", "apps", "mesh", "rebuilds"].map((id, i) => ({
    id: `b${i}`,
    source: { kind: "builtin", id },
  })),
};

/* A year of the uptime journal: answering nearly every day, two quiet spells. */
function journal() {
  const days: Record<string, { u: number; d: number; o: number; l: number }> =
    {};
  for (let i = 371; i >= 0; i--) {
    const d = new Date(NOW - i * 86400_000);
    const key = d.toISOString().slice(0, 10);
    const quiet = (i >= 200 && i <= 201) || i === 90;
    const u = quiet ? 3 : 60 + ((i * 7) % 15);
    days[key] = {
      u,
      d: quiet ? 40 : i % 11 === 0 ? 1 : 0,
      o: quiet ? 1 : 0,
      l: quiet ? 9 * 3600 : 0,
    };
  }
  return { v: 1, days, lastUp: true, outageStart: null };
}

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({
    status,
    contentType: "application/json",
    body: JSON.stringify(body),
  });

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();

/* The Users pane: the owner signed in on a box that signs people in itself,
 * and the two people they added. */
const SECTION_NAMES = [
  "storage",
  "backup",
  "apps",
  "market",
  "network",
  "look",
  "lab",
  "access",
  "account",
];
const SET_AT = Date.UTC(2026, 7, 20) / 1000;
const ME_OWNER = {
  name: "matus",
  displayName: "Matus",
  groups: ["losos-admins", "losos-owner"],
  admin: true,
  spareKey: false,
  sections: SECTION_NAMES,
  standalone: true,
};
const PEOPLE = {
  standalone: true,
  you: "matus",
  sections: SECTION_NAMES,
  people: [
    {
      name: "eva",
      displayName: "Eva Novak",
      email: "eva@mattbox.local",
      groups: [
        "losos-storage",
        "losos-backup",
        "losos-account",
        "losos-two-factor",
      ],
      disabled: false,
      twoFactor: true,
      passwordSetAt: SET_AT,
    },
    {
      name: "matus",
      displayName: "Matus",
      email: "matus@mattbox.local",
      groups: ["losos-admins", "losos-owner", "losos-two-factor"],
      disabled: false,
      twoFactor: true,
      passwordSetAt: SET_AT,
    },
    {
      name: "oma",
      displayName: "Oma",
      email: "oma@mattbox.local",
      groups: ["losos-viewers", "losos-account", "losos-locked"],
      disabled: false,
      twoFactor: false,
      passwordSetAt: Date.UTC(2026, 2, 2) / 1000,
      locked: ["password"],
    },
  ],
  rules: { twoFactor: false, passwordDays: 180 },
};
/* The owner's own account, as Your account shows it. */
const ACCOUNT = {
  name: "matus",
  displayName: "Matus",
  email: "matus@mattbox.local",
  factors: { app: true, passkeys: ["Laptop"] },
  passwordSetAt: SET_AT,
  passwordExpiresAt: SET_AT + 180 * 24 * 60 * 60,
  rules: PEOPLE.rules,
  locked: [],
};

/* LosOS Chat against a stubbed homeserver: the few /_matrix/ answers
 * matrix-js-sdk needs to sign in, set up its crypto and land a first sync,
 * with the rooms a shot shows. Events are plain (not encrypted) even in a
 * room marked encrypted; the page draws them the same. Every other
 * /_matrix/ call gets an empty answer. */
const HS = "mattbox.local";
const MATUS = `@matus:${HS}`;
const EVA = `@eva:${HS}`;
const TAG_BOT = `@losos-tag:${HS}`;
/* Settings > LosOS Tag: two of the owner's bots, one on a chosen Ollama
 * model and one on the box default, each with a Git visibility. */
const TAG_VIEW = {
  levels: ["private", "internal", "public"],
  areas: [],
  assistants: [
    { slug: "losos-tag", display: "LosOS Tag", prompt: "Answers about this box", clearance: "private", owner: "matus", enabled: true, model: "qwen3.5:2b", color: "teal", icon: "star" },
    { slug: "holiday", display: "Holiday", prompt: "Plans trips", clearance: "internal", owner: "matus", enabled: true, model: "", color: "purple", icon: "sparkles" },
  ],
  skills: [],
  clearance: "private",
  jobs: [],
  conversations: [],
};
const SALMON = `${import.meta.dir}/../../themes/brand/salmon.png`;
interface FakeEvent {
  type: string;
  sender: string;
  content: Record<string, unknown>;
  state_key?: string;
  event_id: string;
  origin_server_ts: number;
  unsigned?: Record<string, unknown>;
}
interface FakeRoom {
  id: string;
  state: FakeEvent[];
  timeline: FakeEvent[];
  typing?: string[];
  unread?: number;
  /* Who has read up to which event. */
  read?: Record<string, string>;
}
interface ChatScene {
  rooms: FakeRoom[];
  direct: Record<string, string[]>;
}
let chatEventNo = 0;
const mxEvent = (
  type: string,
  sender: string,
  content: Record<string, unknown>,
  at: number,
  extra: Partial<FakeEvent> = {},
): FakeEvent => ({
  type,
  sender,
  content,
  event_id: extra.event_id ?? `$e${++chatEventNo}`,
  origin_server_ts: at,
  ...extra,
});
const member = (room: string, who: string, name: string, at: number, membership = "join", sender = who) =>
  mxEvent("m.room.member", sender, { membership, displayname: name }, at, { state_key: who, event_id: `$m-${room}-${who.slice(1, 4)}-${membership}` });
const said = (who: string, body: string, at: number, id?: string, more: Record<string, unknown> = {}) =>
  mxEvent("m.room.message", who, { msgtype: "m.text", body, ...more }, at, id ? { event_id: id } : {});
const created = (room: string, at: number, extra: Record<string, unknown> = {}) => [
  mxEvent("m.room.create", MATUS, { room_version: "10", creator: MATUS }, at, { state_key: "", event_id: `$c-${room}` }),
  mxEvent("m.room.power_levels", MATUS, { users: { [MATUS]: 100 } }, at, { state_key: "", event_id: `$p-${room}` }),
  mxEvent("m.room.join_rules", MATUS, { join_rule: "invite" }, at, { state_key: "", event_id: `$j-${room}` }),
  ...Object.entries(extra).map(([type, content]) =>
    mxEvent(type, MATUS, content as Record<string, unknown>, at, { state_key: "", event_id: `$s-${room}-${type}` }),
  ),
];
/* 18:15 on the shots' day (the browser's clock is UTC), minute by minute. */
const CHAT_AT = (min: number) => Date.UTC(2026, 9, 8, 18, 15 + min);

/* The owner, with chat on: GET /api/me lists it in `shared`, which is what
 * puts Chat in the sidebar. */
const CHAT_ME = { ...ME_OWNER, shared: ["chat"] };

/* Matus and Eva's conversation (the handbook's Chat page), with the Budget
 * room beside it; Eva is writing. */
function chatWithEva(typing: boolean): ChatScene {
  const dm = `!eva:${HS}`;
  const budget = `!budget:${HS}`;
  const t0 = CHAT_AT(-20);
  return {
    direct: { [EVA]: [dm] },
    rooms: [
      {
        id: dm,
        state: created("dm", t0),
        timeline: [
          member("dm", MATUS, "Matus", t0),
          mxEvent("m.room.encryption", MATUS, { algorithm: "m.megolm.v1.aes-sha2" }, t0, { state_key: "", event_id: "$enc-dm" }),
          member("dm", EVA, "Eva", t0 + 1000, "invite", MATUS),
          member("dm", EVA, "Eva", t0 + 60_000),
          said(MATUS, "Hi Eva, chat is up on the box.", CHAT_AT(0), "$hi"),
          mxEvent("m.room.message", MATUS, {
            msgtype: "m.text",
            body: "* Hi Eva, chat is up on mattbox.",
            "m.new_content": { msgtype: "m.text", body: "Hi Eva, chat is up on mattbox." },
            "m.relates_to": { rel_type: "m.replace", event_id: "$hi" },
          }, CHAT_AT(0) + 20_000),
          said(MATUS, "It's end to end encrypted, and nobody needs a chat password.", CHAT_AT(0) + 30_000, "$e2e"),
          mxEvent("m.reaction", EVA, { "m.relates_to": { rel_type: "m.annotation", event_id: "$hi", key: "👍" } }, CHAT_AT(0) + 40_000),
          said(EVA, "Nice. Can we plan the holiday here?", CHAT_AT(0) + 50_000, "$plan"),
          mxEvent("m.reaction", MATUS, { "m.relates_to": { rel_type: "m.annotation", event_id: "$plan", key: "❤️" } }, CHAT_AT(0) + 55_000),
          said(EVA, "The ferry leaves at nine, by the way.", CHAT_AT(0) + 58_000, "$ferry", {
            "m.relates_to": { rel_type: "m.thread", event_id: "$plan", is_falling_back: true, "m.in_reply_to": { event_id: "$plan" } },
          }),
          said(MATUS, "Yes, I'll make a room for it tonight.", CHAT_AT(0) + 70_000, "$room"),
          mxEvent("m.room.message", MATUS, {
            msgtype: "m.image",
            body: "salmon.png",
            url: `mxc://${HS}/salmon`,
            info: { mimetype: "image/png", w: 1024, h: 1024, size: 120000 },
          }, CHAT_AT(0) + 80_000, { event_id: "$pic" }),
        ],
        typing: typing ? [EVA] : [],
        read: { [EVA]: "$pic" },
      },
      {
        id: budget,
        state: created("budget", t0, { "m.room.name": { name: "Budget" } }),
        timeline: [
          member("budget", MATUS, "Matus", t0),
          member("budget", EVA, "Eva", t0 + 60_000),
          said(EVA, "I moved the rent to the shared sheet.", CHAT_AT(-6)),
          said(EVA, "Sorry about that.", CHAT_AT(-5)),
        ],
        unread: 2,
      },
    ],
  };
}

const SUPER_DUPER_SENSITIVE_ROOM_ID = `!super-duper-sensitive:${HS}`;
const SUPER_DUPER_TAX_MESSAGE = "Can you check my tax return before Friday?";
const SUPER_DUPER_INVITATION_LINK = "https://smp.example/i#super-duper-invitation";

function chatSuperDuperSecureSensitive(): ChatScene {
  const dm = SUPER_DUPER_SENSITIVE_ROOM_ID;
  const t0 = CHAT_AT(-20);
  return {
    direct: { [EVA]: [dm] },
    rooms: [
      {
        id: dm,
        state: created("super-duper-sensitive", t0),
        timeline: [
          member("super-duper-sensitive", MATUS, "Matus", t0),
          member("super-duper-sensitive", EVA, "Eva", t0 + 60_000),
          said(EVA, SUPER_DUPER_TAX_MESSAGE, CHAT_AT(0), "$super-duper-tax"),
        ],
      },
    ],
  };
}

type ToolCallFixture = { id: string; name: string; arguments: string };

/* A room where Matus tagged @LosOS: the one status line while the ask runs
 * (`step`), or the answer that replaced it. Optional traces travel in the
 * same shape the backend puts on the wire: absent means no rows. */
function tagAsk(step: string | null, thinking = "", toolCalls: ToolCallFixture[] = []): ChatScene {
  const id = `!holiday:${HS}`;
  const t0 = CHAT_AT(-30);
  const line = "$tag-line";
  const answer =
    "You booked the 9:00 ferry from Split to Hvar on 14 August, for two adults. The booking is in your Cloud, Documents/Holiday/ferry-booking.pdf, and Eva posted the times in this room on 3 October.";
  const timeline: FakeEvent[] = [
    member("holiday", MATUS, "Matus", t0),
    member("holiday", EVA, "Eva", t0 + 30_000),
    member("holiday", TAG_BOT, "LosOS Tag", t0 + 60_000),
    said(EVA, "Did we book the early ferry or the one at noon?", CHAT_AT(-2), "$q"),
    said(MATUS, "@LosOS which ferry did we book for the holiday?", CHAT_AT(0), "$ask", {
      "m.mentions": { user_ids: [TAG_BOT] },
    }),
    mxEvent("m.room.message", TAG_BOT, { msgtype: "m.notice", body: "LosOS Tag is thinking…" }, CHAT_AT(0) + 3000, { event_id: line }),
  ];
  const trace = {
    ...(thinking !== "" ? { "org.losos.thinking": thinking } : {}),
    ...(toolCalls.length > 0 ? { "org.losos.tool_calls": toolCalls } : {}),
  };
  const edit = (text: string, at: number) =>
    mxEvent("m.room.message", TAG_BOT, {
      msgtype: "m.notice",
      body: `* ${text}`,
      ...trace,
      "m.new_content": {
        msgtype: "m.notice",
        body: text,
        ...trace,
      },
      "m.relates_to": { rel_type: "m.replace", event_id: line },
    }, at);
  timeline.push(edit(step === null ? answer : `LosOS Tag ${step}…`, CHAT_AT(0) + 9000));
  return {
    direct: {},
    rooms: [
      {
        id,
        state: created("holiday", t0, { "m.room.name": { name: "Holiday" }, "m.room.topic": { topic: "Croatia, 14 to 24 August" } }),
        timeline,
        read: { [EVA]: "$ask" },
      },
    ],
  };
}

async function chatRoutes(page: Page, scene: ChatScene) {
  const people = [
    { userId: MATUS, displayName: "Matus" },
    { userId: EVA, displayName: "Eva" },
  ];
  await page.route("**/api/chat", (route) =>
    json(route, 200, { available: true, reason: "up", serverName: HS, federation: true }),
  );
  await page.route("**/api/chat/people", (route) => json(route, 200, { people }));
  await page.route("**/api/chat/session", (route) =>
    json(route, 200, { userId: MATUS, accessToken: "chat-token", deviceId: "HANDBOOK", homeserver: "/" }),
  );
  let synced = false;
  const roomSync = (r: FakeRoom) => ({
    state: { events: r.state },
    timeline: { events: r.timeline, limited: false, prev_batch: `p-${r.id}` },
    ephemeral: {
      events: [
        { type: "m.typing", content: { user_ids: r.typing ?? [] } },
        ...(r.read
          ? [
              {
                type: "m.receipt",
                content: Object.fromEntries(
                  Object.entries(r.read).map(([who, ev]) => [ev, { "m.read": { [who]: { ts: NOW } } }]),
                ),
              },
            ]
          : []),
      ],
    },
    account_data: { events: [] },
    unread_notifications: { notification_count: r.unread ?? 0, highlight_count: 0 },
    summary: {},
  });
  await page.route("**/_matrix/**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const p = url.pathname;
    if (p === "/_matrix/client/versions")
      return json(route, 200, { versions: ["v1.1", "v1.2", "v1.3", "v1.4", "v1.5", "v1.6", "v1.7", "v1.8", "v1.9", "v1.10", "v1.11", "v1.12"], unstable_features: {} });
    if (p.endsWith("/account/whoami")) return json(route, 200, { user_id: MATUS, device_id: "HANDBOOK" });
    if (p.endsWith("/sync")) {
      if (synced && url.searchParams.get("since") !== null) {
        // The long poll: nothing new, after a while.
        await new Promise((r) => setTimeout(r, 20_000));
        return json(route, 200, { next_batch: "s2" }).catch(() => undefined);
      }
      synced = true;
      return json(route, 200, {
        next_batch: "s1",
        account_data: { events: [{ type: "m.direct", content: scene.direct }] },
        rooms: { join: Object.fromEntries(scene.rooms.map((r) => [r.id, roomSync(r)])), invite: {}, leave: {} },
        presence: { events: [] },
        to_device: { events: [] },
        device_one_time_keys_count: { signed_curve25519: 50 },
        device_unused_fallback_key_types: ["signed_curve25519"],
      });
    }
    if (/\/filter$/.test(p) && req.method() === "POST") return json(route, 200, { filter_id: "1" });
    if (p.endsWith("/pushrules/")) return json(route, 200, { global: { override: [], underride: [], sender: [], room: [], content: [] } });
    if (p.endsWith("/capabilities")) return json(route, 200, { capabilities: {} });
    if (p.endsWith("/keys/upload")) return json(route, 200, { one_time_key_counts: { signed_curve25519: 50 } });
    if (p.endsWith("/keys/query")) return json(route, 200, { device_keys: {}, failures: {} });
    if (p.endsWith("/keys/claim")) return json(route, 200, { one_time_keys: {}, failures: {} });
    if (p.includes("/room_keys/version")) return json(route, 404, { errcode: "M_NOT_FOUND", error: "No backup" });
    if (p.includes("/account_data/")) return json(route, 404, { errcode: "M_NOT_FOUND", error: "Not found" });
    if (p.endsWith("/members")) {
      const id = decodeURIComponent(p.split("/rooms/")[1]!.split("/")[0]!);
      const r = scene.rooms.find((x) => x.id === id);
      const chunk = r ? [...r.state, ...r.timeline].filter((e) => e.type === "m.room.member") : [];
      return json(route, 200, { chunk });
    }
    if (p.endsWith("/messages")) return json(route, 200, { chunk: [], start: "p", end: undefined });
    if (p.includes("/media/download/") || p.includes("/media/thumbnail/"))
      return route.fulfill({ status: 200, contentType: "image/png", body: Buffer.from(await Bun.file(SALMON).arrayBuffer()) });
    if (p.endsWith("/media/config")) return json(route, 200, { "m.upload.size": 104857600 });
    if (p.includes("/profile/")) {
      const who = decodeURIComponent(p.split("/profile/")[1]!.split("/")[0]!);
      return json(route, 200, { displayname: people.find((x) => x.userId === who)?.displayName ?? who.slice(1).split(":")[0] });
    }
    return json(route, 200, {});
  });
}

/* One page wired to a box in a given state. */
interface OpenOptions {
  path?: string;
  theme?: "dark" | "light" | "no-preference";
  locale?: string;
  viewport?: { width: number; height: number };
  claimed?: boolean;
  signedIn?: boolean;
  ready?: boolean;
  waitingFor?: string | null;
  tls?: boolean;
  settings?: Record<string, unknown>;
  state?: { mode: string; sharing: boolean };
  status?: Record<string, unknown>;
  edge?: Record<string, unknown>;
  storage?: Record<string, unknown>;
  look?: Record<string, unknown>;
  market?: Record<string, unknown>;
  llm?: Record<string, unknown>;
  domains?: Record<string, unknown>;
  backup?: Record<string, unknown>;
  board?: Record<string, unknown> | null;
  health?: boolean;
  apply?: Record<string, unknown>;
  reducedMotion?: "no-preference" | "reduce";
  overrides?: Record<string, string | null>;
  pins?: unknown[];
  me?: Record<string, unknown> | null;
  at?: string;
  login?: boolean;
  /** LosOS Chat's homeserver, with these rooms; null leaves /_matrix/ alone. */
  chat?: ChatScene | null;
  /** LosOS Tag's settings view; null leaves /api/tag to the catch-all. */
  tag?: Record<string, unknown> | null;
  /** Stamped on the page as __LOSOS_FORCE_PLATFORM__ before first paint. */
  forcePlatform?: string;
  /** More answers for the page before it loads: a pane's own API, which the
   * catch-all would otherwise answer with `{}`. Registered last, so they win. */
  stub?: (page: Page) => Promise<void>;
  /** deviceScaleFactor. The desk shots are 2x; the television is 1x at 1080p. */
  scale?: number;
  timezoneId?: string;
}
async function open({
  path = "/",
  theme = "light",
  locale = "en-US",
  viewport = { width: 1280, height: 900 },
  claimed = true,
  signedIn = true,
  ready = true,
  waitingFor = null,
  tls = true,
  settings = SETTINGS,
  state = { mode: "local", sharing: false },
  status = { state: "idle", progress: 0, message: "" },
  edge = EDGE_NONE,
  storage = STORAGE,
  look = LOOK_PLAIN,
  market = MARKET_OFF,
  llm = { available: false },
  domains = DOMAINS_OFF,
  backup = BACKUP_SET,
  board = BOARD,
  health = true,
  apply = { job: "losos-rebuild-7f3a" },
  reducedMotion = "no-preference",
  overrides = {},
  pins = [],
  // Who GET /api/me says is signed in; null leaves it to the catch-all,
  // which reads as the spare key on a box that predates the field.
  me = null,
  // The address the page is served at. LosOS Login's cookie is https only,
  // so the wizard's last step is taken at the https one.
  at = AT,
  // LosOS Login answers: the wizard's sign-in takes the password, and from
  // then on GET /api/me without the key is Matus by the session.
  login = false,
  chat = null,
  tag = null,
  forcePlatform,
  stub,
  scale = 2,
  timezoneId,
}: OpenOptions) {
  // Signed-in admin shots need a valid /api/me so the top bar renders the
  // person menu (loadMe rejects an empty `{}` stub). Default to the owner
  // account unless the shot drives its own login/session or auth state.
  if (me === null && !login && signedIn && claimed) {
    me = ME_OWNER;
  }
  const page = await browser.newPage({
    viewport,
    locale,
    colorScheme: theme,
    deviceScaleFactor: scale,
    reducedMotion,
    ...(timezoneId !== undefined ? { timezoneId } : {}),
  });
  await page.clock.setFixedTime(NOW);
  await page.addInitScript(
    ({ token, board, journal, theme, lang, forcePlatform }) => {
      if (forcePlatform) {
        (globalThis as { __LOSOS_FORCE_PLATFORM__?: string }).__LOSOS_FORCE_PLATFORM__ =
          forcePlatform;
      }
      if (token) window.sessionStorage.setItem("losos-token", token);
      if (board)
        window.localStorage.setItem("losos-widgets", JSON.stringify(board));
      if (journal)
        window.localStorage.setItem(
          "losos-uptime-journal",
          JSON.stringify(journal),
        );
      window.localStorage.setItem("losos-theme", theme);
      if (lang) window.localStorage.setItem("losos-lang", lang);
    },
    {
      token: signedIn && claimed ? TOKEN : null,
      board: signedIn ? board : null,
      journal: journal(),
      theme,
      lang: locale.slice(0, 2),
      forcePlatform: forcePlatform ?? null,
    },
  );

  let current = look;
  // The page is served as if from the box's own name, so the address bar and
  // the About pane read as they do on a LAN, not as 127.0.0.1:port. Registered
  // FIRST: Playwright uses the last matching route, so every stub below wins.
  await page.route(`${at}/**`, async (route) => {
    const url = new URL(route.request().url());
    const response = await route.fetch({
      url: origin + url.pathname + url.search,
    });
    await route.fulfill({ response });
  });
  await page.route("**/api/**", (route) => json(route, 200, {}));
  await page.route("**/api/health", (route) =>
    health ? json(route, 200, { ok: true }) : route.abort(),
  );
  if (forcePlatform === "tv") {
    // LosOS Cloud's public status, so Files and Photos are tiles on the
    // television. Code is already a 200 from the /api/ catch-all.
    await page.route("**/status.php", (route) =>
      json(route, 200, { installed: true }),
    );
  }
  await page.route("**/api/setup/claim", (route) => {
    if (route.request().method() === "POST") {
      return json(
        route,
        claimed ? 409 : 200,
        claimed
          ? { error: "this box has already been set up" }
          : { claimed: true, user: "notshared", token: TOKEN },
      );
    }
    return json(route, 200, {
      claimed,
      ready,
      waitingFor: ready ? null : waitingFor,
    });
  });
  await page.route("**/setup/state.json", (route) =>
    json(route, 200, {
      hostName: "mattbox",
      fqdn: "mattbox.local",
      address: BOX_ADDRESS,
      tls,
      certificate: tls
        ? {
            url: "/setup/losos-ca.crt",
            fingerprint: "sha256:" + "4f".repeat(32),
            fingerprintDisplay: Array.from(
              { length: 32 },
              (_, i) => ["4F", "9A", "C2", "17", "E8", "3B", "D0", "6C"][i % 8],
            ).join(":"),
            expires: "2028-10-06T00:00:00Z",
            install: { node: "/setup/trust.ts", ps1: "/setup/trust.ps1" },
          }
        : null,
    }),
  );
  await page.route("**/api/state", (route) => {
    // A key that is not the box's is refused, as lososd refuses it.
    const auth = route.request().headers()["authorization"];
    return auth !== undefined && auth !== `Bearer ${TOKEN}`
      ? json(route, 401, { error: "unauthorized" })
      : json(route, 200, state);
  });
  if (me !== null)
    await page.route("**/api/me", (route) => json(route, 200, me));
  if (login) {
    let session = false;
    await page.route("**/auth/api/health", (route) =>
      json(route, 200, { status: "OK" }),
    );
    await page.route("**/auth/api/firstfactor", (route) => {
      session = route.request().postDataJSON().password === PASSWORD;
      return json(route, session ? 200 : 401, {
        status: session ? "OK" : "KO",
      });
    });
    await page.route("**/api/me", (route) => {
      if (route.request().headers()["authorization"] !== undefined) {
        return json(route, 200, {
          name: null,
          displayName: null,
          groups: [],
          admin: true,
          spareKey: true,
          sections: [],
          standalone: true,
        });
      }
      if (!session) return json(route, 401, { error: "unauthorized" });
      return json(route, 200, {
        name: "matus",
        displayName: "Matus",
        groups: ["losos-admins", "losos-owner"],
        admin: true,
        spareKey: false,
        sections: [],
        standalone: true,
        shared: [],
      });
    });
  }
  await page.route("**/api/people", (route) => json(route, 200, PEOPLE));
  await page.route("**/api/account", (route) => json(route, 200, ACCOUNT));
  await page.route("**/api/settings", (route) => json(route, 200, settings));
  await page.route("**/api/status", (route) => json(route, 200, status));
  await page.route("**/api/edge", (route) => json(route, 200, edge));
  await page.route("**/api/storage", (route) => json(route, 200, storage));
  await page.route("**/api/market", (route) => json(route, 200, market));
  await page.route("**/api/market/llm/models", (route) =>
    json(route, 200, llm),
  );
  await page.route("**/api/domains", (route) => json(route, 200, domains));
  await page.route("**/api/backup", (route) => json(route, 200, backup));
  await page.route("**/api/config", (route) => json(route, 200, CONFIG));
  await page.route("**/api/options", (route) =>
    json(route, 200, options(overrides)),
  );
  await page.route("**/api/site", (route) => json(route, 200, site(overrides)));
  await page.route("**/manage/api/boxes", (route) =>
    json(route, 200, MANAGED_BOXES),
  );
  await page.route("**/manage/api/gateway**", (route) =>
    json(route, 404, { error: "no such route" }),
  );
  await page.route("**/manage/api/statistics", (route) =>
    json(route, 200, { available: false }),
  );
  let pinned = pins;
  await page.route("**/api/pins", (route) => {
    if (route.request().method() === "PUT")
      pinned = route.request().postDataJSON().pins;
    return json(route, 200, { pins: pinned, limit: 24 });
  });
  await page.route("**/api/cloud/files?**", (route) => {
    const at = new URL(route.request().url()).searchParams.get("path") ?? "/";
    return json(route, 200, {
      available: true,
      path: at,
      query: null,
      entries: FOLDERS[at] ?? [],
      more: false,
    });
  });
  await page.route("**/api/repos/repos", (route) => json(route, 200, REPOS));
  await page.route("**/api/apply", (route) => json(route, 200, apply));
  await page.route("**/api/recovery", (route) =>
    json(route, 200, {
      code: "7d1c3a52-9b0e-4f61-8c2d-5a7e9f0b1c3d",
      minted: true,
    }),
  );
  await page.route("**/api/apps", (route) => json(route, 200, APPS));
  await page.route("**/api/apps/search**", (route) =>
    json(route, 200, RESULTS),
  );
  await page.route("**/api/apps/chart**", (route) => json(route, 200, CHART));
  await page.route("**/api/look", (route) => {
    if (route.request().method() === "GET") return json(route, 200, current);
    const patch = route.request().postDataJSON();
    current = {
      ...current,
      ...(patch.background ? { background: patch.background } : {}),
      ...(typeof patch.veil === "number" ? { veil: patch.veil } : {}),
    };
    return json(route, 200, current);
  });
  // The app tiles probe LosOS Cloud and LosOS Repos; both answer.
  await page.route("**/status.php", (route) =>
    json(route, 200, { installed: true, productname: "LosOS Cloud" }),
  );
  await page.route("**/repos/api/v1/version", (route) =>
    route.fulfill({
      status: 200,
      contentType: "text/html",
      body: "<title>LosOS Repos</title>",
    }),
  );

  if (chat) await chatRoutes(page, chat);
  if (tag) await page.route("**/api/tag", (route) => json(route, 200, tag));
  if (stub) await stub(page);

  // The homeserver's long poll never lets the network go idle.
  await page.goto(at + path, { waitUntil: chat ? "load" : "networkidle" });
  await page.waitForTimeout(600);
  return page;
}

const settle = (page: Page, ms = 500) => page.waitForTimeout(ms);
const countIs = async (page: Page, selector: string, expected: number) => {
  const got = await page.locator(selector).count();
  if (got !== expected) throw new Error(`${selector}: expected ${expected}, got ${got}`);
};
/* Notifications are drawn over the corner of a shot; hide them through the
 * CSSOM (the admin CSP refuses an injected <style>, as it should). */
const hideToasts = (page: Page) =>
  page.evaluate(() => {
    for (const el of document.querySelectorAll(
      '[data-sonner-toaster], [data-toast], ol[tabindex="-1"]',
    ))
      (el as HTMLElement).style.display = "none";
  });

/* The wizard's steps, each from a fresh page: Continue past the certificate,
 * then the password, then on to signing in. */
const wizardToPassword = async (page: Page, t: Translator) => {
  await page
    .getByRole("button", { name: t("wizard.nav.continue") })
    .first()
    .click();
  await settle(page);
};
const wizardSetPassword = async (page: Page, t: Translator) => {
  await wizardToPassword(page, t);
  await page.locator('input[name="username"]').fill("matus");
  const inputs = page.locator('input[type="password"]');
  const n = await inputs.count();
  for (let i = 0; i < n; i++) await inputs.nth(i).fill(PASSWORD);
  await page
    .getByRole("button", { name: t("wizard.signin.set") })
    .first()
    .click();
  await settle(page, 1500);
  await hideToasts(page);
};
const openPins = async (page: Page, t: Translator) => {
  await page
    .getByRole("group", { name: t("pins.title") })
    .getByRole("button", { name: t("pins.edit") })
    .click();
  await settle(page);
};

/* Chat: wait for the first sync's list, then open one conversation. */
const openRoom = async (page: Page, t: Translator, name: string) => {
  // The not-on-a-mesh notice says nothing about chat, and pushes the
  // conversation under the fold.
  const notice = page.locator("[data-mesh-dismiss]");
  if (await notice.count()) await notice.first().click();
  const entry = page.getByRole("button", { name: new RegExp(`^${name}`) }).first();
  await entry.waitFor({ timeout: 30_000 });
  await entry.click();
  await settle(page, 1200);
  await hideToasts(page);
  // The stub has no cross-signing keys, so chat asks to set up secure
  // messages; a box that has done so shows no such bar. Opening the room
  // scrolls the window; the shot starts at the top.
  await page.evaluate((label) => {
    for (const button of document.querySelectorAll('[data-slot="alert"] button'))
      if (button.textContent?.trim() === label)
        (button.closest('[data-slot="alert"]') as HTMLElement).style.display = "none";
    window.scrollTo(0, 0);
  }, t("chat.security.bannerNew"));
  await settle(page, 300);
};

/* The Overview's apps and disk card: the status line, the tiles and the disk
 * bar, without the board under it. */
const OVERVIEW_CARD = 'main [data-slot="card"]';

/* What part of a shot is kept; see `region` below. */
interface CropRegion {
  x: number;
  y: number;
  width: number;
  height: number;
}
type Crop =
  | "fit"
  | "column"
  | "dialog"
  | {
      clip?: CropRegion;
      down?: string;
      selector?: string;
      pad?: number;
      through?: string;
    };
interface Shot extends OpenOptions {
  name: string;
  langs?: boolean;
  full?: boolean;
  crop?: Crop | null;
  act?: (page: Page, t: Translator) => Promise<void>;
  lang?: Lang;
  perLang?: (lang: Lang) => Partial<OpenOptions>;
  /** Taken only when the screenshot matrix asks for this platform. */
  onlyPlatform?: string;
}
const TV = {
  viewport: { width: 1920, height: 1080 },
  forcePlatform: "tv",
  scale: 1,
  timezoneId: "UTC",
  onlyPlatform: "tv",
} satisfies Partial<Shot>;
const tvReady = async (page: Page, t: Translator) => {
  await page.getByTestId("tv-view").waitFor();
  await page.getByRole("button", { name: t("apps.files.name") }).waitFor();
  await page.locator("[data-tv-initial]").focus();
  await settle(page, 200);
};
/* Settings > Logs: the control service's journal on the shots' day, as the
 * log reader answers it. A warning and an error sit among the notices, and
 * the one line that carried a password reads as the reader leaves it. */
const LOG_SOURCES = ["lososd", "rebuilds", "login", "web", "cloud", "git", "kernel", "losos", "everything"];
const logLine = (
  n: number,
  time: string,
  message: string,
  extra: { priority?: number; unit?: string; pid?: number } = {},
) => ({
  cursor: `s=handbook;i=${n.toString(16)}`,
  date: "2026-10-08",
  time,
  stamp: `2026-10-08T${time}+02:00`,
  unit: "lososd.service",
  pid: 612,
  priority: 6,
  message,
  ...extra,
});
const LOG_LINES = [
  logLine(1, "08:02:11", "lososd 0.9.4 started on mattbox.local"),
  logLine(2, "08:02:12", "loaded settings from /var/lib/losos/settings.json"),
  logLine(3, "08:02:14", "LosOS Login answered; 2 people, 1 spare key"),
  logLine(4, "08:02:19", "LosOS Cloud is up (status.php answered in 41 ms)"),
  logLine(5, "08:15:40", "Matus signed in from 192.168.1.20"),
  logLine(6, "08:41:03", "sign-in refused for eva: wrong password=[hidden]", { priority: 4 }),
  logLine(7, "08:41:09", "Eva signed in from 192.168.1.31"),
  logLine(8, "09:02:55", "backup to s3://mattbox-backup/ finished, 3.1 GiB sent"),
  logLine(9, "09:11:27", "storage pool is 91% full; the box will stop sharing at 95%", { priority: 4 }),
  logLine(10, "09:12:02", "could not reach edge.local:8443: connection timed out", {
    priority: 3,
    unit: "losos-tunnel.service",
    pid: 1187,
  }),
  logLine(11, "09:12:32", "edge.local:8443 answered again; tunnel restored", { unit: "losos-tunnel.service", pid: 1187 }),
];
const stubLogs = (lines = LOG_LINES) => async (page: Page) => {
  await page.route("**/api/logs?*", (route) =>
    json(route, 200, {
      sources: LOG_SOURCES,
      unit: new URL(route.request().url()).searchParams.get("unit"),
      error: null,
      lines,
      older: lines[0]!.cursor,
      newer: lines.at(-1)!.cursor,
    }),
  );
};

/* Settings > Problems: what the box noticed going wrong. One crash with no
 * page of its own, one the handbook explains, and one already dismissed. */
const PROBLEM_CRASH = {
  id: "0badc0de",
  kind: "crashed",
  unit: "eva-sync.service",
  process: "eva-sync",
  signal: "SEGV",
  result: null,
  title: "eva-sync.service crashed (SIGSEGV)",
  first: 1791446400,
  last: 1791450000,
  count: 3,
  dismissed: false,
  documented: null,
  sent: null,
};
const PROBLEM_FULL = {
  id: "5ca1ab1e",
  kind: "failed",
  unit: "filler.service",
  process: null,
  signal: null,
  result: "exit-code",
  title: "filler.service failed (exit-code)",
  first: 1791440000,
  last: 1791440000,
  count: 1,
  dismissed: false,
  sent: null,
  documented: {
    id: "out-of-room",
    page: "troubleshooting/out-of-room",
    title: { en: "Out of room", sk: "Nedostatok miesta", de: "Kein Platz mehr" },
  },
};
const PROBLEM_OOM = {
  id: "feedface",
  kind: "out-of-memory",
  unit: null,
  process: "ollama",
  signal: null,
  result: null,
  title: "ollama was stopped: out of memory",
  first: 1791400000,
  last: 1791400000,
  count: 1,
  dismissed: true,
  documented: null,
  sent: null,
};
/* `sending` is what GET .../send answers once the owner presses Send. */
const stubProblems =
  (sending: Record<string, unknown> = { state: "idle" }) =>
  async (page: Page) => {
    let sent = false;
    await page.route("**/api/problems", (route) =>
      json(route, 200, {
        reporting: { repository: "dasmatus/losos" },
        problems: [PROBLEM_CRASH, PROBLEM_FULL, PROBLEM_OOM],
      }),
    );
    await page.route("**/api/problems/*", (route) =>
      json(route, 200, {
        title: `${PROBLEM_CRASH.title} [${PROBLEM_CRASH.id}]`,
        body: [
          PROBLEM_CRASH.title,
          "",
          "### What happened",
          "",
          "eva-sync.service crashed 3 times in the last hour.",
          "",
          "### Journal",
          "",
          "eva-sync: the calendar answered with something it cannot read",
          "eva-sync: segmentation fault in the iCalendar reader",
          "",
          "### Machine",
          "",
          "LosOS 0.9.4 on x86_64, 15.5 GiB of memory, kernel 6.12",
          "",
        ].join("\n"),
        problem: PROBLEM_CRASH,
      }),
    );
    await page.route("**/api/problems/*/*", (route) => {
      if (route.request().method() === "POST") {
        sent = true;
        return json(route, 202, { state: "starting", repository: "dasmatus/losos" });
      }
      return json(route, 200, sent ? sending : { state: "idle" });
    });
  };
const openReport = async (page: Page, t: Translator) => {
  await page
    .getByRole("button", { name: t("problems.readAndSend") })
    .first()
    .click();
  await page.getByTestId("problem-report-body").waitFor();
  await settle(page);
};

/* ── Sheets: a household-budget workbook, one sheet of costs. ──────────
 * A Subtotal formula per row (=Qty*Price) and a total row summing it;
 * stubbed the way tests/sheets.browser.ts stubs /sheets/api/, the same
 * shapes losos-sheets answers: fields {id,sheet,name,kind,position,column},
 * rows {_row, cells:{cN:{raw,value}}}, charts [], cells {ok}. */
const SHEET_ID = "sheet01";
const SHEET_FIELDS = [
  { id: "f1", sheet: SHEET_ID, name: "Item", kind: "text", position: 0, column: "c0" },
  { id: "f2", sheet: SHEET_ID, name: "Qty", kind: "number", position: 1, column: "c1" },
  { id: "f3", sheet: SHEET_ID, name: "Price", kind: "number", position: 2, column: "c2" },
  { id: "f4", sheet: SHEET_ID, name: "Subtotal", kind: "formula", position: 3, column: "c3" },
];
/* Six realistic costs, then a total. Subtotal = Qty*Price; the total sums
 * the Subtotal column. */
const COSTS: [string, number, number][] = [
  ["Rent", 1, 850],
  ["Groceries", 4, 55.5],
  ["Electricity", 1, 68.4],
  ["Water", 1, 41.2],
  ["Internet", 1, 29.9],
  ["Transport", 2, 45],
];
const round2 = (n: number) => Math.round(n * 100) / 100;
const COST_ROWS = COSTS.map(([item, qty, price], i) => ({
  _row: i + 2,
  cells: {
    c0: { raw: item, value: item },
    c1: { raw: qty, value: qty },
    c2: { raw: price, value: price },
    c3: { raw: "=Qty*Price", value: round2(qty * price) },
  },
}));
const TOTAL_ROW = COSTS.reduce((sum, [, qty, price]) => sum + round2(qty * price), 0);
const SHEET_ROWS = [
  ...COST_ROWS,
  {
    _row: COST_ROWS.length + 2,
    cells: {
      c0: { raw: "Total", value: "Total" },
      c3: { raw: `=SUM(Subtotal2:Subtotal${COST_ROWS.length + 1})`, value: round2(TOTAL_ROW) },
    },
  },
];
const stubSheets = async (page: Page): Promise<void> => {
  const base = `**/sheets/api/workbooks/demo01/sheets/${SHEET_ID}`;
  await page.route("**/sheets/api/workbooks", (route) =>
    json(route, 200, [{ id: "demo01", name: "Household budget" }]),
  );
  await page.route("**/sheets/api/workbooks/demo01/sheets", (route) =>
    json(route, 200, [{ id: SHEET_ID, name: "Costs", fields: SHEET_FIELDS }]),
  );
  await page.route(`${base}/rows`, (route) => json(route, 200, SHEET_ROWS));
  await page.route(`${base}/charts`, (route) => json(route, 200, []));
  await page.route(`${base}/charts/*`, (route) => json(route, 200, { ok: true }));
  await page.route(`${base}/cells`, (route) => json(route, 200, { ok: true }));
  await page.route(`${base}/styles`, (route) => json(route, 200, { ok: true }));
  await page.route(`${base}/merges/set`, (route) => json(route, 200, { ok: true }));
  await page.route(`${base}/merges/clear`, (route) => json(route, 200, { ok: true }));
  await page.route(`${base}/rows/shift`, (route) => json(route, 200, { ok: true, row: 2 }));
};

/* ── Pages (src/pages/): the Overview changed, Storage and About shipped;
 * the changed Overview, edited, docked beside it. ─────────────────────── */
const PAGE_AT = "2026-10-08T09:30:00Z";
const PAGE_BY = "matus";
const PAGES_SHIPPED_STYLE = null;
/* A changed Overview: a welcome heading, a paragraph, a button and Apps. */
const OVERVIEW_SOURCE = [
  "# Welcome to mattbox",
  "",
  "Everything on this box lives here. Install an app whenever you need one.",
  "",
  '<Button href="/apps" variant="secondary">Open the apps</Button>',
  "",
  "<Apps hideStorage />",
  "",
].join("\n");
const OVERVIEW_DEFAULT = "<BoxName />\n\n<Applying />\n\n<Apps />\n\n<Glance />\n";
/* What tests/pages.browser.ts calls list(): rendered HTML per changed page. */
const pagesList = () => ({
  pages: {
    overview: { html: renderedPage(OVERVIEW_SOURCE, "overview"), at: PAGE_AT, by: PAGE_BY },
  },
  style: PAGES_SHIPPED_STYLE,
});
/* The Look pane's Pages section: Overview Changed, Storage/About As shipped. */
const PAGES_LIST = {
  pages: {
    overview: { html: "<p>Welcome back to mattbox.</p>", at: PAGE_AT, by: PAGE_BY },
  },
  style: null,
};
const stubLookPages = async (page: Page): Promise<void> => {
  await page.route("**/api/pages", (route) => json(route, 200, PAGES_LIST));
};
const stubPagesEditor = async (page: Page): Promise<void> => {
  await page.route("**/api/pages", (route) => json(route, 200, pagesList()));
  await page.route("**/api/pages/**", (route) => {
    const method = route.request().method();
    const url = new URL(route.request().url());
    const id = decodeURIComponent(url.pathname.split("/").pop()!);
    if (id === "style.css") {
      if (method === "GET") return json(route, 404, { error: "no stylesheet" });
      return json(route, 200, pagesList());
    }
    if (method === "GET") {
      return json(route, 200, {
        id,
        source: id === "overview" ? OVERVIEW_SOURCE : OVERVIEW_DEFAULT,
        default: id === "overview" ? OVERVIEW_DEFAULT : OVERVIEW_DEFAULT,
        custom: id === "overview",
        defaultChanged: false,
        history:
          id === "overview"
            ? [{ commit: "c1", at: PAGE_AT, by: PAGE_BY, message: "Welcome on the Overview" }]
            : [],
      });
    }
    return json(route, 200, pagesList());
  });
};

/* ── Notes (src/cloud/notes/, src/notes/): one note open in LosOS Cloud's
 * Notes view, on the kitchen-garden vault in tests/fixtures/vault. ──────
 * The index is made here the way tests/notes.browser.ts makes it. */
const NOTES_FIXTURE = "tests/fixtures/vault";
const NOTES_ROOT = "Notes";
function scanNote(text: string): { title: string | null; aliases: string[]; tags: string[]; links: { target: string; embed: boolean }[]; private: boolean } {
  const front = /^---\n([\s\S]*?)\n---\n/.exec(text);
  const yaml = front?.[1] ?? "";
  const body = front === null ? text : text.slice(front[0].length);
  const list = (key: string): string[] => {
    const m = new RegExp(`^${key}:\\s*(.*)$`, "m").exec(yaml);
    if (m === null) return [];
    return m[1]!.replace(/^\[|\]$/g, "").split(",").map((s) => s.trim()).filter(Boolean);
  };
  const tags = new Set(list("tags"));
  const prose = body.replace(/```[\s\S]*?```/g, "").replace(/`[^`]*`/g, "");
  for (const m of prose.matchAll(/(?:^|\s)#([\p{L}_\-/][\p{L}\p{N}_\-/]*)/gu)) tags.add(m[1]!);
  const links = [...prose.matchAll(/(!?)\[\[([^\]|#]+)/g)].map((m) => ({ target: m[2]!, embed: m[1] === "!" }));
  return { title: null, aliases: list("aliases"), tags: [...tags], links, private: /^private:\s*true\s*$/m.test(yaml) };
}
const stubNotes = async (page: Page): Promise<void> => {
  const files = new Map<string, string>();
  for await (const rel of new Bun.Glob("**/*").scan({ cwd: NOTES_FIXTURE, dot: true }))
    files.set(rel, await Bun.file(`${NOTES_FIXTURE}/${rel}`).text());
  let nextId = 100;
  const ids = new Map<string, number>();
  const idOf = (p: string): number => {
    if (!ids.has(p)) ids.set(p, nextId++);
    return ids.get(p)!;
  };
  const vaultIndex = () => {
    const notes: unknown[] = [];
    const canvases: unknown[] = [];
    const attachments: unknown[] = [];
    const folders = new Set<string>();
    for (const [p, text] of files) {
      if (p.includes("/")) folders.add(p.slice(0, p.lastIndexOf("/")));
      const row = { id: idOf(p), path: p, size: text.length, mtime: 1, etag: "e1" };
      if (p.endsWith(".md") || p.endsWith(".note")) notes.push({ ...row, ...scanNote(text) });
      else if (p.endsWith(".canvas")) canvases.push({ ...row, ...scanNote(text) });
      else attachments.push({ id: idOf(p), path: p, mime: "image/svg+xml", size: text.length });
    }
    return { root: NOTES_ROOT, name: NOTES_ROOT, folderId: 7, notes, canvases, files: attachments, folders: [...folders].sort() };
  };
  await page.route("**/cloud/api/**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const p = url.pathname.slice("/cloud/api".length);
    if (p === "/me") return json(route, 200, { login: "matus", name: "Matus", email: "", used: 1e9, free: 9e9, product: "LosOS Cloud" });
    if (p === "/notes/vault") {
      if (url.searchParams.get("path") !== NOTES_ROOT) return json(route, 404, { code: "notFound", error: "no such folder" });
      return json(route, 200, vaultIndex());
    }
    if (p === "/notes/search") return json(route, 200, { hits: [] });
    if (p === "/notes/root") return json(route, 200, { root: NOTES_ROOT });
    if (p === "/files/folder" && req.method() === "POST") {
      return json(route, 201, { id: 7, path: NOTES_ROOT, name: NOTES_ROOT, dir: true, size: 0, mtime: 1, etag: "x", mime: "", favorite: false });
    }
    if (p === "/files/content") {
      const rel = (url.searchParams.get("path") ?? "").replace(new RegExp(`^${NOTES_ROOT}/`), "");
      const text = files.get(rel);
      if (text === undefined) return json(route, 404, { code: "notFound", error: "no such file" });
      return route.fulfill({ status: 200, contentType: rel.endsWith(".svg") ? "image/svg+xml" : "text/markdown", headers: { etag: `"e1"` }, body: text });
    }
    if (p === "/kb" && req.method() === "GET") return json(route, 200, { available: true, sites: [] });
    if (p === "/trash") return json(route, 200, { entries: [], days: 30 });
    if (p === "/files") {
      const entry = (name: string, dir: boolean) => ({ id: dir ? 7 : 8, path: name, name, dir, size: 0, mtime: 1, etag: "x", mime: dir ? "" : "text/plain", favorite: false });
      return json(route, 200, { folder: entry("", true), entries: [entry(NOTES_ROOT, true)] });
    }
    return json(route, 200, {});
  });
  await page.route("**/kb/api/**", (route) => json(route, 404, { code: "notFound", error: "no such site" }));
  await page.route("**/auth/**", (route) => route.fulfill({ status: 200, contentType: "text/html", body: "<p>LosOS Login</p>" }));
};

/* ── LosOS Office, Markdown (src/cloud/office/markdown/): a note and a
 * presentation inside LosOS Cloud, the shared editor offline over a stubbed
 * cloud, routes and entry shapes as tests/office-markdown.browser.ts. ── */
const OFFICE_ME = {
  login: "matus",
  name: "Matus",
  email: "matus@mattbox.local",
  used: 1e9,
  free: 9e9,
  product: "LosOS Cloud",
};
const officeEntry = (id: number, path: string, mime = "text/markdown") => ({
  id,
  path,
  name: path.split("/").pop(),
  dir: false,
  size: 1,
  mtime: 1,
  etag: "x",
  mime,
  favorite: false,
});
/* A short note: a heading, a paragraph, a list, a link. */
const OFFICE_NOTES_MD = [
  "# Garden plan",
  "",
  "Notes from Matus and Eva for the plot, written on mattbox on 2026-10-08.",
  "",
  "- Compost the raised beds before winter",
  "- Order seed potatoes from the co-op",
  "- Fix the vent in the greenhouse",
  "",
  "More in the [seed catalogue](https://example.org/seeds).",
  "",
].join("\n");
/* A four-slide presentation in Markdown: `slides: true`, `---` separators. */
const OFFICE_DECK_MD = [
  "---",
  "slides: true",
  "---",
  "",
  "# Garden plan",
  "",
  "Matus and Eva · mattbox · 2026-10-08",
  "",
  "---",
  "",
  "## Beds and water",
  "",
  "- Four raised beds, composted",
  "- Water early, twice a week",
  "- Drip line along the south side",
  "",
  "---",
  "",
  "## Budget",
  "",
  "- Seeds: 48 EUR",
  "- Compost: 30 EUR",
  "- Drip line: 62 EUR",
  "- Total: 140 EUR",
  "",
  "---",
  "",
  "## Thanks",
  "",
  "Questions? Eva and Matus.",
  "",
].join("\n");
const OFFICE_NOTES = officeEntry(77, "Garden notes.md");
const OFFICE_DECK = officeEntry(78, "Garden plan.md");
const stubOfficeMarkdown =
  (opened: ReturnType<typeof officeEntry>, listed: unknown[]) =>
  async (page: Page): Promise<void> => {
    await page.route("**/cloud/api/**", async (route) => {
      const req = route.request();
      const url = new URL(req.url());
      const p = url.pathname.slice("/cloud/api".length);
      if (p === "/me") return json(route, 200, OFFICE_ME);
      if (p === "/files")
        return json(route, 200, { folder: { ...officeEntry(1, ""), dir: true }, entries: listed });
      if (p === "/files/content" && req.method() === "PUT") {
        const at = url.searchParams.get("path") ?? "";
        return json(route, 201, officeEntry(500, at));
      }
      if (p === "/files/content")
        return route.fulfill({
          status: 200,
          contentType: "image/png",
          body: Buffer.from(await Bun.file(SALMON).arrayBuffer()),
        });
      const byId = /^\/files\/by-id\/(\d+)$/.exec(p);
      if (byId)
        return Number(byId[1]) === opened.id
          ? json(route, 200, opened)
          : json(route, 404, { code: "notFound", error: "no" });
      if (p === "/collab/doc")
        return json(route, 200, {
          name: opened.name,
          owner: "matus",
          box: "mattbox.local",
          perm: "edit",
          remote: false,
          me: { name: "Matus", address: "matus@mattbox.local" },
        });
      if (p === "/notes/root") return json(route, 200, { root: null });
      if (p === "/notes/vault")
        return json(route, 200, { root: "", name: "Files", folderId: 1, notes: [], canvases: [], files: [], folders: [] });
      if (p === "/office/open") return json(route, 500, { error: "no embedded editor" });
      return json(route, 200, {});
    });
    await page.route("**/auth/**", (route) =>
      route.fulfill({ status: 200, contentType: "text/html", body: "<p>LosOS Login</p>" }),
    );
    // The shared editor's socket meets no box here; it stays offline.
    await page.routeWebSocket("**/cloud/api/collab/**", (ws) => {
      void ws.close({ code: 4499 });
    });
  };
/* Offline the editor takes typing; a fresh page starts empty. */
const openOfficeMarkdown = async (page: Page, text: string) => {
  await page.locator("[data-markdown-office]").waitFor();
  const editor = page.locator(".cm-content");
  await editor.waitFor();
  await page.locator('[data-testid="office-saved"]').waitFor();
  await editor.click();
  await page.keyboard.press("Control+A");
  await page.keyboard.press("Delete");
  await page.keyboard.insertText(text);
  await settle(page, 800);
  await page.evaluate(() => window.scrollTo(0, 0));
};

const SHOTS: Shot[] = [
  // ── The television, at 1080p. The desk shots below are not retaken. ──
  {
    ...TV,
    name: "tv-home",
    path: "/",
    langs: true,
    act: tvReady,
  },
  {
    ...TV,
    name: "tv-home-dark",
    path: "/",
    theme: "dark",
    act: tvReady,
  },
  {
    ...TV,
    name: "tv-moved",
    path: "/",
    act: async (page, t) => {
      await tvReady(page, t);
      await page.keyboard.press("ArrowRight");
      await settle(page, 150);
    },
  },
  // ── The admin pages ──────────────────────────────────────────────────
  { name: "overview", path: "/", langs: true },
  { name: "overview-dark", path: "/", theme: "dark", langs: true },
  {
    name: "overview-phone",
    path: "/",
    viewport: { width: 390, height: 844 },
    langs: true,
  },
  {
    name: "overview-phone-sheet",
    path: "/",
    viewport: { width: 390, height: 844 },
    langs: true,
    act: async (page) => {
      // More, the last tab of the bottom bar, raises every section as a sheet.
      await page
        .locator('[data-slot="bottom-nav"] button[aria-haspopup="dialog"]')
        .click();
      await settle(page);
    },
  },
  {
    name: "overview-not-answering",
    path: "/",
    health: false,
    crop: { down: OVERVIEW_CARD },
    langs: true,
  },
  {
    name: "overview-almost-full",
    path: "/",
    storage: STORAGE_FULL,
    crop: { down: OVERVIEW_CARD },
    langs: true,
  },
  {
    name: "overview-apply-failed",
    path: "/",
    status: {
      state: "failed",
      progress: 100,
      job: "7",
      message: "nixos-rebuild exited with status 1",
    },
    crop: { down: OVERVIEW_CARD },
    langs: true,
  },
  {
    name: "unlock-dialog",
    path: "/",
    signedIn: false,
    board: null,
    crop: "dialog",
    langs: true,
  },
  {
    name: "unlock-spare-key",
    path: "/",
    signedIn: false,
    crop: "dialog",
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("shell.signIn.useKey") })
        .click();
      await settle(page);
    },
  },
  {
    name: "unlock-refused",
    path: "/",
    signedIn: false,
    crop: "dialog",
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("shell.signIn.useKey") })
        .click();
      await page.locator("input#admin-key").fill("b".repeat(64));
      await page
        .getByRole("button", { name: t("shell.signIn.unlock"), exact: true })
        .click();
      await settle(page, 800);
    },
  },
  { name: "apps", path: "/apps", langs: true },
  {
    name: "apps-find-more",
    path: "/apps",
    langs: true,
    act: async (page, t) => {
      const search = page.getByPlaceholder(t("panes.apps.searchPlaceholder"));
      await search.fill("media");
      await page.keyboard.press("Enter");
      await settle(page, 1000);
      // The results with the installed apps above them, not the app settings.
      await search.evaluate((el) => {
        el.closest("section")!.previousElementSibling!.scrollIntoView({
          block: "start",
        });
        window.scrollBy(0, -72);
      });
      await settle(page);
    },
  },
  {
    name: "apps-install",
    path: "/apps",
    langs: true,
    act: async (page, t) => {
      await page
        .getByPlaceholder(t("panes.apps.searchPlaceholder"))
        .fill("media");
      await page.keyboard.press("Enter");
      await settle(page, 1000);
      await page
        .getByRole("button", {
          name: t("install.buttonLabel", { name: "jellyfin" }),
        })
        .click();
      await page
        .locator("dialog[open] summary", { hasText: "service" })
        .click();
      await settle(page, 800);
    },
  },
  /* The box-wide settings of both apps, with the trash emptied after two
   * weeks. */
  {
    name: "apps-site-settings",
    path: "/apps",
    langs: true,
    act: async (page) => {
      for (const id of ["accordion-cloud", "accordion-repos"])
        await page.getByTestId(id).getByRole("button").first().click();
      await settle(page, 600);
      await page.evaluate(() => window.scrollTo(0, 0));
    },
    overrides: { "cloud.trashDays": "14" },
    crop: {
      selector: '[data-testid="site-cloud"], [data-testid="site-repos"]',
      pad: 8,
    },
  },
  { name: "storage", path: "/storage", crop: "fit", langs: true },
  {
    name: "storage-shared",
    path: "/storage",
    storage: STORAGE_SHARED,
    state: { mode: "mesh", sharing: true },
    settings: { ...JOINED, sharingMyStorage: true },
    crop: "fit",
    langs: true,
  },
  {
    name: "storage-use-reserve",
    path: "/storage",
    crop: "dialog",
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("panes.storage.useReserve") })
        .click();
      await settle(page);
    },
  },
  { name: "mesh-none", path: "/mesh", crop: "fit", langs: true },
  { name: "mesh-none-dark", path: "/mesh", theme: "dark", crop: "fit", langs: true },
  {
    name: "mesh-edgeless",
    path: "/mesh",
    edge: EDGE_EDGELESS,
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-edgeless-dark",
    path: "/mesh",
    theme: "dark",
    edge: EDGE_EDGELESS,
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-searching",
    path: "/mesh",
    edge: EDGE_SEARCHING,
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-searching-dark",
    path: "/mesh",
    edge: EDGE_SEARCHING,
    theme: "dark",
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-list",
    path: "/mesh",
    edge: EDGE_LIST,
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-list-dark",
    path: "/mesh",
    edge: EDGE_LIST,
    theme: "dark",
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-detail",
    path: "/mesh",
    edge: EDGE_LIST,
    crop: "dialog",
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("panes.mesh.edge.info") })
        .nth(1)
        .click();
      await settle(page);
    },
  },
  {
    name: "mesh-detail-dark",
    path: "/mesh",
    edge: EDGE_LIST,
    theme: "dark",
    crop: "dialog",
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("panes.mesh.edge.info") })
        .nth(1)
        .click();
      await settle(page);
    },
  },
  {
    name: "mesh-gone",
    path: "/mesh",
    edge: EDGE_LIST_GONE,
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-gone-dark",
    path: "/mesh",
    edge: EDGE_LIST_GONE,
    theme: "dark",
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-official",
    path: "/mesh",
    edge: EDGE_OFFICIAL,
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-company",
    path: "/mesh",
    edge: EDGE_COMPANY,
    market: MARKET_UNOFFICIAL,
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-two-edges",
    path: "/mesh",
    edge: EDGE_BOTH,
    settings: JOINED,
    crop: "fit",
    langs: true,
  },
  {
    name: "mesh-warning-tooltip",
    path: "/mesh",
    edge: EDGE_COMPANY,
    market: MARKET_UNOFFICIAL,
    crop: { selector: "main", pad: 8, through: "main section" },
    langs: true,
    act: async (page) => {
      await page.locator('[data-edge-sign="warning"]').first().hover();
      await settle(page, 800);
    },
  },
  { name: "market-soon", path: "/mesh", edge: EDGE_OFFICIAL },
  {
    name: "mesh-manage",
    path: "/mesh",
    edge: EDGE_MANAGED,
    crop: { selector: 'section:has([data-option="edge-manage"])', pad: 16 },
    langs: true,
  },
  // ── A company edge's manage page ─────────────────────────────────────
  { name: "edge-manage-boxes", path: "/manage/", full: true, langs: true },
  {
    name: "edge-manage-box",
    path: "/manage/boxes/mattbox",
    full: true,
    langs: true,
  },
  {
    name: "settings-network",
    path: "/settings/network",
    crop: "fit",
    langs: true,
  },
  {
    name: "settings-users",
    path: "/settings/users",
    me: ME_OWNER,
    full: true,
    crop: "fit",
    langs: true,
  },
  {
    name: "settings-account",
    path: "/settings/account",
    me: ME_OWNER,
    full: true,
    crop: "fit",
    langs: true,
  },
  { name: "settings-network-full", path: "/settings/network", full: true },
  {
    name: "settings-domain-stripe",
    path: "/settings/network",
    full: true,
    edge: EDGE_OFFICIAL,
    domains: DOMAINS_UNVOUCHED,
  },
  {
    name: "settings-domain-ready",
    path: "/settings/network",
    full: true,
    edge: EDGE_OFFICIAL,
    settings: { ...SETTINGS, proxyEnable: true },
    domains: DOMAINS_READY,
  },
  {
    name: "custom-domain",
    path: "/settings/network",
    edge: EDGE_OFFICIAL,
    settings: { ...SETTINGS, proxyEnable: true },
    domains: DOMAINS_READY,
    crop: { selector: '[data-testid="custom-domains"]', pad: 12 },
    langs: true,
  },
  {
    name: "settings-apply-bar",
    path: "/settings/network",
    crop: "fit",
    langs: true,
    act: async (page) => {
      await page.getByRole("textbox").first().fill("kitchenbox");
      await settle(page);
    },
  },
  {
    name: "settings-apply-invalid",
    path: "/settings/network",
    crop: "fit",
    langs: true,
    act: async (page) => {
      await page.getByRole("textbox").first().fill("kitchen box");
      await settle(page);
    },
  },
  { name: "settings-hardware", path: "/settings/hardware" },
  {
    name: "settings-security",
    path: "/settings/security",
    crop: "fit",
    langs: true,
  },
  {
    name: "settings-look",
    path: "/settings/look",
    look: LOOK_TIDE,
    langs: true,
  },
  { name: "settings-about", path: "/settings/about", langs: true },
  /* The first-run tour, one shot per step, over the overview it opens on.
   * Under reduced motion each scene shows its composed still, so the
   * pictures do not depend on timing. `tour` is the first step again, in
   * every language, for the first-run page. */
  ...[1, 2, 3, 4, 5, 6].flatMap((step) =>
    (
      [
        ["", "light"],
        ["-dark", "dark"],
        ...(step === 1
          ? [
              ["-phone", "light"],
              ["", "light", "tour"],
            ]
          : []),
      ] as [string, "light" | "dark", ...string[]][]
    ).map(([suffix, theme, name]): Shot => ({
      name: name ?? `tour-${step}${suffix}`,
      path: "/",
      theme,
      ...(suffix === "-phone" ? { viewport: { width: 390, height: 844 } } : {}),
      ...(name ? { langs: true } : {}),
      reducedMotion: "reduce",
      act: async (page, t) => {
        // As the wizard's Finish leaves it: the tour pending over the overview.
        await page.evaluate(() =>
          window.localStorage.setItem("losos-tour", "pending"),
        );
        await page.reload({ waitUntil: "networkidle" });
        const tour = page.getByTestId("tour");
        await tour.waitFor();
        if (step > 1)
          await tour
            .getByRole("button", { name: t("tour.step", { n: step }) })
            .click();
        await settle(page, 700);
        await hideToasts(page);
      },
    })),
  ),
  { name: "settings-reset", path: "/settings/reset", langs: true },
  {
    name: "settings-reset-dialog",
    path: "/settings/reset",
    crop: "dialog",
    langs: true,
    act: async (page, t) => {
      await page.getByRole("button", { name: t("panes.reset.button") }).click();
      await settle(page);
    },
  },
  { name: "settings-backup", path: "/settings/backup", langs: true },
  {
    name: "settings-backup-glacier",
    path: "/settings/backup",
    langs: true,
    act: async (page, t) => {
      await page
        .getByTestId("backup-target")
        .getByRole("button", { name: t("panes.backup.target.change") })
        .click();
      await page
        .getByTestId("backup-target-form")
        .getByLabel(t("panes.backup.target.class"))
        .selectOption("deepArchive");
      await settle(page);
    },
  },
  {
    name: "settings-erase-dialog",
    path: "/settings/reset",
    langs: true,
    act: async (page, t) => {
      await page.getByRole("button", { name: t("panes.erase.button") }).click();
      await settle(page);
    },
  },
  {
    name: "settings-erase-countdown",
    path: "/settings/reset",
    backup: BACKUP_COUNTDOWN,
    langs: true,
  },
  {
    name: "settings-ai",
    path: "/settings/ai",
    langs: true,
    full: true,
    act: async (page, t) => {
      await page.getByTestId("ai-pane").waitFor();
      const onDevice = page.getByTestId("ai-on-device");
      await onDevice.waitFor();
      const pick = onDevice.locator("select").first();
      const options = await pick.locator("option").allTextContents();
      const wanted = [
        t("settings.ai.onDevice.auto"),
        t("settings.ai.onDevice.device"),
        t("settings.ai.onDevice.box"),
      ];
      if (options.length !== 3 || wanted.some((label, i) => options[i] !== label)) {
        throw new Error(`On this device options: got ${JSON.stringify(options)}, wanted ${JSON.stringify(wanted)}`);
      }
      await settle(page, 800);
    },
  },
  { name: "settings-advanced", path: "/settings/advanced", langs: true },
  {
    name: "settings-history",
    path: "/settings/history",
    crop: "fit",
    langs: true,
  },
  {
    name: "settings-search",
    path: "/settings/security",
    act: async (page, t) => {
      await page
        .getByRole("button", {
          name: t("palette.open", { shortcut: "" }).split("(")[0]!.trim(),
        })
        .first()
        .click();
      await page.getByPlaceholder(t("palette.placeholder")).fill("usb");
      await settle(page);
    },
  },
  {
    name: "overview-tide",
    path: "/",
    look: LOOK_TIDE,
    board: {
      ...BOARD,
      widgets: [
        { id: "h", source: { kind: "hand", id: "w1" } },
        ...BOARD.widgets.slice(0, 3),
      ],
    },
    langs: true,
  },
  {
    name: "widget-gallery",
    path: "/",
    board: { version: 1, widgets: [] },
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("widgets.board.add") })
        .first()
        .click();
      await settle(page, 800);
    },
  },
  {
    name: "widget-build-one",
    path: "/",
    board: { version: 1, widgets: [] },
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("widgets.board.add") })
        .first()
        .click();
      await settle(page);
      await page
        .getByRole("button", { name: t("widgets.gallery.buildOne") })
        .first()
        .click();
      await settle(page, 800);
    },
  },
  {
    name: "widget-write-one",
    path: "/",
    look: LOOK_TIDE,
    board: { version: 1, widgets: [] },
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("widgets.board.add") })
        .first()
        .click();
      await settle(page);
      await page
        .getByRole("button", { name: t("look.gallery.writeOne") })
        .first()
        .click();
      await settle(page, 1200);
    },
  },
  /* The panes the handbook describes in prose and that had no picture. */
  {
    name: "settings-logs",
    path: "/settings/logs",
    stub: stubLogs(),
    crop: "fit",
    langs: true,
  },
  {
    name: "settings-problems",
    path: "/settings/problems",
    stub: stubProblems(),
    crop: "fit",
    langs: true,
  },
  {
    name: "settings-problems-report",
    path: "/settings/problems",
    stub: stubProblems(),
    crop: "dialog",
    langs: true,
    act: openReport,
  },
  {
    name: "settings-problems-code",
    path: "/settings/problems",
    stub: stubProblems({
      state: "sign-in",
      uri: "https://github.com/login/device",
      code: "WDJB-MJHT",
      expires: 900,
    }),
    crop: "dialog",
    langs: true,
    act: async (page, t) => {
      await openReport(page, t);
      await page.getByTestId("problem-note").fill("After a phone sync.");
      await page.getByTestId("problem-send").click();
      await page.getByTestId("problem-code").waitFor({ timeout: 8000 });
      await settle(page);
    },
  },
  /* LosOS Sheets: the household-budget workbook's Costs sheet, ribbon up,
   * a Subtotal formula cell clicked so the formula bar shows =Qty*Price. */
  {
    name: "sheets-grid",
    path: "/sheets",
    stub: stubSheets,
    viewport: { width: 1280, height: 900 },
    crop: "fit",
    langs: true,
    act: async (page) => {
      await page.getByLabel("Subtotal 2", { exact: true }).click();
      await settle(page);
    },
  },
  /* Settings > Look, Pages section (administrators): Overview Changed,
   * Storage and About As shipped, the stylesheet row under them. */
  {
    name: "settings-look-pages",
    path: "/settings/look",
    stub: stubLookPages,
    crop: { selector: '[data-testid="pages-section"]', pad: 24 },
    langs: true,
  },
  /* The changed Overview opened in the editor docked beside the page. */
  {
    name: "pages-editor",
    path: "/settings/look",
    stub: stubPagesEditor,
    langs: true,
    act: async (page, t) => {
      await page
        .getByRole("button", { name: t("pages.edit", { name: t("pages.page.overview") }) })
        .click();
      await page.waitForURL(/\/$/);
      await page.getByTestId("page-editor").waitFor();
      await settle(page, 800);
    },
  },
  /* LosOS Cloud Notes: one note open, with a checklist, a wikilink and the
   * backlinks panel beside it. */
  {
    name: "notes-open",
    path: `/cloud/notes?vault=${NOTES_ROOT}&note=Home.md`,
    stub: stubNotes,
    langs: true,
    act: async (page) => {
      await page.waitForSelector('[data-note="Home.md"] .note-body h1');
      await page.waitForSelector('[data-side="backlinks"]');
      await page.evaluate(() => window.scrollTo(0, 0));
      await settle(page, 800);
    },
  },
  /* LosOS Office, Markdown: a short note, written beside its reading. */
  {
    name: "office-markdown",
    path: `/cloud/office/${OFFICE_NOTES.id}`,
    stub: stubOfficeMarkdown(OFFICE_NOTES, [OFFICE_NOTES]),
    langs: true,
    crop: "fit",
    act: async (page, _t) => {
      await openOfficeMarkdown(page, OFFICE_NOTES_MD);
    },
  },
  /* LosOS Office, a Markdown presentation: four slides, the strip, the
   * current slide beside the text. */
  {
    name: "office-slides",
    path: `/cloud/office/${OFFICE_DECK.id}`,
    stub: stubOfficeMarkdown(OFFICE_DECK, [OFFICE_DECK]),
    langs: true,
    crop: "fit",
    act: async (page, _t) => {
      await openOfficeMarkdown(page, OFFICE_DECK_MD);
      await page.locator("[data-markdown-office][data-deck]").waitFor();
      await page.getByTestId("md-strip").waitFor();
      await settle(page, 500);
    },
  },
  /* Reporting a message: Eva's message's menu, Report, the dialog that
   * points first at police and hotlines, then tells the box's moderators
   * with a reference, never the text. */
  {
    name: "chat-report-message",
    path: "/chat/",
    me: CHAT_ME,
    chat: chatWithEva(false),
    langs: true,
    crop: "dialog",
    stub: async (page) => {
      await page.route("**/api/reports", (route) => json(route, 200, { id: "rep_2026_10_08" }));
    },
    act: async (page, t) => {
      await openRoom(page, t, "Eva");
      const message = page.locator('[data-event-id="$plan"]').first();
      await message.waitFor();
      await message.click({ button: "right" });
      await page.getByRole("menuitem", { name: t("report.action"), exact: true }).click();
      await page.getByTestId("report-dialog").waitFor();
      await settle(page, 500);
    },
  },
  /* Pins: the sidebar with six, and the list open on a LosOS Cloud folder. */
  { name: "pins-overview", path: "/", pins: PINS, langs: true },
  {
    name: "pins-dialog",
    path: "/",
    pins: PINS,
    langs: true,
    act: async (page, t) => {
      await openPins(page, t);
      const dialog = page.locator("dialog[open]");
      await dialog.getByRole("tab", { name: t("pins.tab.files") }).click();
      await dialog
        .getByRole("button", {
          name: t("pins.files.open", { name: "Documents" }),
        })
        .click();
      await settle(page, 800);
    },
  },
  {
    name: "settings-hardware-sk-dark",
    path: "/settings/hardware",
    lang: "sk",
    theme: "dark",
  },
  { name: "overview-de-dark", path: "/", lang: "de", theme: "dark" },
  {
    name: "market-open",
    path: "/settings/market",
    edge: EDGE_OFFICIAL,
    market: MARKET_OPEN,
    settings: JOINED,
    langs: true,
  },
  {
    name: "market-slots",
    path: "/settings/market",
    edge: EDGE_OFFICIAL,
    market: MARKET_SLOTS,
    settings: JOINED,
    full: true,
  },
  {
    name: "market-ai",
    path: "/settings/market",
    edge: EDGE_OFFICIAL,
    market: MARKET_AI,
    llm: LLM,
    settings: JOINED,
    overrides: LENDING,
    full: true,
  },
  {
    name: "market-lend",
    path: "/settings/market",
    edge: EDGE_OFFICIAL,
    market: MARKET_AI,
    llm: LLM,
    settings: JOINED,
    overrides: LENDING,
    crop: { selector: '[data-testid="lend-memory"]', pad: 24 },
  },
  // ── LosOS Chat ───────────────────────────────────────────────────────
  /* The conversation with Eva while she writes: "Eva is typing…" above the
   * messages and under her name in the list. */
  {
    name: "chat",
    path: "/chat/",
    me: CHAT_ME,
    chat: chatWithEva(true),
    langs: true,
    act: async (page, t) => {
      await openRoom(page, t, "Eva");
      await page.getByText(t("chat.typing.one", { name: "Eva" })).first().waitFor();
      await settle(page, 800);
    },
  },
  {
    name: "chat-super-duper-secure",
    path: "/chat/#/super-duper-secure/contact/1",
    me: CHAT_ME,
    chat: chatWithEva(false),
    stub: async (page) => {
      await page.route("**/api/chat/super-duper-secure", (route) => json(route, 200, { on: true, suggestions: false, model: false }));
      await page.route("**/api/chat/super-duper-secure/chats", (route) =>
        json(route, 200, { chats: [{ kind: "contact", id: 1, name: "Eva", ready: true }] }),
      );
      await page.route("**/api/chat/super-duper-secure/messages**", (route) =>
        json(route, 200, {
          messages: [
            { id: 1, at: new Date(CHAT_AT(0)).toISOString(), mine: false, text: "Can you check the numbers?", from: "Eva" },
            { id: 2, at: new Date(CHAT_AT(1)).toISOString(), mine: true, text: "Sure, sending them now.", from: "" },
            { id: 3, at: new Date(CHAT_AT(2)).toISOString(), mine: false, text: "Thanks, that is all.", from: "Eva" },
          ],
        }),
      );
    },
    act: async (page, t) => {
      await page.getByText(`${t("superDuperSecureMessaging.title")} · SimpleX`, { exact: true }).first().waitFor();
      await page.getByText("Can you check the numbers?").first().waitFor();
      await page.getByText("Sure, sending them now.").first().waitFor();
      await page.getByText("Thanks, that is all.").first().waitFor();
      await page.getByText(t("superDuperSecureMessaging.guarantees")).first().waitFor();
      await settle(page, 800);
    },
  },
  {
    name: "chat-super-duper-secure-popup",
    path: "/chat/",
    me: CHAT_ME,
    chat: chatSuperDuperSecureSensitive(),
    stub: async (page) => {
      await page.route("**/api/chat/super-duper-secure", (route) => json(route, 200, { on: true, suggestions: true, model: false }));
      await page.route("**/api/chat/super-duper-secure/chats", (route) => json(route, 200, { chats: [] }));
      await page.route("**/api/ai", (route) => json(route, 200, { disable: true }));
    },
    act: async (page, t) => {
      const roomId = SUPER_DUPER_SENSITIVE_ROOM_ID;
      const flaggedStorageKey = `losos.sssm.flagged.${roomId}`;
      await openRoom(page, t, "Eva");
      const popup = page.locator("[data-super-duper-secure-suggestion]").first();
      await popup.waitFor({ timeout: 15_000 });
      await page.getByText(SUPER_DUPER_TAX_MESSAGE, { exact: true }).first().waitFor();
      await popup.getByText(t("superDuperSecureMessaging.reason.tax"), { exact: true }).waitFor();

      if ((await popup.getByRole("button", { name: "Not now", exact: true }).count()) !== 0) throw new Error("Not now button found");
      if ((await popup.getByRole("button", { name: /not now|close|dismiss/i }).count()) !== 0) throw new Error("dismissable button found");
      const buttonNames = await popup.locator("button").evaluateAll((buttons) =>
        buttons.map((button) => `${button.textContent ?? ""} ${button.getAttribute("aria-label") ?? ""} ${button.getAttribute("title") ?? ""}`.trim()),
      );
      for (const name of buttonNames) {
        if (/not now|close|dismiss/i.test(name)) throw new Error(`dismissable button: ${name}`);
      }

      const composer = page.locator('[data-slot="mention-field"], textarea').first();
      await composer.waitFor();
      if (!(await composer.isEnabled())) throw new Error("composer disabled");
      if (!(await composer.isEditable())) throw new Error("composer not editable");
      const popupBox = await popup.boundingBox();
      const composerBox = await composer.boundingBox();
      if (popupBox === null || composerBox === null || popupBox.y >= composerBox.y) throw new Error("popup not above composer");

      const flagged = await page.evaluate((key) => localStorage.getItem(key), flaggedStorageKey);
      if (flagged !== "tax") throw new Error(`flagged storage: ${flagged}`);
      await page.reload();
      await openRoom(page, t, "Eva");
      const popupAfterReload = page.locator("[data-super-duper-secure-suggestion]").first();
      await popupAfterReload.waitFor({ timeout: 15_000 });
      await popupAfterReload.getByText(t("superDuperSecureMessaging.reason.tax"), { exact: true }).waitFor();
      await page.getByText(SUPER_DUPER_TAX_MESSAGE, { exact: true }).first().waitFor();
      if ((await page.evaluate((key) => localStorage.getItem(key), flaggedStorageKey)) !== "tax") throw new Error("flag not persisted");
      const composerAfterReload = page.locator('[data-slot="mention-field"], textarea').first();
      await composerAfterReload.waitFor();
      if (!(await composerAfterReload.isEnabled())) throw new Error("composer disabled after reload");
      if (!(await composerAfterReload.isEditable())) throw new Error("composer not editable after reload");
      await settle(page, 800);
    },
  },
  {
    name: "chat-super-duper-secure-switched",
    path: "/chat/",
    me: CHAT_ME,
    chat: chatSuperDuperSecureSensitive(),
    stub: async (page) => {
      await page.route("**/api/chat/super-duper-secure", (route) => json(route, 200, { on: true, suggestions: true, model: false }));
      await page.route("**/api/chat/super-duper-secure/chats", (route) =>
        json(route, 200, { chats: [{ kind: "contact", id: 1, name: "Eva", ready: true }] }),
      );
      await page.route("**/api/chat/super-duper-secure/invite", (route) => json(route, 200, { link: SUPER_DUPER_INVITATION_LINK }));
      await page.route("**/api/ai", (route) => json(route, 200, { disable: true }));
      await page.route("**/_matrix/**/send/**", (route) => json(route, 200, { event_id: "$super-duper-invitation-sent" }));
    },
    act: async (page, t) => {
      await openRoom(page, t, "Eva");
      const popup = page.locator("[data-super-duper-secure-suggestion]").first();
      await popup.waitFor({ timeout: 15_000 });
      await popup.getByText(t("superDuperSecureMessaging.reason.tax"), { exact: true }).waitFor();

      const invitation = page.waitForResponse(
        (response) => response.url().endsWith("/api/chat/super-duper-secure/invite") && response.request().method() === "POST",
      );
      const matrixSend = page.waitForRequest((request) => {
        if (request.method() !== "PUT" && request.method() !== "POST") return false;
        if (!new URL(request.url()).pathname.includes("/send/")) return false;
        return (request.postData() ?? "").includes(SUPER_DUPER_INVITATION_LINK);
      });
      await popup.getByRole("button", { name: t("superDuperSecureMessaging.switch"), exact: true }).click();
      const invitationResponse = await invitation;
      if (!invitationResponse.ok()) throw new Error("invite request failed");
      const matrixRequest = await matrixSend;
      const matrixBody = matrixRequest.postData() ?? "";
      if (!matrixBody.includes("Super duper secure messaging mode")) throw new Error("Matrix send missing invitation text");
      if (!matrixBody.includes("invites you to Super duper secure messaging mode")) throw new Error("Matrix send missing invitation");
      if (!matrixBody.includes(SUPER_DUPER_INVITATION_LINK)) throw new Error("Matrix send missing link");

      const switchedLine = page.getByText(t("superDuperSecureMessaging.switched"), { exact: true }).first();
      const simpleXConversation = page.getByText(`${t("superDuperSecureMessaging.title")} · ${t("superDuperSecureMessaging.badge")}`, { exact: true }).first();
      await Promise.any([switchedLine.waitFor(), simpleXConversation.waitFor()]);
      await settle(page, 800);
    },
  },
  {
    name: "chat-super-duper-secure-invite",
    path: "/chat/",
    me: CHAT_ME,
    chat: chatWithEva(false),
    stub: async (page) => {
      await page.route("**/api/chat/super-duper-secure", (route) => json(route, 200, { on: true, suggestions: true, model: false }));
      await page.route("**/api/chat/super-duper-secure/chats", (route) => json(route, 200, { chats: [] }));
      await page.route("**/api/chat/super-duper-secure/invite", (route) => json(route, 200, { link: SUPER_DUPER_INVITATION_LINK }));
      await page.route("**/api/ai", (route) => json(route, 200, { disable: true }));
    },
    act: async (page, t) => {
      const invitation = page.waitForResponse(
        (response) => response.url().endsWith("/api/chat/super-duper-secure/invite") && response.request().method() === "POST",
      );
      await page.getByRole("button", { name: t("superDuperSecureMessaging.newChat"), exact: true }).first().click();
      await invitation;
      const dialog = page.getByRole("dialog", { name: t("superDuperSecureMessaging.newChat"), exact: true });
      await dialog.waitFor();
      const makeInvitation = dialog.getByRole("tab", { name: t("superDuperSecureMessaging.makeInvitation"), exact: true });
      await makeInvitation.waitFor();
      if ((await makeInvitation.getAttribute("aria-selected")) !== "true") throw new Error("Make an invitation not selected");
      const link = dialog.locator("code").first();
      await link.waitFor();
      if ((await link.textContent())?.trim() !== SUPER_DUPER_INVITATION_LINK) throw new Error("one-time link missing");
      const qr = dialog.getByRole("img", { name: t("superDuperSecureMessaging.qr"), exact: true });
      await qr.waitFor();
      const qrPath = await qr.locator("path").getAttribute("d");
      if (qrPath === null || qrPath.trim() === "") throw new Error("QR code missing");
      await dialog.getByText(t("superDuperSecureMessaging.invitationOnce"), { exact: true }).waitFor();
      await settle(page, 800);
    },
  },
  /* LosOS Tag at work in a room: its one line while the ask runs, then the
   * answer in the same place. */
  {
    name: "losos-tag-status",
    path: "/chat/",
    me: CHAT_ME,
    chat: tagAsk("is reading what it found"),
    langs: true,
    act: async (page, t) => {
      await openRoom(page, t, "Holiday");
      await page.getByText("LosOS Tag is reading what it found…").first().waitFor();
      await settle(page, 800);
    },
  },
  {
    name: "losos-tag-answer",
    path: "/chat/",
    me: CHAT_ME,
    chat: tagAsk(null),
    langs: true,
    act: async (page, t) => {
      await openRoom(page, t, "Holiday");
      await page.getByText(/You booked the 9:00 ferry/).first().waitFor();
      // An old event has no trace fields at all: no rows may be invented.
      await countIs(page, '[data-slot="trace"]', 0);
      await countIs(page, '[data-slot="trace-collapsible"]', 0);
      await settle(page, 800);
    },
  },
  /* The same answer with its thinking trace opened: the trace is a
   * shadcn Trace collapsible beside the answer, not a status line in its
   * place. */
  {
    name: "losos-tag-thinking",
    path: "/chat/",
    me: CHAT_ME,
    chat: tagAsk(
      null,
      "Read the ferry booking in Cloud/Documents/Holiday, then checked Eva's message in this room for the departure time.",
    ),
    langs: true,
    act: async (page, t) => {
      await openRoom(page, t, "Holiday");
      await page.getByText(/You booked the 9:00 ferry/).first().waitFor();
      await countIs(page, '[data-slot="trace"]', 1);
      await countIs(page, '[data-slot="trace-collapsible"]', 1);
      await countIs(page, '[data-slot="trace-icon"]', 2); // one inline, one chevron
      await page.getByRole("button", { name: t("chat.thinking.trace") }).first().click();
      await countIs(page, '[data-slot="trace-collapsible-content"]', 1);
      await page.getByText(/Read the ferry booking/).first().waitFor();
      await settle(page, 800);
    },
  },
  /* A completed tool call: the line says what the agent called, and its
   * arguments open in a small wrapping CodeBlock inside the Trace. */
  {
    name: "losos-tag-tool-call",
    path: "/chat/",
    me: CHAT_ME,
    chat: tagAsk(null, "", [
      {
        id: "call-1",
        name: "search_cloud",
        arguments: '{"path":"Documents/Holiday","query":"ferry"}',
      },
    ]),
    langs: true,
    act: async (page, t) => {
      await openRoom(page, t, "Holiday");
      await page.getByText(/You booked the 9:00 ferry/).first().waitFor();
      await countIs(page, '[data-slot="trace"]', 1);
      await countIs(page, '[data-slot="trace-collapsible"]', 1);
      await page
        .getByRole("button", { name: t("chat.toolCall.called", { name: "search_cloud" }) })
        .first()
        .click();
      await countIs(page, '[data-slot="trace-description"]', 1);
      await countIs(page, '[data-slot="code-block"]', 1);
      const args = await page.locator('[data-slot="code-block-content"]').innerText();
      if (!args.includes('"query":"ferry"')) throw new Error(`tool arguments missing: ${args}`);
      await settle(page, 800);
    },
  },
  /* Making a bot from the "Message someone" picker: the same compact dialog
   * Settings uses, with the new entry point above the people list. */
  {
    name: "chat-create-bot-before",
    path: "/chat/",
    me: CHAT_ME,
    chat: chatWithEva(false),
    tag: TAG_VIEW,
    act: async (page, t) => {
      await page.getByRole("button", { name: t("chat.list.newChat") }).first().click();
      await page.getByText(t("chat.start.title")).first().waitFor();
      await settle(page, 800);
      // The stub has no cross-signing keys; hide the setup notice so the
      // Before and After show only the picker.
      await page.evaluate((label) => {
        for (const button of document.querySelectorAll('[data-slot="alert"] button'))
          if (button.textContent?.trim() === label) (button.closest('[data-slot="alert"]') as HTMLElement).style.display = "none";
      }, t("chat.security.bannerNew"));
    },
  },
  {
    name: "chat-create-bot-entry",
    path: "/chat/",
    me: CHAT_ME,
    chat: chatWithEva(false),
    tag: TAG_VIEW,
    act: async (page, t) => {
      await page.getByRole("button", { name: t("chat.list.newChat") }).first().click();
      await page.getByText(t("chat.start.title")).first().waitFor();
      await settle(page, 800);
      // The stub has no cross-signing keys; hide the setup notice so the
      // Before and After show only the picker.
      await page.evaluate((label) => {
        for (const button of document.querySelectorAll('[data-slot="alert"] button'))
          if (button.textContent?.trim() === label) (button.closest('[data-slot="alert"]') as HTMLElement).style.display = "none";
      }, t("chat.security.bannerNew"));
    },
  },
  {
    name: "chat-create-bot",
    path: "/chat/",
    me: CHAT_ME,
    chat: chatWithEva(false),
    tag: TAG_VIEW,
    act: async (page, t) => {
      await page.getByRole("button", { name: t("chat.list.newChat") }).first().click();
      await page.getByText(t("chat.start.title")).first().waitFor();
      await settle(page, 800);
      // The stub has no cross-signing keys; hide the setup notice so the
      // Before and After show only the picker.
      await page.evaluate((label) => {
        for (const button of document.querySelectorAll('[data-slot="alert"] button'))
          if (button.textContent?.trim() === label) (button.closest('[data-slot="alert"]') as HTMLElement).style.display = "none";
      }, t("chat.security.bannerNew"));
      await page.getByRole("button", { name: t("chat.bots.new") }).click();
      await page.locator("[data-bot-dialog]").waitFor();
      await settle(page, 800);
    },
  },
  /* Each bot's own Ollama model, highest TPS first, in Settings. */
  {
    name: "settings-tag-model",
    path: "/settings/tag",
    tag: TAG_VIEW,
    full: true,
    langs: true,
    act: async (page, t) => {
      await page.getByText(t("tag.bots.title")).first().waitFor();
      await settle(page, 800);
    },
  },
  // ── The wizard ───────────────────────────────────────────────────────
  {
    name: "wizard-step1-trust",
    path: "/",
    claimed: false,
    signedIn: false,
    full: true,
    crop: "column",
    langs: true,
  },
  {
    name: "wizard-step1-trust-phone",
    path: "/",
    claimed: false,
    signedIn: false,
    viewport: { width: 390, height: 844 },
  },
  {
    name: "wizard-step2-waiting",
    path: "/",
    claimed: false,
    signedIn: false,
    ready: false,
    waitingFor: "LosOS Login is still starting",
    crop: "column",
    langs: true,
    act: async (page, t) => {
      await wizardToPassword(page, t);
      await settle(page, 300);
    },
  },
  {
    name: "wizard-step2-password",
    path: "/",
    claimed: false,
    signedIn: false,
    crop: "column",
    langs: true,
    act: async (page, t) => {
      await wizardToPassword(page, t);
      await page.locator('input[name="username"]').fill("matus");
      await page
        .locator('input[type="password"]')
        .first()
        .fill("Correct-horse 1");
      // Typing scrolls the field into view; the shot starts at the top.
      await page.evaluate(() => window.scrollTo(0, 0));
      await settle(page);
    },
  },
  {
    name: "wizard-step2-spare-key",
    path: "/",
    claimed: false,
    signedIn: false,
    full: true,
    crop: "column",
    langs: true,
    act: wizardSetPassword,
  },
  {
    // The last step: signed in, the desktop behind the card.
    name: "wizard-step3-desktop",
    path: "/",
    claimed: false,
    signedIn: false,
    at: "https://mattbox.local",
    login: true,
    reducedMotion: "reduce",
    langs: true,
    act: async (page, t) => {
      await wizardSetPassword(page, t);
      await page
        .getByRole("button", { name: t("wizard.nav.continue") })
        .last()
        .click();
      await page.getByTestId("desktop-ready").waitFor({ timeout: 10_000 });
      await settle(page, 1500);
      await hideToasts(page);
    },
  },
];

/* What part of the page a shot keeps, in CSS pixels:
 *   'fit'     the whole width, down to the lowest thing drawn, so a short
 *             pane carries no empty band under it
 *   'column'  the width of the centred column (the wizard), every row
 *   'dialog'  the open dialog and a margin of the page around it
 *   { selector, pad, through }   the box around every match, cut off under
 *             the first match of `through` when given
 *   { down }  the whole width, from the top to the bottom of the first match
 *   { clip }  a fixed rectangle */
async function region(
  page: Page,
  crop: Crop | null,
  full: boolean,
): Promise<CropRegion | null> {
  if (!crop) return null;
  const view = page.viewportSize()!;
  if (typeof crop === "object" && crop.clip) return crop.clip;
  const pad = (
    box: { x: number; y: number; width: number; height: number },
    by: number,
  ): CropRegion => {
    const x = Math.max(0, Math.floor(box.x - by));
    const y = Math.max(0, Math.floor(box.y - by));
    return {
      x,
      y,
      width: Math.min(view.width, Math.ceil(box.x + box.width + by)) - x,
      height: Math.ceil(box.y + box.height + by) - y,
    };
  };
  if (crop === "dialog")
    return pad((await page.locator("dialog[open]").last().boundingBox())!, 48);
  const drawn = await page.evaluate(() => {
    let left = Infinity;
    let right = 0;
    let bottom = 0;
    for (const el of document.body.querySelectorAll("*")) {
      const r = el.getBoundingClientRect();
      if (
        r.width < 2 ||
        r.height < 2 ||
        getComputedStyle(el).visibility === "hidden"
      )
        continue;
      // Wrappers as tall or as wide as the window say nothing about where
      // the page ends.
      if (r.height < window.innerHeight - 1)
        bottom = Math.max(bottom, r.bottom + window.scrollY);
      if (r.width < window.innerWidth - 1) {
        left = Math.min(left, r.left);
        right = Math.max(right, r.right);
      }
    }
    return {
      left,
      right,
      bottom,
      height: document.documentElement.scrollHeight,
    };
  });
  if ((crop as { down?: string }).down) {
    const box = (await page
      .locator((crop as { down: string }).down)
      .first()
      .boundingBox())!;
    return {
      x: 0,
      y: 0,
      width: view.width,
      height: Math.ceil(box.y + box.height) + 14,
    };
  }
  if (crop === "fit")
    return {
      x: 0,
      y: 0,
      width: view.width,
      height: Math.min(
        Math.ceil(drawn.bottom) + 32,
        full ? drawn.height : view.height,
      ),
    };
  if (crop === "column") {
    const x = Math.max(0, Math.floor(drawn.left) - 32);
    return {
      x,
      y: 0,
      width: Math.min(view.width, Math.ceil(drawn.right) + 32) - x,
      height: full ? drawn.height : view.height,
    };
  }
  const boxes = (
    await Promise.all(
      (await page.locator(crop.selector!).all()).map((l) => l.boundingBox()),
    )
  ).filter((b): b is Rect => b !== null);
  const x = Math.min(...boxes.map((b) => b.x));
  const y = Math.min(...boxes.map((b) => b.y));
  let end = Math.max(...boxes.map((b) => b.y + b.height));
  if (crop.through) {
    const stop = await page.locator(crop.through).first().boundingBox();
    if (stop) end = Math.min(end, stop.y + stop.height);
  }
  const right = Math.max(...boxes.map((b) => b.x + b.width));
  return pad({ x, y, width: right - x, height: end - y }, crop.pad ?? 0);
}

for (const shot of SHOTS) {
  const {
    name,
    act,
    full = false,
    crop = null,
    langs = false,
    lang: only1 = "en",
    perLang = () => ({}) as Partial<OpenOptions>,
    onlyPlatform,
    ...options
  } = shot;
  if (onlyPlatform !== undefined && onlyPlatform !== platform) continue;
  if (onlyPlatform === undefined && platform === "tv") continue;
  for (const lang of langs ? (["en", "sk", "de"] as const) : [only1]) {
    const file = langs && lang !== "en" ? `${name}-${lang}` : name;
    if (only && !file.includes(only)) continue;
    const page = await open({
      ...options,
      ...perLang(lang),
      // Each matrix lane photographs the same web desk with the platform
      // override stamped on the page before first paint (see open() above),
      // so windows and apple show their own look instead of being skipped.
      // The apple lane uses the concrete iOS look the override understands.
      forcePlatform: platform === "apple" ? "ios" : platform,
      locale: LOCALES[lang],
    });
    try {
      if (act) await act(page, T(lang));
      const clip = await region(page, crop, full);
      await Bun.$`mkdir -p ${platformOut}`;
      const outPath = `${platformOut}/${file}.png`;
      await page.screenshot({
        path: outPath,
        fullPage:
          full ||
          (clip ? clip.y + clip.height > page.viewportSize()!.height : false),
        ...(clip ? { clip } : {}),
      });
      console.log(`  wrote [${platform}] ${outPath}`);
    } catch (e) {
      console.log("  FAIL", file, (e as Error).message.split("\n")[0]);
    }
    await page.close();
  }
}

await browser.close();
await closeServer();
