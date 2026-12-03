/* Store: system services section (src/store/services-section.tsx).
 *
 * The real dist/ bundle, app APIs stubbed with page.route(); the store
 * itself is fixture-backed (src/store/fixtures.ts) so listStoreServices /
 * installStoreItem / listStoreInstalled / removeStoreInstalled work in-page.
 *
 * Checks: admin-only (non-admin renders nothing); catalogue render (name,
 * summary, publisher, verified state, category); search; shared ToggleGroup
 * category switching; the two-step install dialog and release-name
 * validation; one install = one service; installed list; removal. Every
 * check also fails on a page error or CSP violation.
 */

import * as React from "react";
import { renderToString } from "react-dom/server";
import type { Page, Route } from "playwright";
import assert from "./assert.ts";
import { launch, runner, serve } from "./harness.ts";
import { loadMe, routeThrough } from "../src/lib/api.ts";
import { StoreServicesSection } from "../src/store/services-section.tsx";

declare global {
  interface Window {
    __violations: string[];
  }
}

const TOKEN = "a".repeat(64);
const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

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

interface TestMe {
  name: string;
  displayName: string;
  groups: string[];
  admin: boolean;
  spareKey: boolean;
  sections: string[];
  shared: string[];
}

const ADMIN_ME: TestMe = {
  name: "matus",
  displayName: "Matus",
  groups: ["losos-admins"],
  admin: true,
  spareKey: false,
  sections: ["storage", "apps"],
  shared: [],
};

const USER_ME: TestMe = {
  name: "guest",
  displayName: "Guest",
  groups: [],
  admin: false,
  spareKey: false,
  sections: ["apps"],
  shared: [],
};

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({
    status,
    contentType: "application/json",
    body: JSON.stringify(body),
  });

async function openApps(me: TestMe): Promise<Page> {
  const page = await browser.newPage({
    viewport: { width: 1280, height: 900 },
    locale: "en-US",
  });
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener("securitypolicyviolation", (e) =>
      window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
  });
  await page.addInitScript(
    (t) => window.sessionStorage.setItem("losos-token", t),
    TOKEN,
  );

  await page.route("**/api/**", (route) => json(route, 200, {}));
  await page.route("**/api/setup/claim", (route) =>
    json(route, 200, { claimed: true }),
  );
  await page.route("**/api/me", (route) => json(route, 200, me));
  await page.route("**/api/state", (route) =>
    json(route, 200, { mode: "local", sharing: false }),
  );
  await page.route("**/api/settings", (route) => json(route, 200, SETTINGS));
  await page.route("**/api/status", (route) =>
    json(route, 200, { state: "idle", progress: 0, message: "" }),
  );
  await page.route("**/api/apps", (route) =>
    json(route, 200, { available: true, sharedAvailable: false, apps: [] }),
  );
  await page.route("**/api/user-apps", (route) =>
    json(route, 200, {
      apps: [],
      limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 },
    }),
  );

  await page.goto(origin + "/apps", { waitUntil: "networkidle" });

  const servicesTab = page.locator('[data-view="services"]');
  if (await servicesTab.count()) await servicesTab.click();

  (page as Page & { __errors?: string[] }).__errors = errors;
  return page;
}

async function clean(page: Page) {
  const errors = (page as Page & { __errors?: string[] }).__errors ?? [];
  const violations = (await page.evaluate(
    () => window.__violations,
  )) as string[];
  assert.deepEqual(errors, [], "page errors");
  assert.deepEqual(violations, [], "CSP violations");
  await page.close();
}

const serviceRows = (page: Page) => page.getByTestId("store-service");
const installedRows = (page: Page) =>
  page.getByTestId("store-service-installed");

async function waitForServices(page: Page) {
  await serviceRows(page).first().waitFor();
}

async function waitForInstalledCount(page: Page, count: number) {
  await page.waitForFunction(
    (n) =>
      document.querySelectorAll('[data-testid="store-service-installed"]')
        .length === n,
    count,
  );
}

async function textOf(locator: {
  textContent(): Promise<string | null>;
}): Promise<string> {
  return (await locator.textContent()) ?? "";
}

// ── Admin-only ──────────────────────────────────────────────────────────────

await check(
  "non-admin cannot render the services section, even when mounted directly",
  async () => {
    const page = await openApps(USER_ME);
    assert.equal(
      await page.getByTestId("store-services-section").count(),
      0,
      "section hidden for non-admin",
    );
    assert.equal(
      await page.getByTestId("store-services-search").count(),
      0,
      "no search",
    );
    assert.equal(await serviceRows(page).count(), 0, "no catalogue rows");
    assert.equal(
      await page.getByTestId("store-services-installed").count(),
      0,
      "no installed list",
    );
    await clean(page);
  },
);

// ── Catalogue render ────────────────────────────────────────────────────────

await check(
  "admin: catalogue renders name, summary, publisher, verified state and category",
  async () => {
    const page = await openApps(ADMIN_ME);
    const section = page.getByTestId("store-services-section");
    assert.equal(await section.count(), 1, "section renders");
    assert.equal(
      await section.getAttribute("data-scope"),
      "system",
      "system scope",
    );
    await waitForServices(page);

    const rows = serviceRows(page);
    assert.ok((await rows.count()) >= 3, "fixture services render");

    const jellyfin = rows.filter({ hasText: "Jellyfin" });
    assert.equal(await jellyfin.count(), 1, "Jellyfin row");
    const jellyfinText = await textOf(jellyfin);
    assert.ok(
      jellyfinText.includes("Stream your own movies and music."),
      "summary shown",
    );
    assert.ok(jellyfinText.includes("jellyfin"), "publisher shown");
    assert.ok(
      jellyfinText.includes("media") || jellyfinText.includes("Media"),
      "category shown",
    );
    assert.equal(
      await jellyfin.getAttribute("data-verified"),
      "false",
      "verified state exposed",
    );
    assert.ok(
      (await textOf(jellyfin.getByTestId("store-service-verified"))).length > 0,
      "verified label",
    );

    assert.ok(
      (await textOf(page.getByTestId("store-services-one-per-service").first()))
        .length > 0,
      "one install = one service",
    );
    await clean(page);
  },
);

await check("admin: search filters the catalogue", async () => {
  const page = await openApps(ADMIN_ME);
  await waitForServices(page);
  const search = page.getByTestId("store-services-search");

  await search.fill("nextcloud");
  assert.equal(await serviceRows(page).count(), 1, "one match");
  assert.ok((await textOf(serviceRows(page).first())).includes("Nextcloud"));

  await search.fill("zzz-no-such-service");
  assert.equal(await serviceRows(page).count(), 0, "no match");
  assert.equal(
    await page.getByTestId("store-services-no-matches").count(),
    1,
    "no-matches state",
  );

  await search.fill("");
  assert.ok((await serviceRows(page).count()) >= 3, "cleared");
  await clean(page);
});

// ── Category switching (shared ToggleGroup) ─────────────────────────────────

await check(
  "admin: ToggleGroup category filters switch categories",
  async () => {
    const page = await openApps(ADMIN_ME);
    await waitForServices(page);

    const group = page.getByTestId("store-services-categories");
    assert.equal(await group.count(), 1, "toggle group renders");
    assert.equal(
      await group.getAttribute("role"),
      "radiogroup",
      "shared ToggleGroup role",
    );
    assert.ok(
      ((await group.getAttribute("aria-label")) ?? "").length > 0,
      "aria-label from useT",
    );
    assert.ok(
      (await group.locator('[data-view="all"]').count()) === 1,
      "all category",
    );

    const allCount = await serviceRows(page).count();

    await group.locator('[data-view="media"]').click();
    assert.equal(await serviceRows(page).count(), 1, "media filters");
    assert.ok((await textOf(serviceRows(page).first())).includes("Jellyfin"));
    assert.equal(
      await group.locator('[data-view="media"][aria-checked="true"]').count(),
      1,
      "aria-checked",
    );

    await group.locator('[data-view="files"]').click();
    assert.equal(await serviceRows(page).count(), 1, "files filters");
    assert.ok((await textOf(serviceRows(page).first())).includes("Nextcloud"));

    await group.locator('[data-view="automation"]').click();
    assert.equal(await serviceRows(page).count(), 1, "automation filters");
    assert.ok(
      (await textOf(serviceRows(page).first())).includes("Home Assistant"),
    );

    await group.locator('[data-view="all"]').click();
    assert.equal(await serviceRows(page).count(), allCount, "all restores");
    await clean(page);
  },
);

// ── Two-step install dialog + release validation ────────────────────────────

await check(
  "admin: two-step install dialog with validated release name",
  async () => {
    const page = await openApps(ADMIN_ME);
    await waitForServices(page);

    const nextcloud = serviceRows(page).filter({ hasText: "Nextcloud" });
    await nextcloud.getByTestId("store-service-install").click();

    const dialog = page.getByTestId("store-service-install-dialog");
    await dialog.waitFor();
    assert.ok(await dialog.isVisible(), "dialog open");
    assert.ok((await textOf(dialog)).includes("Nextcloud"), "service named");

    const name = page.getByTestId("store-service-name");
    assert.equal(await name.inputValue(), "nextcloud", "suggested release");
    assert.ok(
      (await name.getAttribute("aria-invalid")) === null,
      "valid initially",
    );
    assert.ok(
      !(await page.getByTestId("store-service-continue").isDisabled()),
      "continue enabled",
    );

    // Release validation.
    await name.fill("");
    assert.ok(
      (await name.getAttribute("aria-invalid")) !== null,
      "empty invalid",
    );
    assert.ok(
      await page.getByTestId("store-service-continue").isDisabled(),
      "continue blocked when invalid",
    );

    await name.fill("1nextcloud");
    assert.ok(
      await page.getByTestId("store-service-continue").isDisabled(),
      "leading digit blocked",
    );

    await name.fill("nextcloud-");
    assert.ok(
      await page.getByTestId("store-service-continue").isDisabled(),
      "trailing dash blocked",
    );

    await name.fill("MyCloud");
    assert.equal(await name.inputValue(), "mycloud", "lowercased");
    assert.ok(
      !(await page.getByTestId("store-service-continue").isDisabled()),
      "valid again",
    );

    // Simple configuration form.
    await page.getByTestId("store-service-config-add").click();
    assert.equal(
      await page.getByTestId("store-service-config-row").count(),
      1,
      "config row added",
    );
    await page.getByTestId("store-service-config-key").fill("port");
    await page.getByTestId("store-service-config-value").fill("8080");

    // Step 1 → step 2.
    await page.getByTestId("store-service-continue").click();
    assert.equal(
      await page.getByTestId("store-service-confirm").count(),
      1,
      "confirm step",
    );
    assert.ok((await textOf(dialog)).includes("mycloud"), "release shown");
    assert.ok(
      (await textOf(page.getByTestId("store-service-one-per-service").first()))
        .length > 0,
      "one install = one service",
    );

    // Back returns to step 1, keeping input.
    await page.getByTestId("store-service-back").click();
    assert.equal(await name.inputValue(), "mycloud", "name kept");
    await page.getByTestId("store-service-continue").click();

    // Step 2 → install; success toast.
    await page.getByTestId("store-service-confirm").click();
    await page.locator('[data-toast][data-tone="success"]').first().waitFor();
    await clean(page);
  },
);

// ── One install = one service; installed list + removal ─────────────────────

await check(
  "admin: install adds one separate service to the installed list",
  async () => {
    const page = await openApps(ADMIN_ME);
    await waitForServices(page);
    await page.getByTestId("store-services-installed").waitFor();

    const before = await installedRows(page).count();

    const nextcloud = serviceRows(page).filter({ hasText: "Nextcloud" });
    await nextcloud.getByTestId("store-service-install").click();
    await page.getByTestId("store-service-continue").click();
    await page.getByTestId("store-service-confirm").click();

    await waitForInstalledCount(page, before + 1);
    assert.ok(
      (
        await textOf(
          installedRows(page).filter({ hasText: "Nextcloud" }).first(),
        )
      ).length > 0,
      "installed row",
    );
    await page.locator('[data-toast][data-tone="success"]').first().waitFor();
    await clean(page);
  },
);

await check(
  "admin: installed list renders; remove removes one service",
  async () => {
    const page = await openApps(ADMIN_ME);
    await waitForServices(page);
    await page.getByTestId("store-services-installed").waitFor();

    const initial = await installedRows(page).count();
    assert.ok(initial >= 1, "at least one installed service");

    await page.getByTestId("store-service-remove").first().click();
    await page.locator('[data-toast][data-tone="success"]').first().waitFor();
    await waitForInstalledCount(page, initial - 1);

    await clean(page);
  },
);

// ── Component-level admin guard (not only the caller's gate) ────────────────

// Mount StoreServicesSection directly with a NON-ADMIN signed in; it renders nothing.
const NON_ADMIN = {
  name: "guest",
  displayName: "Guest",
  groups: [],
  admin: false,
  spareKey: false,
  sections: ["apps"],
  shared: [],
};
const apiStub = Bun.serve({
  port: 0,
  fetch(req) {
    const u = new URL(req.url);
    if (u.pathname === "/api/me") return Response.json(NON_ADMIN);
    return Response.json({});
  },
});
routeThrough(apiStub.url.origin);
await loadMe();
const rendered = renderToString(
  React.createElement(StoreServicesSection, { active: true, disabled: false }),
);
assert.equal(rendered, "", "non-admin mounted directly renders nothing");
assert.ok(!rendered.includes("store-services-section"), "no section emitted");
apiStub.stop(true);

await browser.close();
await closeServer();
finish();
