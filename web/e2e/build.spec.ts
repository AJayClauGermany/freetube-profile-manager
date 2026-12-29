import { expect, test } from "./test.ts";

test("works offline after the first visit", async ({ context, page }) => {
  await page.goto("/");
  await page.evaluate(() => navigator.serviceWorker.ready);
  await context.setOffline(true);

  await page.goto("/?from=offline");
  await expect(page.getByRole("alert")).toContainText("Use the desktop app");
});

test("can be installed", async ({ context, page }) => {
  await page.goto("/");
  await page.evaluate(() => navigator.serviceWorker.ready);
  const devtools = await context.newCDPSession(page);
  const { installabilityErrors } = await devtools.send("Page.getInstallabilityErrors");
  // Playwright's browser contexts are always incognito.
  expect(installabilityErrors.map(({ errorId }) => errorId)).toEqual(["in-incognito"]);
});

test("has no development tools", async ({ page }) => {
  await page.goto("/?mock=freetube");
  await expect(page.getByRole("alert")).toContainText("Use the desktop app");
});
