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

/** A new computer whose download goes on until `land()`, or stops at `fail()`. */
const slowDownload = (page: Page) =>
  page.addInitScript(() => {
    const w = window as unknown as Record<string, unknown> & {
      wanted: string[];
      land: () => void;
      fail: () => void;
    };
    type Invoke = (cmd: string, args?: unknown, o?: unknown) => unknown;
    let mock: Invoke = () => null;
    let landed = false;
    let stop: (e: unknown) => void = () => {};
    const last = () => w.wanted[w.wanted.length - 1];
    w.wanted = [];
    w.land = () => {
      landed = true;
      void mock("plugin:event|emit", {
        event: "model-download-complete",
        payload: last(),
      });
    };
    w.fail = () => stop("no internet");
    w.__TAURI_INTERNALS__ = Object.defineProperty({}, "invoke", {
      get: () => async (cmd: string, args?: unknown, o?: unknown) => {
        if (cmd === "download_model") {
          w.wanted.push((args as { modelId: string }).modelId);
          return new Promise((_, no) => (stop = no));
        }
        if (cmd === "cancel_download") {
          void mock("plugin:event|emit", {
            event: "model-download-cancelled",
            payload: last(),
          });
          return null;
        }
        const answer = await mock(cmd, args, o);
        return cmd === "get_available_models" && landed
          ? (answer as { id: string }[]).map((m) =>
              m.id === last() ? { ...m, is_downloaded: true } : m,
            )
          : answer;
      },
      set: (f: Invoke) => (mock = f),
    });
  });
const downloads = (page: Page) =>
  page.evaluate(() => (window as unknown as { wanted: string[] }).wanted);
const emit = (page: Page, event: string, payload: unknown) =>
  page.evaluate(
    ([event, payload]) =>
      (
        window as unknown as {
          __TAURI_INTERNALS__: { invoke: (c: string, a: unknown) => unknown };
        }
      ).__TAURI_INTERNALS__.invoke("plugin:event|emit", { event, payload }),
    [event, payload] as const,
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
  await slowDownload(page);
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

test("a paused download starts again", async ({ page }) => {
  await slowDownload(page);
  await open(page, "fresh=1&access=allowed");
  await next(page).click();
  await page.getByRole("button", { name: "Pause" }).click();
  await expect(page.locator("h1")).toHaveText("Download paused");
  expect(await downloads(page)).toHaveLength(1);
  await page.locator(".icon-action").first().click();
  await next(page).click();
  await expect(page.locator("h1")).toHaveText("Getting dictation ready");
  expect(await downloads(page)).toHaveLength(2);
});

test("a permission's restart carries the download on", async ({ page }) => {
  await slowDownload(page);
  await open(page, "fresh=1&noperm=1");
  await next(page).click();
  await expect.poll(() => downloads(page)).toHaveLength(1);
  // As when macOS asks to quit Kalima and open it again.
  await page.evaluate(() => {
    const key = "kalima.onboarding";
    const saved = JSON.parse(localStorage.getItem(key)!);
    localStorage.setItem(key, JSON.stringify({ ...saved, resume: true }));
  });
  await page.reload();
  await expect(page.locator(".permission-card").first()).toBeVisible();
  await expect.poll(() => downloads(page)).toHaveLength(1);
  await expect(page.getByRole("button", { name: "Retry" })).toHaveCount(0);
});

test("nobody waits for the download, and the last page tells the truth", async ({
  page,
}) => {
  await slowDownload(page);
  await open(page, "fresh=1&access=allowed");
  await next(page).click();
  await expect(page.getByRole("button", { name: "Skip" })).toHaveCount(0);
  await next(page).click();
  const title = page.locator(".finish-step h1");
  await expect(title).toHaveText("Getting dictation ready");
  await expect(next(page)).toBeEnabled();
  // It stops: said, and still no locked door.
  await page.evaluate(() => (window as unknown as { fail: () => void }).fail());
  await expect(title).toHaveText("Download interrupted");
  await expect(next(page)).toBeEnabled();
  await page.locator("footer").getByRole("button", { name: "Retry" }).click();
  await expect(title).toHaveText("Getting dictation ready");
  await page.evaluate(() => (window as unknown as { land: () => void }).land());
  await expect(title).toHaveText("You’re set.");
});

test("only models that suit the languages are offered", async ({ page }) => {
  await open(page, "access=allowed&fresh=1");
  const model = page.locator(".setup-summary .sum-row").nth(1);
  const suggested = await model.innerText();
  await page.locator(".row-action").nth(1).click();
  await expect(page.locator(".plan")).toHaveCount(2);
  await expect(page.locator(".sheet")).not.toContainText("MedASR");
  await page.locator(".sheet-done").click();
  // One no model hears leaves English its choice, and is named.
  await page.locator(".row-action").first().click();
  await page.locator(".sheet input").fill("Kurdish");
  await expect(page.locator(".sheet-row").first()).toContainText("Kurdish");
  await page.keyboard.press("Enter");
  await page.locator(".sheet-done").click();
  await expect(page.locator(".sum-note")).toContainText("Kurdish");
  await expect(page.locator(".sum-note")).toContainText("no model hears");
  expect((await model.innerText()).split("\n")[1]).toBe(
    suggested.split("\n")[1],
  );
  await expect(next(page)).toBeEnabled();
});

test("Try it says what to hold, and the key can change", async ({ page }) => {
  await open(page, "access=allowed");
  await next(page).click();
  const how = page.locator(".practice-how");
  await expect(how).toContainText("Hold");
  await expect(how.locator("kbd")).toBeVisible();
  const before = await how.locator("kbd").innerText();
  await how.getByRole("button", { name: "Change" }).click();
  await expect(how).toContainText("Press the new keys");
  await expect(page.locator(".practice-hold")).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(how.locator("kbd")).toHaveText(before);
  await expect(page.locator("textarea")).toBeFocused();
  expect(await calls(page, "change_binding")).toBe(0);
});

test("nothing is called inserted until it was", async ({ page }) => {
  await open(page, "access=allowed");
  await next(page).click();
  const said = page.locator(".practice-feedback");
  await page.locator("textarea").evaluate((el) => el.blur());
  await emit(page, "recording-state-event", { phase: "started" });
  await expect(said).toContainText("Listening");
  await emit(page, "recording-state-event", { phase: "stopped" });
  await emit(page, "history-update-payload", {
    action: "added",
    entry: { transcription_text: "Hello there.", language: "en" },
  });
  await emit(page, "transcription-complete-event", {
    outcome: "transcribed",
    audio_seconds: 2,
    wait_seconds: 0.3,
  });
  await expect(said).toContainText("nothing landed");
  await page.locator("textarea").focus();
  await expect(said).not.toContainText("nothing landed");
  await expect(said).not.toContainText("Inserted");
});

test("the voice stays here, said where it matters", async ({ page }) => {
  await open(page, "access=not_asked&noperm=1");
  await next(page).click();
  const rows = page.locator(".permission-card");
  await expect(rows.nth(0)).toContainText("never uploaded");
  // The optional one never outshines Continue.
  await expect(rows.nth(2).locator(".btn")).not.toHaveClass(/primary/);
});

test("the computer's sound alone gets no page", async ({ page }) => {
  await page.addInitScript(() => {
    let mock: (c: string, a?: unknown, o?: unknown) => unknown = () => null;
    (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ =
      Object.defineProperty({}, "invoke", {
        get: () => (c: string, a?: unknown, o?: unknown) =>
          c === "computer_sound_access"
            ? Promise.resolve("not_asked")
            : mock(c, a, o),
        set: (f: typeof mock) => (mock = f),
      });
  });
  await open(page, "access=allowed");
  await next(page).click();
  await expect(page.locator("h1")).toHaveText("Try it");
});

test("elsewhere, no switch that can't be turned on", async ({ page }) => {
  await page.addInitScript(() => {
    let os: Record<string, unknown> = {};
    Object.defineProperty(window, "__TAURI_OS_PLUGIN_INTERNALS__", {
      get: () => os,
      set: (o) =>
        (os = {
          ...o,
          platform: "windows",
          os_type: "windows",
          family: "windows",
        }),
    });
  });
  await open(page, "access=allowed&tidyoff=1");
  await next(page).click();
  await page.getByRole("button", { name: "Skip" }).click();
  await expect(page.locator(".sum-row")).toHaveCount(2);
});

for (const [width, height] of [
  [654, 563],
  [480, 413],
  [1093, 540],
])
  test(`setup fits ${width} by ${height}`, async ({ page }) => {
    await open(page, "access=allowed&lang=de");
    await page.setViewportSize({ width, height });
    for (let i = 0; i < 3; i++) {
      await expect(next(page)).toBeInViewport({ ratio: 1 });
      const wide = await page.evaluate(
        () => document.documentElement.scrollWidth > window.innerWidth,
      );
      expect(wide).toBe(false);
      if (i === 0) await next(page).click();
      if (i === 1) await page.locator(".chrome-end button").click();
    }
  });

test("the model still downloading stays the one setup chose", async ({
  page,
}) => {
  await slowDownload(page);
  await open(page, "fresh=1&access=allowed");
  await next(page).click();
  await next(page).click();
  await next(page).click();
  // Home would otherwise offer another model for the same language.
  await expect.poll(() => calls(page, "complete_onboarding")).toBe(1);
  expect(await calls(page, "set_language_model")).toBe(1);
  expect(await downloads(page)).toHaveLength(1);
});
