import { render, screen, waitFor, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vite-plus/test";

import { withScenarios } from "../mocks/index.ts";
import { WebPlatform } from "../platform/web/index.ts";
import Root from "../Root.svelte";
import Profiles from "./Profiles.svelte";

const open = (...mocks: string[]) =>
  render(Root, { component: Profiles, platform: withScenarios(WebPlatform, mocks) });

const isChecked = (name: string) =>
  screen.queryByRole<HTMLInputElement>("checkbox", { name })?.checked;
const click = async (role: "button" | "checkbox", name: string) => {
  await userEvent.click(await screen.findByRole(role, { name }));
};

beforeEach(() => {
  localStorage.clear();
});

test("remembers changes until they are saved to FreeTube", async () => {
  const { unmount } = open("freetube");
  await click("checkbox", "Amber Labs in Music");
  await screen.findByText(/1 change not saved/u);

  unmount();
  open("freetube");
  await expect.poll(() => isChecked("Amber Labs in Music")).toBe(true);
  await click("button", "Save to FreeTube");
  await waitFor(() => {
    expect(screen.queryByText(/not saved/u)).toBeNull();
  });
  await expect.poll(() => isChecked("Amber Labs in Music")).toBe(true);
});

test("moves the selected channels to another profile", async () => {
  open("freetube");
  await userEvent.selectOptions(await screen.findByLabelText("Show"), "In Cooking");
  await userEvent.type(screen.getByLabelText("Search channels"), "amber");
  await click("checkbox", "Select Amber Kitchen");
  await userEvent.selectOptions(
    screen.getByLabelText("Profile for the selected channels"),
    "Making",
  );
  await click("button", "Move from Cooking");
  await screen.findByText("No channel matches.");

  await userEvent.selectOptions(screen.getByLabelText("Show"), "All channels");
  await expect.poll(() => isChecked("Amber Kitchen in Cooking")).toBe(false);
  await expect.poll(() => isChecked("Amber Kitchen in Making")).toBe(true);
});

test("covers every channel with A–Z profiles", async () => {
  open("freetube");
  await click("button", "Make A–Z profiles");
  await screen.findByText("Every channel is in a profile with at most 124 channels.");
  expect(screen.getByRole("button", { name: /A–Z 3 106 \/ 124, new/u })).toBeTruthy();
});

test("keeps profiles apart", async () => {
  open("freetube");
  await click("button", "Keep apart…");
  const dialog = within(screen.getByRole("dialog"));
  await userEvent.click(dialog.getByRole("checkbox", { name: "Cooking" }));
  await userEvent.click(dialog.getByRole("checkbox", { name: "News" }));
  await click("button", "Keep these apart");
  await screen.findByText("Cooking or News");
  await click("button", "Close");

  await click("checkbox", "Amber Kitchen in News");
  await expect.poll(() => isChecked("Amber Kitchen in News")).toBe(true);
  await expect.poll(() => isChecked("Amber Kitchen in Cooking")).toBe(false);
});

test("explains why nothing can be saved while FreeTube is open", async () => {
  open("freetube-open");
  await click("checkbox", "Amber Labs in Music");
  await screen.findByText(/Close FreeTube to save/u);
  await click("button", "Save to FreeTube");
  expect((await screen.findByRole("alert")).textContent).toContain("FreeTube is open");
  await expect.poll(() => isChecked("Amber Labs in Music")).toBe(true);
});

test("gives way to what FreeTube changed", async () => {
  open("freetube-interferes");
  await click("checkbox", "Amber Labs in News");
  await click("checkbox", "Zen Labs in News");
  await screen.findByText(/2 changes not saved/u);
  // Meanwhile, FreeTube puts "Amber Labs" into Music.
  await click("button", "Save to FreeTube");
  expect((await screen.findByRole("status")).textContent).toContain("its version: Amber Labs");
  await expect.poll(() => isChecked("Amber Labs in Music")).toBe(true);
  await expect.poll(() => isChecked("Amber Labs in News")).toBe(false);
  await expect.poll(() => isChecked("Zen Labs in News")).toBe(true);
});

// The app said nothing: it stayed on "Loading…", or as if nobody had clicked on the button.
test("says so after a crash, and lets people try again", async () => {
  open("freetube-crashes");
  expect((await screen.findByRole("alert")).textContent).toContain("Something went wrong");
  await click("button", "Try again");

  await click("checkbox", "Amber Labs in Music");
  await screen.findByText(/1 change not saved/u);
  await click("button", "Save to FreeTube");
  expect((await screen.findByRole("alert")).textContent).toContain("Something went wrong");
  await screen.findByText(/1 change not saved/u);
  await click("button", "Save to FreeTube");
  await waitFor(() => {
    expect(screen.queryByText(/not saved/u)).toBeNull();
  });
});

test("says that browsers cannot do it", async () => {
  open();
  expect((await screen.findByRole("alert")).textContent).toContain("Use the desktop app");
});
