import { expect, test } from "./test.ts";

test("works offline after the first visit", async ({ context, page }) => {
  await page.goto("./");
  await page.evaluate(() => navigator.serviceWorker.ready);
  await context.setOffline(true);

  await page.goto("./?from=offline");
  await page.getByRole("button", { name: /^Coffee/u }).click();
  await expect(page.getByText("#coffee")).toBeVisible();
  await page.reload();
  await expect(page.getByText("#coffee")).toBeVisible();
  await expect(page.getByText(/^Version \d/u)).toBeVisible();
});

test("can be installed", async ({ context, page }) => {
  await page.goto("./");
  await page.evaluate(() => navigator.serviceWorker.ready);
  const devtools = await context.newCDPSession(page);
  const { installabilityErrors } = await devtools.send("Page.getInstallabilityErrors");
  // Playwright's browser contexts are always incognito.
  expect(installabilityErrors.map(({ errorId }) => errorId)).toEqual(["in-incognito"]);
});

// During development, the name of a mock that does not exist is an error.
test("has no development tools", async ({ page }) => {
  await page.goto("./?mock=unknown");
  await expect(page.getByText(/^Version \d/u)).toBeVisible();
});

test("a waiting update leaves drafts alone and reloads only on request", async ({ page }) => {
  await page.goto("./");
  await page.evaluate(() => navigator.serviceWorker.ready);
  const update = page.getByRole("button", { name: "Update and reload" });
  await expect(update).toHaveCount(0);
  const note = page.getByLabel("Quick note");
  await note.fill("Still writing");
  // A distinct worker URL triggers the same waiting lifecycle as a new deployment.
  await page.evaluate(async () => {
    await navigator.serviceWorker.register("./service-worker.js?next");
  });
  await expect(update).toBeDisabled();
  await page.getByRole("button", { name: "Later" }).click();
  await expect(update).toHaveCount(0);
  await expect(note).toHaveValue("Still writing");
  await page.getByRole("button", { name: "Save note" }).click();
  await page.getByRole("button", { name: "More" }).click();
  await expect(update).toBeEnabled();
  await Promise.all([page.waitForEvent("load"), update.click()]);
  await expect(page.getByText("Still writing")).toBeVisible();
});

test("prepares a local backup offline and can cancel the review", async ({ page, context }) => {
  await page.goto("./");
  await page.evaluate(() => navigator.serviceWorker.ready);
  await context.setOffline(true);
  await page.reload();
  await page.getByRole("button", { name: "Import Nomie" }).click();
  await page.getByLabel("Choose JSON file").setInputFiles({
    name: "offline.json",
    mimeType: "application/json",
    buffer: Buffer.from(
      JSON.stringify({ events: [{ note: "Private offline note", end: 1700000000 }] }),
    ),
  });
  await expect(page.getByRole("button", { name: "Confirm import" })).toBeEnabled();
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await page.reload();
  await page.getByRole("button", { name: "Timeline" }).click();
  await expect(page.getByText("Your entries will appear here.")).toBeVisible();
});
