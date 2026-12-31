import { test, expect, type Page } from "@playwright/test";
import { needsHarness } from "./harness";

/** The first setup, on the harness (made-up app answers; see harness/main.ts). */
const open = async (page: Page, query: string) => {
  await page.setViewportSize({ width: 720, height: 620 });
  needsHarness();
  await page.goto(`/harness/index.html?onboard=1&${query}`);
};
const next = (page: Page) => page.locator("footer .btn.primary");
const calls = (page: Page, name: string) =>
  page.evaluate(
    (n) =>
      (window as unknown as { __ipcLog: string[] }).__ipcLog.filter((c) =>
        c.includes(n),
      ).length,
    name,
  );

test("one click asks once, and the row follows the answer", async ({
  page,
}) => {
  await open(page, "access=not_asked&noperm=1");
  await next(page).click();
  const rows = page.locator(".permission-card");
  await expect(rows).toHaveCount(3);
  await rows.nth(0).getByRole("button", { name: "Allow" }).click();
  await expect(rows.nth(0)).toContainText("Allowed");
  // Readable from its first frame: macOS pauses animations behind a window.
  const first = await rows
    .nth(0)
    .locator(".permission-status")
    .evaluate((el) => {
      for (const a of el.getAnimations()) {
        a.pause();
        a.currentTime = 0;
      }
      return getComputedStyle(el).opacity;
    });
  expect(first).toBe("1");
  expect(await calls(page, "ask_microphone_access")).toBe(1);
  expect(await calls(page, "privacy_settings")).toBe(0);

  // Accessibility can only be switched on in the settings: the way there
  // stays, and coming back without it says what to try.
  await rows.nth(1).getByRole("button", { name: "Allow" }).click();
  const settings = rows.nth(1).getByRole("button", { name: "Open settings" });
  await expect(settings).toBeVisible();
  expect(await calls(page, "request_accessibility_permission")).toBe(1);
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(page.locator(".permission-help")).toContainText("restart it");
  await settings.click();
  await expect
    .poll(() => calls(page, "open_accessibility_privacy_settings"))
    .toBe(1);
});

test("refused before: the first click opens the settings", async ({ page }) => {
  await open(page, "access=refused&noperm=1");
  await next(page).click();
  const mic = page.locator(".permission-card").nth(0);
  await mic.getByRole("button", { name: "Open settings" }).click();
  await expect
    .poll(() => calls(page, "open_microphone_privacy_settings"))
    .toBe(1);
  expect(await calls(page, "ask_microphone_access")).toBe(0);
});

test("the suggested model follows the languages, both ways", async ({
  page,
}) => {
  await open(page, "access=allowed&fresh=1");
  const model = page.locator(".setup-summary .sum-row").nth(1);
  const edit = page.locator(".row-action").first();
  const done = page.locator(".sheet-done");
  await expect(model).toContainText("English");
  const english = await model.innerText();

  await edit.click();
  await page.locator(".sheet input").fill("Arabic");
  // The list of languages loads with the sheet.
  await expect(page.locator(".sheet-row").first()).toContainText("Arabic");
  await page.keyboard.press("Enter");
  await done.click();
  await expect(model).toContainText("Arabic");

  // Even once its download began.
  await next(page).click();
  await page.locator(".icon-action").first().click();
  await edit.click();
  await page
    .getByRole("button", { name: /Remove/ })
    .last()
    .click();
  await done.click();
  await expect.poll(() => model.innerText()).toBe(english);
});

test("the last step asks only what matters", async ({ page }) => {
  await open(page, "access=allowed");
  await next(page).click();
  await page.getByRole("button", { name: "Skip" }).click();
  await expect(page.locator(".sum-row")).toHaveCount(3);
  await expect(next(page)).toBeEnabled();
});

test("the logo keeps its colour in any app colour", async ({ page }) => {
  await open(page, "access=allowed");
  await next(page).click();
  await page.evaluate(() =>
    document.documentElement.style.setProperty(
      "--light-color-background-ui",
      "#2255ee",
    ),
  );
  await page.getByRole("button", { name: "Skip" }).click();
  await expect(page.locator(".done-mark")).toHaveCSS(
    "background-color",
    "rgb(255, 106, 26)",
  );
});

test("the note is ready to type into once the model lands on that page", async ({
  page,
}) => {
  // A new computer, whose model is still downloading.
  await page.addInitScript(() => {
    const w = window as unknown as Record<string, unknown> & {
      wanted: string | null;
      land: () => void;
    };
    type Invoke = (cmd: string, args?: unknown, o?: unknown) => unknown;
    let mock: Invoke = () => null;
    let landed = false;
    w.wanted = null;
    w.land = () => {
      landed = true;
      void mock("plugin:event|emit", {
        event: "model-download-complete",
        payload: w.wanted,
      });
    };
    w.__TAURI_INTERNALS__ = Object.defineProperty({}, "invoke", {
      get: () => async (cmd: string, args?: unknown, o?: unknown) => {
        if (cmd === "download_model") {
          w.wanted = (args as { modelId: string }).modelId;
          return new Promise(() => {});
        }
        const answer = await mock(cmd, args, o);
        return cmd === "get_available_models" && landed
          ? (answer as { id: string }[]).map((m) =>
              m.id === w.wanted ? { ...m, is_downloaded: true } : m,
            )
          : answer;
      },
      set: (f: Invoke) => (mock = f),
    });
  });
  await open(page, "fresh=1&access=allowed");
  await next(page).click();
  await expect(page.locator("h1")).toHaveText("Getting dictation ready");
  await page.evaluate(() => (window as unknown as { land: () => void }).land());
  await expect(page.locator("textarea")).toBeFocused();
});

test("Traditional Chinese stays Traditional", async ({ page }) => {
  await open(page, "access=allowed&fresh=1");
  const lang = () => page.evaluate(() => document.documentElement.lang);
  await page.locator(".ui-lang-btn").click();
  await page.locator(".ui-item", { hasText: "繁體中文" }).click();
  await expect.poll(lang).toBe("zh-TW");
  const title = await page.locator("h1").innerText();
  await next(page).click();
  await expect(page.locator("h1")).not.toHaveText(title);
  await expect(page.locator("h1")).toHaveText("正在準備聽寫");
  expect(await lang()).toBe("zh-TW");
  expect(await calls(page, "change_chinese_script_setting")).toBe(1);
});
