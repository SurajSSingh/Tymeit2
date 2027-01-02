import { readFile } from "node:fs/promises";

import type { Page } from "@playwright/test";
import { Schema } from "effect";

import { expect, test } from "./test.ts";

const decode = Schema.decodeSync(
  Schema.fromJsonString(
    Schema.Struct({
      entries: Schema.Array(Schema.Struct({ text: Schema.String, id: Schema.String })),
      sources: Schema.Record(Schema.String, Schema.Unknown),
    }),
  ),
);

function fixture() {
  const fields = Object.fromEntries(
    Array.from({ length: 53 }, (_, i) => [
      "level" + i,
      { type: "range", label: "Level " + i, min: 1, max: 10, step: 1 },
    ]),
  );
  const events = Array.from({ length: 53000 }, (_, i) => ({
    _id: "n" + i,
    end: Date.now() - i * 3600000,
    note: i % 5 === 0 ? "#focus(600)" : "Journal " + i + " #level" + (i % 53) + "(4)",
    offset: 480,
    score: 1,
    modified: false,
    pinned: false,
    source: "n6",
  }));
  const trackers = {
    ...fields,
    focus: { type: "timer", label: "Focus" },
    checkin: { type: "note", label: "Check in", note: "#level1 #level2 #level3" },
  };
  return Buffer.from(JSON.stringify({ trackers, events }));
}

function journalRecord() {
  return new Promise<{ bytes: number; revision: string }>((resolve, reject) => {
    const open = indexedDB.open("tymeit");
    open.addEventListener("error", () => {
      reject(new Error("Open failed"));
    });
    open.onsuccess = () => {
      const db = open.result;
      const request = db.transaction("journal").objectStore("journal").get("tymeit:journal:1");
      request.onsuccess = () => {
        const value: unknown = request.result;
        db.close();
        if (typeof value === "string")
          resolve({ bytes: new Blob([value]).size, revision: value.split("\n", 1).join("") });
        else reject(new Error("No journal"));
      };
    };
  });
}

async function removeRecent(page: Page) {
  // Bound the actual record read and replaced on each tap, independent of CI speed.
  const { bytes, revision } = await page.evaluate(journalRecord);
  expect(bytes).toBeLessThan(256 * 1024);
  await page.getByLabel("Quick note").fill("Accidental log");
  await page.getByRole("button", { name: "Save note" }).click();
  await page.getByText("Accidental log").click();
  await page.getByRole("button", { name: "Delete entry" }).click();
  await page.getByRole("button", { name: "Confirm deletion" }).click();
  await expect(page.getByText("Accidental log")).toHaveCount(0);
  expect((await page.evaluate(journalRecord)).revision).toBe(revision);
}

test("timer and survey with 53000 entries", async ({ page }) => {
  test.setTimeout(120000);
  await page.goto("/");
  await page.getByRole("button", { name: "Import Nomie" }).click();
  await page
    .getByLabel("Choose JSON file")
    .setInputFiles({ name: "large.json", mimeType: "application/json", buffer: fixture() });
  await page.getByRole("button", { name: "Confirm import" }).click({ timeout: 60000 });
  await expect(page.getByRole("dialog")).toHaveCount(0, { timeout: 30000 });
  await page.reload();
  const focus = page.getByRole("button", { name: /^Focus.*Start timer/u });
  const stop = page.getByRole("button", { name: /^Focus.*Stop timer/u });
  await focus.waitFor({ timeout: 30000 });
  const start = Date.now();
  await focus.click();
  await stop.waitFor();
  const middle = Date.now();
  await stop.click();
  await focus.waitFor();
  console.log("start / stop ms", middle - start, Date.now() - middle);
  await removeRecent(page);
  await page.getByRole("button", { name: "Check in", exact: true }).click();
  const sliders = page.getByRole("slider");
  await expect(sliders).toHaveCount(3);
  const save = page.getByRole("button", { name: "Save survey" });
  await expect(save).toBeDisabled();
  await sliders.first().press("ArrowRight");
  await sliders.last().press("End");
  await save.click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.reload();
  await page.getByRole("button", { name: "More" }).click();
  await expect(page.getByText("53002 entries · 55 trackers")).toBeVisible();
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export Tymeit JSON" }).click();
  const data = decode(await readFile(await (await download).path(), "utf8"));
  expect(data.entries).toHaveLength(53002);
  expect(data.entries[0]?.text).toBe("#checkin #level1(2) #level3(10)");
  expect(data.entries[1]?.text).toMatch(/^#focus\(/u);
  expect(data.entries.at(-1)?.id).toBe("nomie:n52999");
  expect(Object.keys(data.sources)).toHaveLength(53000);
});

test("a previous release journal upgrades on save and rejects stale writes", async ({
  page,
  context,
}) => {
  await page.goto("/");
  await expect(page.getByLabel("Quick note")).toBeVisible();
  await page.evaluate(async () => {
    const open = indexedDB.open("tymeit");
    await new Promise<void>((resolve, reject) => {
      open.onsuccess = () => {
        const db = open.result;
        const tx = db.transaction("journal", "readwrite");
        const entries = Array.from({ length: 800 }, (_, i) => ({
          id: "old" + i,
          at: 1700000000000 + i,
          text: "Older note " + i,
        }));
        tx.objectStore("journal").put(
          JSON.stringify({ tymeit: 1, entries, trackers: [] }),
          "tymeit:journal:1",
        );
        tx.oncomplete = () => {
          db.close();
          resolve();
        };
        tx.addEventListener("abort", () => {
          reject(new Error("Seed failed"));
        });
      };
    });
  });
  const stale = await context.newPage();
  await Promise.all([page.reload(), stale.goto("/")]);
  await stale.getByLabel("Quick note").fill("Stale");
  await page.getByLabel("Quick note").fill("New note");
  await page.getByRole("button", { name: "Save note" }).click();
  await expect(page.getByText("New note")).toBeVisible();
  await stale.getByRole("button", { name: "Save note" }).click();
  await expect(stale.getByRole("alert")).toContainText("another window");
  await page.reload();
  await page.getByRole("button", { name: "Timeline" }).click();
  await page.getByLabel("Search timeline").fill("Older note 799");
  await page.getByRole("button", { name: /Older note 799/u }).click();
  await page.getByRole("button", { name: "Delete entry" }).click();
  await page.getByRole("button", { name: "Confirm deletion" }).click();
  await expect(page.getByText("No matching entries.")).toBeVisible();
  await page.reload();
  await page.getByRole("button", { name: "More" }).click();
  await expect(page.getByText("800 entries · 0 trackers")).toBeVisible();
});
