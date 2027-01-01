import { expect, it } from "@effect/vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import { Layer } from "effect";
import { KeyValueStore } from "effect/persistence";
import { page } from "vite-plus/test/browser";

import { WebPlatform } from "#lib/platform/web/index.ts";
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
  const last = await screen.findByRole("button", { name: /^Tasks/u });
  last.scrollIntoView({ block: "end" });
  const note = screen.getByLabelText("Quick note").getBoundingClientRect();
  const nav = screen.getByRole("navigation").getBoundingClientRect();
  expect(last.getBoundingClientRect().bottom).toBeLessThanOrEqual(note.top);
  expect(note.bottom).toBeLessThanOrEqual(nav.top);
  expect(nav.bottom).toBeLessThanOrEqual(window.innerHeight);
});

it("shows the recorded amount while filtering the Health board", async () => {
  render(Root, { component: App, platform: Layer.merge(WebPlatform, KeyValueStore.layerMemory) });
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
