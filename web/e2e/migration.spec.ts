import { readFile } from "node:fs/promises";

import type { Page } from "@playwright/test";
import { Schema } from "effect";

import { expect, test } from "./test.ts";

const decode = Schema.decodeSync(
  Schema.fromJsonString(
    Schema.Struct({
      entries: Schema.Array(Schema.Struct({ text: Schema.String })),
    }),
  ),
);
async function download(tab: Page) {
  await tab.getByRole("button", { name: "More" }).click();
  const ready = tab.waitForEvent("download");
  await tab.getByRole("button", { name: "Export Tymeit JSON" }).click();
  const raw = await readFile(await (await ready).path(), "utf8");
  return { raw, entries: decode(raw).entries };
}

test("backup from an idle tab includes the last confirmed save", async ({ page, context }) => {
  const idle = await context.newPage();
  await Promise.all(
    [page, idle].map(async (tab) => {
      await tab.goto("/");
      await expect(tab.getByLabel("Quick note")).toBeVisible();
    }),
  );
  await page.getByLabel("Quick note").fill("important note");
  await page.getByRole("button", { name: "Save note" }).click();
  await expect(page.getByRole("status")).toHaveText("Entry saved");
  const latest = await download(page),
    old = await download(idle);
  expect(latest.entries).toHaveLength(1);
  expect(old.entries).toEqual(latest.entries);
});

test("every confirmed concurrent save survives reload", async ({ page, context }) => {
  const tabs = [page, await context.newPage()];
  const saved = await Promise.all(
    tabs.map(async (tab, i) => {
      await tab.goto("/");
      const note = "save " + i;
      await tab.getByLabel("Quick note").fill(note);
      return { tab, note };
    }),
  );
  const results = await Promise.all(
    saved.map(async ({ tab, note }) => {
      await tab.getByRole("button", { name: "Save note" }).click();
      const status = await tab.getByRole("status").or(tab.getByRole("alert")).innerText();
      if (status === "Entry saved") return note;
      expect(status).toContain("changed in another window");
      return undefined;
    }),
  );
  await page.reload();
  const exported = await download(page);
  expect(exported.entries.length).toBeGreaterThan(0);
  expect(exported.entries.map((e) => e.text).toSorted()).toEqual(
    results.filter((x) => x !== undefined).toSorted(),
  );
});

async function preview(page: Page) {
  const file = {
    trackers: { private_tag: { label: "Sleep", type: "timer", started: 1700000000000 } },
    events: [
      {
        _id: "sensitive",
        note: "secret note #private_tag(50)",
        end: 1699999900000,
        lat: 51.555,
        lng: -0.222,
      },
      { note: "undated" },
    ],
  };
  await page.getByLabel("Choose JSON file").setInputFiles({
    name: "private.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(file)),
  });
}

for (const resume of [false, true]) {
  test(`Nomie timers resume only by choice, resume=${resume}`, async ({ page, browser }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/");
    await page.getByRole("button", { name: "Import Nomie" }).click();
    await preview(page);
    const checkbox = page.getByRole("checkbox", { name: /Resume Sleep/u });
    await expect(checkbox).not.toBeChecked();
    await page.getByText("Shareable counts only").click();
    const summary = await page.getByLabel("Migration counts").inputValue();
    expect(summary).not.toMatch(/private|secret|Sleep|sensitive|51\.555|1700000/u);
    expect(JSON.parse(summary)).toMatchObject({
      entriesAdded: 1,
      undated: 1,
      runningTimers: 1,
      locationRecords: 1,
    });
    if (resume) await checkbox.check();
    await page.getByRole("button", { name: "Confirm import" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await page.reload();
    const button = resume ? /Sleep.*Stop timer/u : /Sleep.*Start timer/u;
    await expect(page.getByRole("button", { name: button })).toBeVisible();
    const exported = await download(page);
    expect(exported.entries).toHaveLength(1);
    const fresh = await browser.newPage({ baseURL: page.url() });
    await fresh.goto("/");
    await fresh.getByRole("button", { name: "Import Nomie" }).click();
    await fresh.getByLabel("Choose JSON file").setInputFiles({
      name: "tymeit.json",
      mimeType: "application/json",
      buffer: Buffer.from(exported.raw),
    });
    if (resume) await expect(fresh.getByRole("checkbox", { name: /Resume Sleep/u })).toBeChecked();
    await fresh.getByRole("button", { name: "Confirm import" }).click();
    await expect(fresh.getByRole("button", { name: button })).toBeVisible();
    expect(await download(fresh)).toEqual(exported);
    await fresh.close();
  });
}
