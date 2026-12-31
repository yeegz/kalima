import { test, expect, type Page } from "@playwright/test";
import { needsHarness } from "./harness";

/** The main window on the harness (made-up app answers; harness/main.ts). */
type Call = { cmd: string; args: Record<string, unknown> };
type Fake = Window & {
  calls: Call[];
  answers: Record<string, unknown>;
  emit: (event: string, payload?: unknown) => Promise<unknown>;
};

const open = async (
  page: Page,
  {
    query = "lang=en",
    os = "macos",
    width = 1000,
    answers = {},
  }: {
    query?: string;
    os?: "macos" | "windows";
    width?: number;
    /** What these commands answer instead. */
    answers?: Record<string, unknown>;
  } = {},
) => {
  await page.setViewportSize({ width, height: 760 });
  await page.addInitScript(
    ({ os, answers }) => {
      const w = window as unknown as Fake & Record<string, unknown>;
      type Invoke = (cmd: string, args?: unknown, o?: unknown) => unknown;
      let mock: Invoke = () => null;
      let info = {};
      w.calls = [];
      w.answers = answers;
      w.emit = async (event, payload) =>
        mock("plugin:event|emit", { event, payload });
      Object.defineProperty(w, "__TAURI_OS_PLUGIN_INTERNALS__", {
        get: () => info,
        set: (v) => (info = { ...v, platform: os, os_type: os }),
      });
      w.__TAURI_INTERNALS__ = Object.defineProperty({}, "invoke", {
        get: () => async (cmd: string, args?: unknown, o?: unknown) => {
          w.calls.push({ cmd, args: args as Call["args"] });
          return cmd in w.answers ? w.answers[cmd] : mock(cmd, args, o);
        },
        set: (f: Invoke) => (mock = f),
      });
    },
    { os, answers },
  );
  needsHarness();
  await page.goto(`/harness/index.html?${query}`);
  await expect(page.locator("button.navbtn").first()).toBeVisible();
};
const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) =>
      (window as unknown as Fake).calls
        .filter((x) => x.cmd === c)
        .map((x) => x.args),
    cmd,
  );
const emit = (page: Page, event: string, payload?: unknown) =>
  page.evaluate(([e, p]) => (window as unknown as Fake).emit(e as string, p), [
    event,
    payload,
  ] as const);
const settings = async (page: Page, group?: string) => {
  await page.locator("button.navbtn", { hasText: "Settings" }).click();
  if (group)
    await page.getByRole("button", { name: group, exact: true }).click();
};
/** The Return that accepts a word in a Japanese input method. */
const acceptWord = async (page: Page, text: string) => {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.insertText", { text });
  await cdp.send("Input.dispatchKeyEvent", {
    type: "rawKeyDown",
    key: "Enter",
    code: "Enter",
    windowsVirtualKeyCode: 229,
  });
};

test("on Windows the tray switch hides the tray icon, not the window", async ({
  page,
}) => {
  await open(page, { os: "windows" });
  await settings(page, "App");
  await page.getByRole("switch", { name: "Show in the system tray" }).click();
  await expect
    .poll(() => calls(page, "change_show_tray_icon_setting"))
    .toHaveLength(1);
  expect(await calls(page, "change_start_hidden_setting")).toEqual([]);
  await expect(page.locator("main")).not.toContainText("menu bar");
});

test("a graphics card is picked by its whole id", async ({ page }) => {
  const id = '["vulkan","id","0000:02:00.0"]';
  await open(page, {
    os: "windows",
    answers: {
      get_available_accelerators: {
        transcribe: ["auto", "gpu", "cpu"],
        gpu_devices: [
          { id: '["vulkan","id","0000:01:00.0"]', name: "A", total_vram_mb: 1 },
          { id, name: "B", total_vram_mb: 1 },
        ],
      },
    },
  });
  await settings(page, "Advanced");
  const card = page.getByRole("combobox", { name: /hardware|acceleration/i });
  await card.selectOption({ label: "B" });
  await expect
    .poll(() => calls(page, "change_transcribe_gpu_device"))
    .toEqual([{ device: id }]);
  await expect(card).toHaveValue(`gpu:${id}`);
});

test("keys another shortcut has are refused by its name", async ({ page }) => {
  await open(page, {
    answers: {
      change_binding: {
        success: false,
        binding: null,
        error: "in-use:transcribe",
      },
    },
  });
  await settings(page);
  const row = page.locator('[data-row="swap"]');
  const before = await row.innerText();
  await row.getByRole("button", { name: "Change" }).click();
  await expect(row.locator(".recbox")).toBeVisible();
  const keys = "option_left+space";
  await emit(page, "handy-keys-event", {
    modifiers: ["option"],
    key: "space",
    is_key_down: true,
    hotkey_string: keys,
  });
  await emit(page, "handy-keys-event", {
    modifiers: ["option"],
    key: "space",
    is_key_down: false,
    hotkey_string: keys,
  });
  await expect(page.locator("[data-notices]")).toContainText(
    "“Hold to talk” already uses these keys",
  );
  await expect.poll(() => row.innerText()).toBe(before);
});

test("keys pressed for a new shortcut don't change the page", async ({
  page,
}) => {
  await open(page);
  await settings(page);
  const row = page.locator('[data-row="swap"]');
  await row.getByRole("button", { name: "Change" }).click();
  await expect(row.locator(".recbox")).toBeVisible();
  await page.keyboard.press("Control+4");
  await page.keyboard.press("Control+,");
  await expect(row.locator(".recbox")).toBeVisible();
  // Once it's over they lead somewhere again.
  await row.getByRole("button", { name: "Cancel" }).click();
  await page.keyboard.press("Control+4");
  await expect(row).toHaveCount(0);
});

test("the Return that accepts a word doesn't save the field", async ({
  page,
}) => {
  await open(page);
  await page.locator("button.navbtn", { hasText: "Dictionary" }).click();
  await page.locator(".k-dict-actions .btn.primary").click();
  await expect(page.locator(".k-dict-edit input").first()).toBeFocused();
  await acceptWord(page, "カリマ");
  await expect(page.locator(".k-dict-edit input").first()).toHaveValue(
    "カリマ",
  );
  expect(await calls(page, "set_dictionary_words")).toEqual([]);
});

test("a paused download can be thrown away", async ({ page }) => {
  await open(page);
  const models = (await page.evaluate(() =>
    (
      window as unknown as {
        __TAURI_INTERNALS__: {
          invoke: (c: string) => Promise<Record<string, unknown>[]>;
        };
      }
    ).__TAURI_INTERNALS__.invoke("get_available_models"),
  )) as { is_downloaded: boolean }[];
  const at = models.findIndex((m) => !m.is_downloaded);
  await open(page, {
    answers: {
      get_available_models: models.map((m, i) =>
        i === at ? { ...m, partial_size: 600_000_000 } : m,
      ),
    },
  });
  await page.locator("button.navbtn", { hasText: "Models" }).click();
  await page
    .locator(".models-row", { hasText: /paused/i })
    .locator("button")
    .first()
    .click();
  await page.locator(".model-remove").getByRole("button").click();
  await page.locator(".model-remove-confirm .btn.danger").click();
  await expect.poll(() => calls(page, "delete_model")).toHaveLength(1);
});

for (const lang of ["ru", "bg", "uk"])
  test(`long choices stay inside their card (${lang})`, async ({ page }) => {
    await open(page, { query: `lang=${lang}`, width: 760 });
    await page.locator(".side-foot button").click();
    await page.locator("nav button").nth(4).click();
    const choices = page.locator('[data-row="above"] .set-tabs');
    await expect(choices).toBeVisible();
    const over = await choices.evaluate((el) => {
      const card = el.closest(".card")!.getBoundingClientRect();
      const bar = el.getBoundingClientRect();
      return [...el.querySelectorAll("button")].filter((b) => {
        const r = b.getBoundingClientRect();
        return (
          r.right > card.right ||
          r.bottom > bar.bottom ||
          b.scrollWidth > b.clientWidth ||
          b.scrollHeight > b.clientHeight
        );
      }).length;
    });
    expect(over).toBe(0);
  });

test("unsaved words survive the menu bar", async ({ page }) => {
  await open(page);
  await page.locator("button.navbtn", { hasText: "Dictionary" }).click();
  await page.locator(".k-dict-actions .btn.primary").click();
  const field = page.locator(".k-dict-edit input").first();
  await field.fill("cal eema");
  await emit(page, "open-settings");
  await emit(page, "record-session", "meeting");
  // The recording starts all the same.
  await expect.poll(() => calls(page, "start_session")).toHaveLength(1);
  await expect(field).toHaveValue("cal eema");
});

test("an empty recording says so, also with another microphone", async ({
  page,
}) => {
  await open(page);
  await page.evaluate(async () => {
    const w = window as unknown as Fake;
    const path = "/src/bindings.ts";
    const { commands } = await import(path);
    const [first] = (await commands.listSessions()).data;
    const full = (await commands.getSession(first.id)).data;
    w.answers.get_session = {
      ...full,
      segments: [],
      notes: null,
      warning: "other_microphone",
    };
  });
  await page.locator("button.navbtn", { hasText: "Lectures" }).click();
  await page.getByRole("button", { name: /^Cellular respiration/ }).click();
  const main = page.locator("main");
  await expect(main).toContainText("The microphone you chose wasn't found");
  await expect(main).toContainText("Nothing was heard in this session.");
});

test("Traditional menus stay when the languages change", async ({ page }) => {
  await open(page, { query: "lang=zh-TW" });
  const menus = (spoken: string[], script: string) =>
    page.evaluate(
      async ([spoken, script]) => {
        const path = "/src/stores/settingsStore.ts";
        const { useSettingsStore } = await import(path);
        const { updateSetting } = useSettingsStore.getState();
        await updateSetting("chinese_script", script);
        await updateSetting("spoken_languages", spoken);
        return useSettingsStore.getState().settings.app_language;
      },
      [spoken, script] as const,
    );
  expect(await menus(["zh", "en"], "simplified")).toBe("zh-TW");
  expect(await menus(["en"], "simplified")).toBe("en");
  expect(await menus(["zh"], "simplified")).toBe("zh");
  expect(await menus(["en", "zh"], "traditional_hk")).toBe("en");
  expect(await menus(["zh"], "traditional_hk")).toBe("zh-TW");
});
