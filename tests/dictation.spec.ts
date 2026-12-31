import { test, expect, type Page } from "@playwright/test";
import { needsHarness } from "./harness";

/** Settings the dictation leans on, on the harness (harness/main.ts). */
type Invoke = (cmd: string, args?: unknown, o?: unknown) => unknown;
const open = async (
  page: Page,
  { saved = {}, fails = {} }: { saved?: object; fails?: object } = {},
) => {
  await page.setViewportSize({ width: 1000, height: 900 });
  await page.addInitScript(
    ({ saved, fails }) => {
      const w = window as unknown as Record<string, unknown>;
      const calls = (w.calls = [] as unknown[]);
      let mock: Invoke = () => null;
      w.__TAURI_INTERNALS__ = Object.defineProperty({}, "invoke", {
        get: () => async (cmd: string, args?: unknown, o?: unknown) => {
          calls.push([cmd, args]);
          if (cmd in fails) throw (fails as Record<string, string>)[cmd];
          return mock(cmd, args, o);
        },
        set: (f: Invoke) => {
          mock = f;
          for (const [key, value] of Object.entries(saved))
            f("change_kalima_setting", { key, value });
        },
      });
    },
    { saved, fails },
  );
  needsHarness();
  await page.goto("/harness/index.html?lang=en");
  await page.getByRole("button", { name: "Settings" }).first().click();
};
const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) =>
      (window as unknown as { calls: [string, unknown][] }).calls
        .filter(([name]) => name === c)
        .map(([, args]) => args),
    cmd,
  );

test("an unplugged microphone stays chosen, and can be changed", async ({
  page,
}) => {
  await open(page, { saved: { selected_microphone: "Desk mic" } });
  await page.getByRole("button", { name: "Microphone", exact: true }).click();
  const mic = page.locator(".set-select select").first();
  await expect(mic).toHaveValue("Desk mic");
  // Nothing else is chosen in the list, so each of the others can be.
  await mic.selectOption("Default");
  await expect(mic).toHaveValue("Default");
  await expect(mic.locator("option", { hasText: "Desk mic" })).toHaveCount(0);
});

test("a shortcut can be changed where handy-keys couldn't start", async ({
  page,
}) => {
  await open(page, {
    fails: { start_handy_keys_recording: "HandyKeysState not initialized" },
  });
  await page.getByRole("button", { name: "Shortcuts", exact: true }).click();
  await page.getByRole("button", { name: "Change" }).nth(1).click();
  await expect(page.locator("[data-capturing-shortcut]")).toBeVisible();
  await page.keyboard.press("Control+Alt+KeyH");
  await expect
    .poll(() => calls(page, "change_binding"))
    .toEqual([expect.objectContaining({ id: "hands_free" })]);
  // The other shortcuts slept meanwhile, and are back.
  expect(await calls(page, "suspend_all_bindings")).toHaveLength(1);
  await expect.poll(() => calls(page, "resume_all_bindings")).toHaveLength(1);
});
