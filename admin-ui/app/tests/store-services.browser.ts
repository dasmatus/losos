/* Store: system services on the compact Apps shelf.
 *
 * The real dist/ bundle, /api/store/* stubbed. Checks: admin-only; catalogue
 * render; search; category views; the two-step install dialog; install and
 * remove through the real HTTP routes.
 */

import * as React from "react";
import { renderToString } from "react-dom/server";
import type { Page, Route } from "playwright";
import assert from "./assert.ts";
import { launch, runner, serve } from "./harness.ts";
import { loadMe, routeThrough } from "../src/lib/api.ts";
import { StoreServicesSection } from "../src/store/services-section.tsx";
import { stubStoreApi, type StoreStub } from "./store-stub.ts";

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

interface Opened {
  page: Page;
  stub: StoreStub;
}

async function openApps(me: TestMe): Promise<Opened> {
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
  const stub = await stubStoreApi(page);

  await page.goto(origin + "/apps", { waitUntil: "networkidle" });

  const servicesTab = page.locator('[data-view="services"]');
  if (await servicesTab.count()) await servicesTab.click();

  (page as Page & { __errors?: string[] }).__errors = errors;
  return { page, stub };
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

async function waitForServices(page: Page) {
  await serviceRows(page).first().waitFor();
}

async function textOf(locator: {
  textContent(): Promise<string | null>;
}): Promise<string> {
  return (await locator.textContent()) ?? "";
}

await check(
  "non-admin cannot render the services section, even when mounted directly",
  async () => {
    const { page } = await openApps(USER_ME);
    assert.equal(
      await page.getByTestId("store-services-section").count(),
      0,
      "section hidden for non-admin",
    );
    assert.equal(await serviceRows(page).count(), 0, "no catalogue rows");
    await clean(page);
  },
);

await check(
  "admin: catalogue renders name, summary, publisher, verified state and category",
  async () => {
    const { page, stub } = await openApps(ADMIN_ME);
    const section = page.getByTestId("store-services-section");
    assert.equal(await section.count(), 1, "section renders");
    assert.equal(
      await section.getAttribute("data-scope"),
      "system",
      "system scope",
    );
    assert.ok(stub.hits.includes("GET /api/store/services"), "GET /api/store/services");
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
    assert.equal(await jellyfin.getAttribute("data-publisher"), "jellyfin");
    assert.equal(await jellyfin.getAttribute("data-category"), "media");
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
  const { page } = await openApps(ADMIN_ME);
  await waitForServices(page);
  const search = page.getByTestId("store-search");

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

await check("admin: sidebar and pills switch service categories", async () => {
  const { page } = await openApps(ADMIN_ME);
  await waitForServices(page);

  const pills = page.getByTestId("store-pills");
  assert.equal(await pills.getAttribute("role"), "radiogroup");
  assert.ok(((await pills.getAttribute("aria-label")) ?? "").length > 0, "pills are named");

  await page.locator('a[href="/apps?view=media"]').first().click();
  await page.waitForURL(/view=media/);
  await page.locator('[data-store-view="media"]').waitFor();
  await serviceRows(page).filter({ hasText: "Jellyfin" }).waitFor();
  assert.equal(await serviceRows(page).count(), 1, "media filters");
  assert.ok((await textOf(serviceRows(page).first())).includes("Jellyfin"), "media row is Jellyfin");

  await page.locator('a[href="/apps?view=files"]').first().click();
  await page.waitForURL(/view=files/);
  await page.locator('[data-store-view="files"]').waitFor();
  await serviceRows(page).filter({ hasText: "Nextcloud" }).waitFor();
  assert.equal(await serviceRows(page).count(), 1, "files filters");
  assert.ok((await textOf(serviceRows(page).first())).includes("Nextcloud"), "files row is Nextcloud");

  await pills.locator('[data-view="automation"]').click();
  await page.waitForURL(/view=automation/);
  await page.locator('[data-store-view="automation"]').waitFor();
  await serviceRows(page).filter({ hasText: "Home Assistant" }).waitFor();
  assert.equal(await serviceRows(page).count(), 1, "automation filters");
  assert.ok(
    (await textOf(serviceRows(page).first())).includes("Home Assistant"),
    "automation row is Home Assistant",
  );

  await pills.locator('[data-view="all"]').click();
  await page.locator('[data-store-view="all"]').waitFor();
  await waitForServices(page);
  assert.ok((await serviceRows(page).count()) >= 3, "all restores");
  await clean(page);
});

await check(
  "admin: two-step install dialog with validated release name; POST /api/store/install",
  async () => {
    const { page, stub } = await openApps(ADMIN_ME);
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

    await page.getByTestId("store-service-config-add").click();
    assert.equal(
      await page.getByTestId("store-service-config-row").count(),
      1,
      "config row added",
    );
    await page.getByTestId("store-service-config-key").fill("port");
    await page.getByTestId("store-service-config-value").fill("8080");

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

    await page.getByTestId("store-service-back").click();
    assert.equal(await name.inputValue(), "mycloud", "name kept");
    await page.getByTestId("store-service-continue").click();

    await page.getByTestId("store-service-confirm").click();
    await page.locator('[data-toast][data-tone="success"]').first().waitFor();
    assert.ok(stub.hits.includes("POST /api/store/install"), "POST /api/store/install");
    await clean(page);
  },
);

await check(
  "admin: install adds one separate service; DELETE removes it",
  async () => {
    const { page, stub } = await openApps(ADMIN_ME);
    await waitForServices(page);

    const installed = () =>
      page.locator('[data-testid="store-service"][data-installed="true"]');
    const before = await installed().count();
    assert.ok(before >= 1, "at least one installed service");

    const nextcloud = serviceRows(page).filter({ hasText: "Nextcloud" });
    await nextcloud.getByTestId("store-service-install").click();
    await page.getByTestId("store-service-continue").click();
    await page.getByTestId("store-service-confirm").click();
    await page
      .locator('[data-testid="store-service"][data-item-id="service-nextcloud"][data-installed="true"]')
      .waitFor();
    assert.equal(await installed().count(), before + 1, "installed row");
    assert.ok(stub.hits.includes("POST /api/store/install"));

    await page.getByTestId("store-service-remove").first().click();
    await page.locator('[data-toast][data-tone="success"]').first().waitFor();
    assert.ok(
      stub.hits.some((entry) => entry.startsWith("DELETE /api/store/installed/")),
      "DELETE /api/store/installed",
    );

    await clean(page);
  },
);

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
