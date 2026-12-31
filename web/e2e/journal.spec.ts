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
