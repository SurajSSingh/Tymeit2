import { expect, test } from "./test.ts";

test("preview, cancel and merge a Nomie book without replacing existing notes", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByLabel("Quick note").fill("Lunch #water(2) @sam +work");
  await page.getByRole("button", { name: "Save note" }).click();
  await expect(page.getByText("2 glasses")).toBeVisible();
  const open = async () => {
    await page.getByRole("button", { name: /^Import/u }).click();
    await page.getByLabel("Choose JSON file").setInputFiles({
      name: "nomie.json",
      mimeType: "application/json",
      buffer: Buffer.from(
        JSON.stringify({
          version: "6.1",
          files: {
            "data/books/2024-01-1": [
              { _id: "a", end: 1704110400000, note: "Breakfast #tea" },
              { _id: "b", end: 1704110500000, note: "Morning walk" },
            ],
            "trackers.json": { tea: { type: "tick", label: "Tea" } },
          },
        }),
      ),
    });
    await expect(page.getByRole("dialog", { name: "Review import" })).toContainText("New entries");
  };
  await open();
  await page.getByRole("button", { name: "Cancel" }).click();
  await page.getByRole("button", { name: "Timeline" }).click();
  await expect(page.getByText("Breakfast", { exact: false })).toHaveCount(0);
  await open();
  await page.getByRole("button", { name: "Confirm import" }).click();
  await expect(page.getByText("Breakfast", { exact: false })).toBeVisible();
  await page.reload();
  await page.getByRole("button", { name: "Timeline" }).click();
  await page.getByLabel("Search timeline").fill("@sam");
  await expect(page.getByText("Lunch", { exact: false })).toBeVisible();
  await expect(page.getByText("Morning walk")).toHaveCount(0);
});

const morningBackup = {
  name: "sleep.json",
  mimeType: "application/json",
  buffer: Buffer.from(
    JSON.stringify({
      version: "6.1",
      files: {
        "trackers.json": {
          sleep: { type: "timer", label: "Sleep" },
          survey: { type: "note", note: "#sleep #mood #energy #dreams #water #weather" },
          mood: { type: "range", label: "Mood" },
          energy: { type: "range", label: "Energy" },
          dreams: { type: "tick", label: "Dreams" },
          water: { type: "value", label: "Water" },
          weather: { type: "picker", label: "Weather", picks: ["Rain", "Sun"] },
        },
      },
    }),
  ),
};

test("a Nomie survey survives reopening a running timer and answering after the stop", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByRole("button", { name: /^Import/u }).click();
  await page.getByLabel("Choose JSON file").setInputFiles(morningBackup);
  await expect(page.getByText(/After stopping Sleep/u)).toBeVisible();
  await page.getByRole("button", { name: "Confirm import" }).click();
  await page.getByRole("button", { name: "More" }).click();
  await page.getByRole("button", { name: "Add starter questions" }).click();
  await expect(page.getByRole("status")).toContainText("#exercise, #eating");
  await page.getByRole("button", { name: "Track" }).click();
  await expect(page.getByRole("button", { name: "Eating Start timer" })).toBeVisible();
  await page.getByRole("button", { name: "Sleep Start timer" }).click();
  await expect(page.getByRole("button", { name: /Stop timer/u })).toBeVisible();
  await page.reload();
  await page.getByRole("button", { name: /Stop timer/u }).click();
  const dialog = page.getByRole("dialog", { name: /Sleep check-in/u });
  await dialog
    .getByRole("group", { name: /Energy/u })
    .getByRole("button", { name: "4", exact: true })
    .click();
  await dialog.getByLabel("Dreams", { exact: true }).fill("0");
  await dialog.getByLabel("Water", { exact: true }).fill("1.5");
  await dialog.getByRole("button", { name: "Sun" }).click();
  await dialog.getByRole("button", { name: "Save answers" }).click();
  await expect(dialog).toHaveCount(0);
  await page.reload();
  const entry = page.getByRole("button", { name: /#sleep\(/u });
  await expect(entry).toHaveAccessibleName(
    /#sleep\([\d.]+\) #energy\(4\) #dreams\(0\) #water\(1\.5\) #weather\(Sun\)$/u,
  );
});

const repeatedBackup = {
  name: "routine.json",
  mimeType: "application/json",
  buffer: Buffer.from(
    JSON.stringify({
      trackers: {
        sleep: { type: "timer", label: "Sleep", emoji: "🌙" },
        coffee: { type: "tick", label: "Coffee" },
        mood: { type: "range", label: "Mood" },
      },
      events: [
        { end: 1700000000, note: "#sleep(28800) #mood(4) #coffee" },
        { end: 1700086400, note: "#sleep(24300) #coffee" },
        { end: 1700086460, note: "#mood(3)" },
        { end: 1700172800, note: "#sleep(27000) #mood(5)" },
      ],
    }),
  ),
};

test("choose a recurring question on repeat import without duplicating history", async ({
  page,
}) => {
  await page.goto("/");
  const review = async () => {
    await page.getByRole("button", { name: /^Import/u }).click();
    await page.getByLabel("Choose JSON file").setInputFiles(repeatedBackup);
    await expect(page.getByText("Suggested questions")).toBeVisible();
  };
  const mood = page.getByRole("checkbox", { name: /Mood.*3 of 3 stops/u });
  const coffee = page.getByRole("checkbox", { name: /Coffee.*2 of 3 stops/u });
  const confirm = page.getByRole("button", { name: "Confirm import" });
  await review();
  await expect(mood).not.toBeChecked();
  await page.getByRole("button", { name: "Select all" }).click();
  await expect(coffee).toBeChecked();
  await expect(mood).toBeChecked();
  await page.getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("button", { name: "Water", exact: true })).toBeVisible();
  await review();
  await expect(mood).not.toBeChecked();
  await confirm.click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await review();
  await expect(confirm).toBeDisabled();
  await mood.check();
  await expect(coffee).not.toBeChecked();
  await page.setViewportSize({ width: 390, height: 844 });
  await confirm.click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.reload();
  await page.getByRole("button", { name: "More" }).click();
  await expect(page.getByText("4 entries · 3 trackers")).toBeVisible();
  await page.getByRole("button", { name: "Track" }).click();
  await page.getByRole("button", { name: "Sleep Start timer" }).click();
  await page.getByRole("button", { name: /Stop timer/u }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByText("#mood")).toBeVisible();
  await expect(dialog.getByText("#coffee")).toHaveCount(0);
});

test("repeat import restores missing survey controls and keeps local settings", async ({
  page,
}) => {
  await page.goto("/");
  const preview = async (label: string, note: string) => {
    await page.getByRole("button", { name: "Import Nomie" }).click();
    await page.getByLabel("Choose JSON file").setInputFiles({
      name: "survey.json",
      mimeType: "application/json",
      buffer: Buffer.from(
        JSON.stringify({
          trackers: {
            checkin: { type: "note", label, note },
            mood: { type: "range", label: "Mood", min: 0, max: 5 },
            energy: { type: "range", label: "Energy", min: 1, max: 10 },
          },
        }),
      ),
    });
    await expect(page.getByRole("dialog", { name: "Review import" })).toBeVisible();
  };
  const confirm = page.getByRole("button", { name: "Confirm import" });
  await preview("My check-in", "");
  await confirm.click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await preview("Original label", "#energy #mood #energy #unknown");
  await expect(page.getByText(/Survey · My check-in/u)).toBeVisible();
  await confirm.click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.reload();
  await page.getByRole("button", { name: "My check-in", exact: true }).click();
  const sliders = page.getByRole("slider");
  await expect(sliders).toHaveCount(2);
  await expect(sliders.first()).toHaveAccessibleName("Energy");
  await sliders.last().press("End");
  await page.getByRole("button", { name: "Save survey" }).click();
  await expect(page.getByRole("button", { name: /#checkin #mood\(5\)/u })).toBeVisible();
  await preview("Replacement", "#mood #energy");
  await expect(confirm).toBeDisabled();
});
