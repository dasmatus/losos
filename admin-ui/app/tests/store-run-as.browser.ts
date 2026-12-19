/* Store: the account a service runs as, in the services install dialog.
 *
 * The real dist/ bundle, /api/store/* stubbed (store-stub.ts) with the
 * services list naming the open accounts. Checks: the owner's account is
 * chosen and the closed side cannot be; the chosen account travels as
 * `runAs`; a 409 from the box is shown in the dialog.
 */

import type { Page, Route } from "playwright";
import assert from "./assert.ts";
import { launch, runner, serve, shellRoutes, SHELL_ME } from "./harness.ts";
import { FIXTURE_CATALOGUE } from "../src/store/fixtures.ts";
import { stubStoreApi } from "./store-stub.ts";

declare global {
  interface Window {
    __violations: string[];
  }
}

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });

interface Opened {
  page: Page;
  sent: Record<string, unknown>[];
  errors: string[];
}

/** The Apps pane as an administrator, on a box whose mesh side is open. */
async function openApps(answer: (body: Record<string, unknown>) => [number, unknown]): Promise<Opened> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: "en-US" });
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener("securitypolicyviolation", (e) =>
      window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
    window.sessionStorage.setItem("losos-token", "a".repeat(64));
  });
  await shellRoutes(page, { ...SHELL_ME, sections: ["storage", "apps"] });
  await page.route("**/api/apps", (route) => json(route, 200, { available: true, apps: [] }));
  await page.route("**/api/settings", (route) =>
    json(route, 200, { sharingMyStorage: true, sharingLocally: false, hostName: "mattbox", clusterEnable: true,
      gpuEnable: false, proxyEnable: false, shareCompute: false, computeWindowStart: "23:00", computeWindowEnd: "07:00",
      hardeningApparmor: false, hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false }),
  );
  await page.route("**/api/state", (route) => json(route, 200, { mode: "local", sharing: false }));
  await page.route("**/api/status", (route) => json(route, 200, { state: "idle", progress: 0, message: "" }));
  await page.route("**/api/user-apps", (route) =>
    json(route, 200, { apps: [], limits: { apps: 100, nameChars: 64, sourceBytes: 1, dataBytes: 1 } }),
  );
  await stubStoreApi(page);
  const items = FIXTURE_CATALOGUE.filter((item) => item.kind === "service");
  const services = { kind: "service", items, total: items.length, runAs: ["notshared", "shared"] };
  await page.route("**/api/store/services", (route) => json(route, 200, services));
  const sent: Record<string, unknown>[] = [];
  await page.route("**/api/store/install", (route) => {
    const body = route.request().postDataJSON() as Record<string, unknown>;
    sent.push(body);
    const [status, reply] = answer(body);
    return json(route, status, reply);
  });
  await page.goto(origin + "/apps", { waitUntil: "networkidle" });
  const servicesTab = page.locator('[data-view="services"]');
  if (await servicesTab.count()) await servicesTab.click();
  return { page, sent, errors };
}

async function openDialog(page: Page) {
  const row = page.getByTestId("store-service").filter({ hasText: "Syncthing" });
  await row.getByTestId("store-service-install").click();
  await page.getByTestId("store-service-install-dialog").waitFor();
  return page.getByTestId("store-service-run-as");
}

const account = (field: ReturnType<Page["getByTestId"]>, name: string) =>
  field.locator(`[data-run-as="${name}"]`);

async function clean({ page, errors }: Opened) {
  const violations = (await page.evaluate(() => window.__violations)) as string[];
  assert.deepEqual(errors, [], "page errors");
  assert.deepEqual(violations, [], "CSP violations");
  await page.close();
}

const recorded = (body: Record<string, unknown>): [number, unknown] => [
  200,
  {
    id: "installed-9",
    itemId: body.itemId,
    kind: "service",
    name: "Syncthing",
    source: "Docker Hub",
    publisher: "syncthing",
    installRef: "syncthing/syncthing:latest",
    target: "box",
    installedAt: new Date().toISOString(),
    runAs: body.runAs,
  },
];

await check("the owner's account is chosen, the open side can be, a closed one cannot", async () => {
  const opened = await openApps(recorded);
  const field = await openDialog(opened.page);
  assert.equal(await account(field, "notshared").getAttribute("aria-checked"), "true", "owner's by default");
  assert.ok(!(await account(field, "shared").isDisabled()), "the open mesh side is offered");
  assert.ok(await account(field, "kindashared").isDisabled(), "the closed local side is not");
  await clean(opened);
});

await check("the chosen account is sent as runAs", async () => {
  const opened = await openApps(recorded);
  const field = await openDialog(opened.page);
  await account(field, "shared").click();
  assert.equal(await account(field, "shared").getAttribute("aria-checked"), "true", "shared chosen");
  await opened.page.getByTestId("store-service-continue").click();
  await opened.page.getByTestId("store-service-confirm").click();
  await opened.page.locator('[data-toast][data-tone="success"]').first().waitFor();
  assert.equal(opened.sent.length, 1, "one install");
  assert.equal(opened.sent[0]?.runAs, "shared", "runAs sent");
  assert.equal(opened.sent[0]?.target, "box", "a box install");
  await clean(opened);
});

await check("a refusal from the box is shown in the dialog", async () => {
  const sentence = "a service runs as shared only while this box shares its storage in a mesh";
  const opened = await openApps(() => [409, { error: sentence, reason: "sharedSideOff" }]);
  const field = await openDialog(opened.page);
  await account(field, "shared").click();
  await opened.page.getByTestId("store-service-continue").click();
  await opened.page.getByTestId("store-service-confirm").click();
  const dialog = opened.page.getByTestId("store-service-install-dialog");
  await dialog.getByText(sentence).waitFor();
  assert.ok(await dialog.isVisible(), "the dialog stays open");
  await clean(opened);
});

await browser.close();
await closeServer();
finish();
