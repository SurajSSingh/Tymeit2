import { expect, test } from "./test.ts";

test("a recovered default sets the slider without answering for me", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Import Nomie" }).click();
  await page.getByLabel("Choose JSON file").setInputFiles({
    name: "defaults.json",
    mimeType: "application/json",
    buffer: Buffer.from(
      JSON.stringify({
        trackers: {
          mood: { type: "range", label: "Mood", min: -5, max: 5, default: "0" },
          energy: { type: "range", label: "Energy", min: 1, max: 10, default: "6" },
          survey: { type: "note", label: "Morning", note: "#mood #energy" },
        },
      }),
    ),
  });
  await page.getByRole("button", { name: "Confirm import" }).click();
  await page.getByRole("button", { name: "Morning", exact: true }).click();
  await expect(page.getByRole("slider", { name: "Mood" })).toHaveValue("0");
  await expect(page.getByRole("button", { name: "Save survey" })).toBeDisabled();
  await page.getByRole("button", { name: "Use 6 for Energy" }).click();
  await page.getByRole("button", { name: "Save survey" }).click();
  await expect(page.getByRole("button", { name: /#survey #energy\(6\)$/u })).toBeVisible();
  await page.getByRole("button", { name: "Edit Mood" }).click();
  await page.getByLabel("Default value").fill("3");
  await page.getByRole("button", { name: "Save tracker" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.reload();
  await page.getByRole("button", { name: "Mood", exact: true }).click();
  await expect(page.getByRole("slider")).toHaveValue("3");
});

test("close keeps a timer running and confirmed discard logs nothing", async ({ page }) => {
  await page.goto("/");
  const button = (name: string | RegExp) => page.getByRole("button", { name });
  await button("Focus Start timer").click();
  await button("Cancel timer Focus").click();
  await button("Close").click();
  await expect(button(/Focus .*Stop timer/u)).toBeVisible();
  await button("Cancel timer Focus").click();
  await button("Discard timer").click();
  await expect(button("Focus Start timer")).toBeVisible();
  await button("Focus Start timer").click();
  await button(/Focus .*Stop timer/u).click();
  await button("Discard saved session").click();
  await button("Confirm discard").click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await button("Sleep Start timer").click();
  await button(/Sleep .*Stop timer/u).click();
  await button("Discard session").click();
  await button("Confirm discard").click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.reload();
  await expect(button("Sleep Start timer")).toBeVisible();
  await expect(button("Focus Start timer")).toBeVisible();
  await expect(page.getByText("No entries for this day yet.")).toBeVisible();
});

test("review Sleep in the quick note without losing another draft", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  const note = page.getByLabel("Quick note");
  const button = (name: string | RegExp) => page.getByRole("button", { name });
  await note.fill("Previous draft");
  await button("Sleep Start timer").click();
  await button(/Sleep .*Stop timer/u).click();
  await page
    .getByRole("group", { name: /How rested/u })
    .getByRole("button", { name: "4" })
    .click();
  await button("Edit in What’s up?").click();
  await expect(note).toHaveValue(/^#sleep\([\d.]+\) #rested\(4\)$/u);
  await note.fill((await note.inputValue()) + " Woke early");
  await button("Save note").click();
  await expect(note).toHaveValue("Previous draft");
  await page.reload();
  await expect(button(/#sleep\(/u)).toHaveCount(1);
  await expect(button(/#rested\(4\) Woke early/u)).toBeVisible();
});

test("move a board on a phone and keep the selection and membership", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await page.goto("/");
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  await button("Health").click();
  await button("Reorder boards").click();
  await button("Move Health down").click();
  await button("Save order").click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(button("Health")).toHaveAttribute("aria-pressed", "true");
  await page.reload();
  await expect(page.getByRole("group", { name: "Boards" }).getByRole("button")).toHaveText([
    "All",
    "Wellness",
    "Health",
    "Productivity",
  ]);
  await button("Health").click();
  await expect(button("Water")).toBeVisible();
  await expect(button("Focus Start timer")).toHaveCount(0);
});

test("logging during a background preview protects the new note", async ({ page }) => {
  const gate = Promise.withResolvers<void>();
  await page.route("**/preview.worker.ts*", async (route) => {
    await gate.promise;
    await route.continue();
  });
  await page.goto("/");
  const button = (name: string | RegExp) => page.getByRole("button", { name });
  await button("Import Nomie").click();
  await page.getByLabel("Choose JSON file").setInputFiles({
    name: "sample.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({ events: [{ note: "Original entry", end: 1700000000 }] })),
  });
  await expect(page.getByRole("progressbar")).toBeVisible();
  await button("Run in background").click();
  await page.getByLabel("Quick note").fill("New coffee");
  await button("Save note").click();
  await expect(page.getByText("New coffee")).toBeVisible();
  gate.resolve();
  await button(/View import/u).click();
  await expect(button("Confirm import")).toHaveCount(0);
  await button("Refresh preview").click();
  await button("Confirm import").click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.reload();
  await button("Timeline").click();
  await expect(page.getByText("New coffee")).toBeVisible();
  await expect(page.getByText("Original entry")).toBeVisible();
});
