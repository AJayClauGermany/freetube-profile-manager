import process from "node:process";

import { beforeAll, describe, expect, test } from "vite-plus/test";

import { freetube, setUp, unavailable, withApp } from "./driver.ts";

// CI has to run these, so there a missing requirement is a failure.
if (unavailable !== undefined && process.env["CI"] !== undefined) {
  throw new Error(`Cannot run the desktop tests: ${unavailable}`);
}

/** A line of FreeTube's file. */
const profile = (_id: string, name: string, subscriptions: readonly object[]) =>
  `${JSON.stringify({ _id, name, bgColor: "#000000", textColor: "#FFFFFF", subscriptions })}\n`;

describe.skipIf(unavailable !== undefined)(`desktop app (${unavailable ?? "available"})`, () => {
  beforeAll(setUp);

  test("fulfils the platform contract", async () => {
    const results = await withApp(async ({ open, evaluate }) => {
      await open("/dev/contract");
      return evaluate(`
        const items = document.querySelectorAll("[data-testid=results] li");
        return items.length > 0 ? [...items].map((item) => item.textContent.trim()) : null;
      `);
    });
    expect(results).not.toEqual([]);
    expect(results).toEqual((results as string[]).filter((result) => result.startsWith("ok:")));
  });

  test("plans a change, and saves it to FreeTube after a restart", async () => {
    const ada = { id: "UC1", name: "Ada", thumbnail: "ada.jpg" };
    const before = profile("allChannels", "All Channels", [ada]) + profile("m", "Music", []);
    await freetube.write(before);
    const isUnsaved = `return document.body.innerText.includes("1 change not saved") || null`;

    await withApp(async ({ evaluate }) => {
      await evaluate(`
        const box = document.querySelector("[aria-label='Ada in Music']");
        box?.click();
        return box && true;
      `);
      await evaluate(isUnsaved);
      expect(await freetube.read()).toBe(before);
    });
    await withApp(async ({ evaluate }) => {
      await evaluate(isUnsaved);
      await evaluate(`
        const buttons = [...document.querySelectorAll("button")];
        buttons.find((button) => button.textContent === "Save to FreeTube").click();
        return true;
      `);
      await evaluate(`return document.body.innerText.includes("not saved") ? null : true`);
      const lines = (await freetube.read()).slice(before.length);
      expect(JSON.parse(lines)).toEqual(JSON.parse(profile("m", "Music", [ada])));
    });
  });
});
