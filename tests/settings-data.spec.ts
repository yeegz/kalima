import { test, expect, type Page } from "@playwright/test";
import { needsHarness } from "./harness";

const open = async (page: Page) => {
  await page.setViewportSize({ width: 1000, height: 760 });
  needsHarness();
  await page.goto("/harness/index.html?lang=en");
  await page.locator("button.navbtn", { hasText: "Settings" }).click();
};

test("damaged settings are said as the window opens, with the old file", async ({
  page,
}) => {
  await open(page);
  const kept = "/data/settings_store.damaged-1.json";
  await page.evaluate(async (kept) => {
    const w = window as unknown as {
      __TAURI_INTERNALS__: {
        invoke: (cmd: string, args?: unknown, o?: unknown) => Promise<unknown>;
      };
    };
    const { invoke } = w.__TAURI_INTERNALS__;
    // Raised before there was a window to hear of it.
    w.__TAURI_INTERNALS__.invoke = async (cmd, args, options) =>
      cmd === "get_active_notices"
        ? [
            {
              code: "SettingsLost",
              level: "error",
              source: "settings",
              detail: kept,
            },
          ]
        : invoke(cmd, args, options);
    const store = "/src/stores/noticeStore.ts";
    const { useNoticeStore } = await import(store);
    useNoticeStore.setState({ initialized: false });
    await useNoticeStore.getState().initialize();
  }, kept);
  const notice = page.locator("[data-notices]");
  await expect(notice).toContainText("Your settings were damaged");
  await expect(notice).toContainText(kept);
});

test("a cloud model asked for through Ollama counts as leaving the computer", async ({
  page,
}) => {
  await open(page);
  const choose = (model: string) =>
    page.evaluate(async (model) => {
      const store = "/src/stores/settingsStore.ts";
      const { useSettingsStore } = await import(store);
      const { settings } = useSettingsStore.getState();
      useSettingsStore.setState({
        settings: {
          ...settings,
          post_process_provider_id: "custom",
          post_process_providers: settings.post_process_providers.map(
            (p: { id: string }) =>
              p.id === "custom"
                ? { ...p, base_url: "http://localhost:11434/v1" }
                : p,
          ),
          post_process_models: {
            ...settings.post_process_models,
            custom: model,
          },
        },
      });
    }, model);
  await page
    .getByRole("textbox", { name: "Search settings" })
    .first()
    .fill("leaves");
  const main = page.locator("main");
  await choose("qwen2.5:3b");
  await expect(main).not.toContainText("Text to");
  await choose("gpt-oss:120b-cloud");
  await expect(main).toContainText("Text to Ollama");
});
