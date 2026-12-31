import { test, expect, type Page } from "@playwright/test";
import { needsHarness } from "./harness";

type Fake = Window & {
  opened: string[];
  updates: string[];
  busy: boolean;
  /** Something starts while the update downloads. */
  busyAfterDownload: boolean;
};

/** Settings on the harness, with an update; unless told, its download fails. */
const openWith = async (
  page: Page,
  installMode: unknown,
  { downloads = false } = {},
) => {
  await page.setViewportSize({ width: 1000, height: 760 });
  needsHarness();
  await page.goto("/harness/index.html?lang=en");
  await page.locator("button.navbtn", { hasText: "Settings" }).click();
  await page.evaluate(async () => {
    const store = "/src/stores/settingsStore.ts";
    const { useSettingsStore } = await import(store);
    useSettingsStore.setState({ updateChecksLocked: false });
  });
  await page.evaluate(
    ([mode, downloads]) => {
      const w = window as unknown as Fake & {
        __TAURI_INTERNALS__: {
          invoke: (
            cmd: string,
            args?: unknown,
            o?: unknown,
          ) => Promise<unknown>;
        };
      };
      w.opened = [];
      w.updates = [];
      const { invoke } = w.__TAURI_INTERNALS__;
      w.__TAURI_INTERNALS__.invoke = async (cmd, args, options) => {
        if (cmd === "plugin:updater|check")
          return { rid: 1, version: "9.9.9", currentVersion: "0.4.0" };
        if (cmd === "update_must_wait") return !!w.busy;
        if (cmd === "plugin:updater|download") {
          if (!downloads)
            throw "Download request failed with status: 404 Not Found";
          w.updates.push("download");
          w.busy ||= w.busyAfterDownload;
          return 2;
        }
        if (cmd === "plugin:updater|install")
          return void w.updates.push("install");
        if (cmd === "plugin:process|restart")
          return void w.updates.push("restart");
        if (cmd === "get_update_install_mode") return mode;
        if (cmd === "plugin:opener|open_url")
          return void w.opened.push((args as { url: string }).url);
        return invoke(cmd, args, options);
      };
    },
    [installMode, downloads] as const,
  );
  await page
    .getByRole("textbox", { name: "Search settings" })
    .first()
    .fill("update");
  await page.getByRole("button", { name: "Check now" }).click();
};
const install = (page: Page) =>
  page.locator("main").getByRole("button", { name: "Install update" });
const updates = (page: Page) =>
  page.evaluate(() => (window as unknown as Fake).updates);
const setBusy = (page: Page, now: boolean, afterDownload = false) =>
  page.evaluate(
    ([now, after]) => {
      const w = window as unknown as Fake;
      w.busy = now;
      w.busyAfterDownload = after;
    },
    [now, afterDownload] as const,
  );

test("a failed install says so, and offers the download page", async ({
  page,
}) => {
  await openWith(page, "self_update");
  await install(page).click();
  const notice = page.locator("[data-notices]");
  await expect(notice).toContainText("Couldn't install the update.");
  await expect(notice).toContainText("404");
  await expect(page.locator("main")).toContainText(
    "Couldn't install the update.",
  );
  await expect(page.locator("body")).not.toContainText("Couldn't check");

  await notice.getByRole("button", { name: "Open download page" }).click();
  await expect(notice).toHaveCount(0);
  expect(
    await page.evaluate(
      () => (window as unknown as { opened: string[] }).opened,
    ),
  ).toEqual(["https://github.com/yeegz/kalima/releases/latest"]);
  // It can be tried again.
  await expect(
    page.getByRole("button", { name: "Install update" }),
  ).toBeEnabled();
});

test("a copy something else installed offers the download page instead", async ({
  page,
}) => {
  await openWith(page, { package_manager: { manager: "apt" } });
  const main = page.locator("main");
  await expect(main).toContainText("This copy of Kalima can't update itself.");
  await expect(install(page)).toHaveCount(0);
  await main.getByRole("button", { name: "Open download page" }).click();
  await expect
    .poll(() => page.evaluate(() => (window as unknown as Fake).opened))
    .toEqual(["https://github.com/yeegz/kalima/releases/latest"]);
  expect(await updates(page)).toEqual([]);
});

const BUSY = "Finish your recording, transcription or script first";

test("an update never cuts off what is running", async ({ page }) => {
  await openWith(page, "self_update", { downloads: true });
  await setBusy(page, true);
  await install(page).click();
  const notice = page.locator("[data-notices]");
  await expect(notice).toContainText(BUSY);
  expect(await updates(page)).toEqual([]);

  // Something that begins during the download is asked about too, and what
  // was downloaded is kept for the next try.
  await setBusy(page, false, true);
  await notice.getByRole("button", { name: "Install update" }).click();
  await expect.poll(() => updates(page)).toEqual(["download"]);
  await expect(notice).toContainText(BUSY);
  await expect(install(page)).toBeEnabled();

  await setBusy(page, false);
  await install(page).click();
  await expect
    .poll(() => updates(page))
    .toEqual(["download", "install", "restart"]);
});
