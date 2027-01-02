import { expect, it } from "@effect/vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { Layer } from "effect";
import { page } from "vite-plus/test/browser";

import { WebPlatform } from "#lib/platform/web/index.ts";
import { webStorage } from "#lib/platform/web/storage.ts";
import Root from "#lib/Root.svelte";

import App from "./App.svelte";

it("shows its version", async () => {
  render(Root, { component: App, platform: WebPlatform });
  const version = await screen.findByText(/^Version/u);
  expect(version.textContent).toMatch(/^Version \d+\.\d+\.\d+$/u);
});

it("keeps the last tracker and the quick note reachable on a short phone", async () => {
  await page.viewport(320, 568);
  render(Root, { component: App, platform: WebPlatform });
  const last = await screen.findByRole("button", { name: /^Food/u });
  last.scrollIntoView({ block: "end" });
  const note = screen.getByLabelText("Quick note").getBoundingClientRect();
  const nav = screen.getByRole("navigation").getBoundingClientRect();
  expect(last.getBoundingClientRect().bottom).toBeLessThanOrEqual(note.top);
  expect(note.bottom).toBeLessThanOrEqual(nav.top);
  expect(nav.bottom).toBeLessThanOrEqual(window.innerHeight);
});

it("shows the recorded amount while filtering the Health board", async () => {
  render(Root, {
    component: App,
    platform: Layer.merge(WebPlatform, webStorage(crypto.randomUUID())),
  });
  const input = await screen.findByLabelText("Quick note");
  await fireEvent.input(input, { target: { value: "Lunch #water(2)" } });
  await fireEvent.click(screen.getByRole("button", { name: "Save note" }));
  await screen.findByText("2 glasses");
  await fireEvent.click(screen.getByRole("button", { name: "Health" }));
  expect(screen.queryByText("Mood")).toBeNull();
  expect(screen.getByText("Coffee")).toBeVisible();
  await fireEvent.input(screen.getByLabelText("Filter trackers"), { target: { value: "water" } });
  expect(screen.queryByText("Coffee")).toBeNull();
  expect(screen.getByRole("button", { name: "Water 2 glasses" })).toBeVisible();
});

function openJournal() {
  return render(Root, {
    component: App,
    platform: Layer.merge(WebPlatform, webStorage(crypto.randomUUID())),
  });
}

async function tap(name: RegExp | string) {
  await fireEvent.click(await screen.findByRole("button", { name }));
}

it("saves the sleep interval with just the selected rating", async () => {
  openJournal();
  await tap("Sleep Start timer");
  await tap(/^Sleep .*Stop timer/u);
  const form = within(await screen.findByRole("dialog", { name: /Sleep check-in/u }));
  const save = form.getByRole("button", { name: "Save answers" });
  expect(save).toBeDisabled();
  const rested = within(form.getByRole("group", { name: /How rested/u }));
  await fireEvent.click(rested.getByRole("button", { name: "4" }));
  await fireEvent.click(save);
  expect(await screen.findByRole("button", { name: "Rested 4" })).toBeVisible();
  expect(screen.getByRole("button", { name: "Groggy" })).toBeVisible();
  expect(screen.getByRole("button", { name: /#sleep\([\d.]+\) #rested\(4\)/u })).toBeVisible();
});

it("keeps the duration on skip and saves a later meal with food details", async () => {
  openJournal();
  await tap("Eating Start timer");
  await tap(/^Eating .*Stop timer/u);
  await tap("Skip");
  expect(await screen.findByRole("button", { name: /#eating\([\d.]+\)$/u })).toBeVisible();
  await tap(/^Eating .*Start timer/u);
  await tap(/^Eating .*Stop timer/u);
  await fireEvent.input(await screen.findByLabelText("What did you eat?"), {
    target: { value: "Soup and bread" },
  });
  await tap("Save answers");
  expect(
    await screen.findByRole("button", { name: /#eating\([\d.]+\) #food Soup and bread/u }),
  ).toBeVisible();
  expect(screen.getByRole("button", { name: "Food 1" })).toBeVisible();
});

it("asks a custom question for a linked tracker and allows unlinking", async () => {
  openJournal();
  await tap("Edit Focus");
  const select = screen.getByLabelText("Add follow-up tracker");
  await fireEvent.change(select, { target: { value: "energy" } });
  const prompt = "How much energy is left?";
  await fireEvent.input(screen.getByLabelText("Question for energy"), {
    target: { value: prompt },
  });
  await tap("Save tracker");
  await waitFor(() => {
    expect(screen.queryByRole("dialog")).toBeNull();
  });
  await tap("Focus Start timer");
  await tap(/^Focus .*Stop timer/u);
  expect(await screen.findByText(prompt)).toBeVisible();
  await tap("3");
  await tap("Save answers");
  expect(await screen.findByRole("button", { name: "Energy 3" })).toBeVisible();
  await tap("Edit Focus");
  await tap("Remove question for energy");
  await tap("Save tracker");
  await waitFor(() => {
    expect(screen.queryByRole("dialog")).toBeNull();
  });
  await tap(/^Focus .*Start timer/u);
  await tap(/^Focus .*Stop timer/u);
  expect(await screen.findByText("Focus saved")).toBeVisible();
  expect(screen.queryByRole("dialog")).toBeNull();
});
