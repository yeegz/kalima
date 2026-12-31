import { expect, test, type Page } from "@playwright/test";

// The dictation pill's own page, with only what Rust answers made up: the pill
// grows from a notch of 185 by 32, or from the top of a screen without one.
const fixture = (place: object, settings: object) => `
  import { mockIPC, mockWindows } from "/node_modules/@tauri-apps/api/mocks.js";
  import { emit } from "/node_modules/@tauri-apps/api/event.js";
  window.__TAURI_OS_PLUGIN_INTERNALS__ = {
    os_type: "macos", platform: "macos", locale: "en-US",
  };
  mockWindows("recording_overlay");
  window.sizes = [];
  window.clicks = 0;
  mockIPC((cmd, args) => {
    if (cmd === "get_app_settings") return {
      app_language: "en", overlay_position: "notch", overlay_style: "live",
      bindings: {}, ...${JSON.stringify(settings)}, ...window.changed
    };
    if (cmd === "overlay_place") return window.place ?? ${JSON.stringify(place)};
    if (cmd === "resize_recording_overlay") window.sizes.push(args);
    if (cmd === "toggle_dictation_from_bar") window.clicks++;
    if (cmd === "plugin:os|os_type") return "macos";
    return null;
  }, { shouldMockEvents: true });
  window.say = emit;
  await import("/src/overlay/main.tsx");
  window.ready = true;
`;

const NOTCH = { position: "notch", notch: [185, 32], drawn: false };
const DRAWN = { position: "notch", notch: [184, 30], drawn: true };

const open = async (page: Page, place: object, settings: object = {}) => {
  await page.setViewportSize({ width: 460, height: 400 });
  await page.route("**/src/overlay/index.html", async (route) => {
    const response = await route.fetch();
    const body = (await response.text()).replace(
      /src="(\/src\/overlay|\.)\/main\.tsx[^"]*"><\/script>/,
      () => `>${fixture(place, settings)}</script>`,
    );
    await route.fulfill({ response, body });
  });
  await page.goto("/src/overlay/index.html");
  await page.waitForFunction(() => (window as any).ready);
  // Its listeners are put up one after another.
  await page.waitForTimeout(300);
};
const say = (page: Page, event: string, payload: unknown = null) =>
  page.evaluate(([e, p]) => (window as any).say(e, p), [event, payload]);
const box = (page: Page) =>
  page.evaluate(() => {
    const el = document.querySelector<HTMLElement>(".nt")!;
    const { left, top, width, height } = el.getBoundingClientRect();
    return {
      mode: el.dataset.mode,
      middle: left + width / 2,
      top,
      width,
      height,
    };
  });

test("the pill grows out of the notch, and goes back to its exact size", async ({
  page,
}) => {
  await open(page, NOTCH);
  await say(page, "show-overlay", "recording");
  await expect.poll(async () => (await box(page)).mode).toBe("open");
  await page.waitForTimeout(700);
  const grown = await box(page);
  expect(grown.top).toBe(0);
  expect(grown.middle).toBeCloseTo(230, 0);
  // The notch, room beside it for the app and the voice, and a line under it.
  expect(grown.width).toBeCloseTo(185 + 2 * 48, 0);
  expect(grown.height).toBeGreaterThan(32 + 20);
  // Neither the app nor the voice is behind the notch.
  const hidden = await page.evaluate(() => {
    const parts = document.querySelectorAll(".nt-ear svg, .kalima-bar-tick");
    return [...parts].filter((p) => {
      const b = p.getBoundingClientRect();
      return b.width > 0 && b.right > 230 - 92.5 && b.left < 230 + 92.5;
    }).length;
  });
  expect(hidden).toBe(0);
  await say(page, "hide-overlay");
  await page.waitForTimeout(300);
  expect(await box(page)).toMatchObject({
    mode: "folded",
    width: 185,
    height: 32,
  });
});

test("without a notch the tab is gone altogether after a take", async ({
  page,
}) => {
  await open(page, DRAWN);
  await say(page, "show-overlay", "recording");
  await expect.poll(async () => (await box(page)).height).toBeGreaterThan(50);
  await say(page, "hide-overlay");
  await page.waitForTimeout(400);
  expect((await box(page)).height).toBe(0);
  await expect(page.locator(".kp-stage")).toHaveCSS("opacity", "0");
});

test("the notch is as tall as what is in it, and its window with it", async ({
  page,
}) => {
  await open(page, NOTCH);
  await say(page, "overlay-styles", [
    "kalima_personal_formal",
    "kalima_personal_casual",
  ]);
  await say(page, "overlay-style", "kalima_personal_casual");
  await say(page, "show-overlay", "streaming");
  await say(page, "recording-ready");
  await page.waitForTimeout(600);
  const line = await box(page);
  await say(page, "stream-text-event", {
    committed: "So the main thing this week is getting the beta out to people",
    tentative: "and then we see",
  });
  await page.waitForTimeout(700);
  const words = await box(page);
  expect(words.height).toBeGreaterThan(line.height + 30);
  await say(page, "overlay-style-menu");
  await page.waitForTimeout(700);
  const menu = await box(page);
  expect(menu.height).toBeGreaterThan(words.height + 90);
  const room = await page.evaluate(() => (window as any).sizes.at(-1).height);
  expect(room).toBeGreaterThan(menu.height + 20);
  // Every part lies inside the shape.
  for (const part of [".kp-card", ".kp-menu", ".kp-chips-slot"]) {
    const b = (await page.locator(part).boundingBox())!;
    expect(b.y + b.height).toBeLessThanOrEqual(menu.height + 0.5);
  }
});

test("kept on screen, the notch opens when pointed at and a click talks once", async ({
  page,
}) => {
  await open(page, NOTCH, {
    overlay_keep_on_screen: true,
    bindings: { transcribe: { current_binding: "fn" } },
  });
  await say(page, "overlay-rest");
  await expect.poll(async () => (await box(page)).mode).toBe("rest");
  await page.waitForTimeout(300);
  expect((await box(page)).height).toBe(39);
  await page.mouse.move(230, 36);
  await expect.poll(async () => (await box(page)).mode).toBe("open");
  await expect(page.getByRole("status")).toContainText("click to talk");
  await expect.poll(async () => (await box(page)).height).toBeGreaterThan(50);
  await page.mouse.click(230, 40);
  const clicks = () => page.evaluate(() => (window as any).clicks);
  await expect.poll(clicks).toBe(1);
  await page.waitForTimeout(150);
  expect(await clicks()).toBe(1);
});

test("movement off cuts, and the bar still follows the voice", async ({
  page,
}) => {
  await open(page, NOTCH, { bar_motion: "off" });
  await say(page, "show-overlay", "recording");
  await expect.poll(async () => (await box(page)).mode).toBe("open");
  const now = await box(page);
  await page.waitForTimeout(500);
  expect((await box(page)).width).toBe(now.width);
  await say(page, "recording-ready");
  const tall = () =>
    page.evaluate(() =>
      Math.max(
        ...[...document.querySelectorAll(".kalima-bar-tick")].map((b) =>
          parseFloat((b as HTMLElement).style.height),
        ),
      ),
    );
  for (let i = 0; i < 12; i++) {
    await say(page, "mic-level", Array(16).fill(0.6));
    await page.waitForTimeout(30);
  }
  expect(await tall()).toBeGreaterThan(8);
});

test("the colours picked for the bar reach the notch, and stay readable", async ({
  page,
}) => {
  await open(page, NOTCH, { bar_mark: "#101010", bar_weight: "bold" });
  await say(page, "show-overlay", "recording");
  await expect.poll(async () => (await box(page)).mode).toBe("open");
  const look = await page
    .locator(".kalima-bar-tick")
    .first()
    .evaluate((el) => {
      const c = getComputedStyle(el);
      return { colour: c.backgroundColor, width: c.width };
    });
  expect(parseFloat(look.width)).toBeCloseTo(5, 0);
  // Near-black lines would be lost on black: a lighter shade is used.
  const [r] = look.colour.match(/\d+/g)!.map(Number);
  expect(r).toBeGreaterThan(80);
  await expect(page.locator(".nt")).toHaveCSS(
    "background-color",
    "rgb(0, 0, 0)",
  );
});

test("the very first time, it grows from the notch and never cuts in", async ({
  page,
}) => {
  await open(page, NOTCH);
  await page.evaluate(() => {
    const w = window as any;
    w.widths = [];
    const step = () => {
      const el = document.querySelector<HTMLElement>(".nt");
      if (el) w.widths.push(el.getBoundingClientRect().width);
      if (w.widths.length < 40) requestAnimationFrame(step);
    };
    step();
  });
  await say(page, "show-overlay", "recording");
  await page.waitForFunction(() => (window as any).widths.length >= 40);
  const widths: number[] = await page.evaluate(() => (window as any).widths);
  expect(widths[0]).toBeLessThan(215);
  expect(widths.filter((w) => w > 190 && w < 270).length).toBeGreaterThan(1);
  expect(widths.at(-1)).toBeCloseTo(281, 0);
});

test("one row says it all, once the style has been named", async ({ page }) => {
  await open(page, NOTCH);
  await say(page, "overlay-style", "kalima_personal_casual");
  await say(page, "show-overlay", "recording");
  await expect.poll(async () => (await box(page)).height).toBe(62);
  // The style goes again: the row is as tall as the notch, no more.
  await expect.poll(async () => (await box(page)).height).toBe(32);
  await say(page, "hide-overlay");
  await page.waitForTimeout(400);
  await say(page, "show-overlay", "recording");
  await page.waitForTimeout(500);
  expect(await box(page)).toMatchObject({ mode: "open", height: 32 });
  // Pointed at, it is there to be changed.
  await page.mouse.move(230, 10);
  await expect.poll(async () => (await box(page)).height).toBe(62);
  await page.getByRole("button", { name: "Writing style" }).click();
  await expect(page.getByRole("menu")).toBeVisible();
});

test("the bars are in their place at every size, and the width can be picked", async ({
  page,
}) => {
  for (const [scale, side] of [
    [70, 40],
    [100, 48],
    [140, 120],
  ]) {
    await page.unrouteAll();
    await open(page, NOTCH, { bar_scale: scale, bar_side: side });
    await say(page, "show-overlay", "recording");
    // The style has been named, and the row is alone.
    await expect.poll(async () => (await box(page)).height).toBeGreaterThan(50);
    await expect.poll(async () => (await box(page)).height).toBe(32);
    await page.waitForTimeout(400);
    const at = await page.evaluate(() => {
      const shape = document.querySelector(".nt")!.getBoundingClientRect();
      const bars = [...document.querySelectorAll(".kalima-bar-tick")].map((b) =>
        b.getBoundingClientRect(),
      );
      return {
        width: shape.width,
        count: bars.length,
        before: Math.min(...bars.map((b) => b.left)) - (230 + 92.5),
        after: shape.right - Math.max(...bars.map((b) => b.right)),
      };
    });
    const ear = Math.max(side, Math.max(40, (40 * scale) / 100));
    expect(at.width).toBeCloseTo(185 + 2 * ear, 0);
    expect(at.count).toBe(6);
    expect(at.before).toBeGreaterThan(5);
    expect(at.after).toBeGreaterThan(5);
  }
});

test("the bars take the app's colours, unless a colour was picked", async ({
  page,
}) => {
  const colour = () =>
    page
      .locator(".kalima-bar-tick")
      .first()
      .evaluate((el) =>
        getComputedStyle(el).backgroundColor.match(/\d+/g)!.map(Number),
      );
  const icon = () =>
    page.evaluate(async () => {
      const c = document.createElement("canvas");
      c.width = c.height = 32;
      const g = c.getContext("2d")!;
      g.fillStyle = "#1fae4b";
      g.fillRect(0, 0, 32, 32);
      const blob: Blob = await new Promise((r) => c.toBlob((b) => r(b!)));
      return [...new Uint8Array(await blob.arrayBuffer())];
    });
  await open(page, NOTCH);
  await say(page, "overlay-destination", {
    name: "Messages",
    icon_png: await icon(),
  });
  await say(page, "show-overlay", "recording");
  await expect
    .poll(async () => {
      const [r, g, b] = await colour();
      return g > r + 60 && g > b + 60;
    })
    .toBe(true);
  // An app without an icon: white again, not the last app's.
  await say(page, "overlay-destination", { name: "Tool", icon_png: null });
  await expect.poll(colour).toEqual([255, 255, 255]);

  await page.unrouteAll();
  await open(page, NOTCH, { bar_mark: "#ffffff" });
  await say(page, "overlay-destination", {
    name: "Messages",
    icon_png: await icon(),
  });
  await say(page, "show-overlay", "recording");
  await page.waitForTimeout(500);
  expect(await colour()).toEqual([255, 255, 255]);
});

test("while the script reader has the notch, the same take goes on as the bar", async ({
  page,
}) => {
  await open(page, NOTCH);
  await say(page, "show-overlay", "recording");
  await expect(page.locator(".nt")).toHaveCount(1);
  await page.evaluate(() => {
    (window as any).place = { position: "bottom", notch: null, drawn: false };
  });
  await say(page, "overlay-place");
  // One or the other, never both.
  await expect(page.locator(".nt")).toHaveCount(0);
  await expect(page.locator(".kp-stage.bottom.show")).toHaveCount(1);
  await expect(page.locator(".kalima-bar")).toHaveCount(1);
  await expect(page.locator(".kalima-bar-tick")).toHaveCount(10);
  await expect(page.locator(".kalima-bar")).toHaveCSS("opacity", "1");
});

test("a change in Settings shows on the bar at once", async ({ page }) => {
  await open(page, NOTCH);
  await say(page, "show-overlay", "recording");
  await expect.poll(async () => (await box(page)).mode).toBe("open");
  const look = () =>
    page.evaluate(() => {
      const root = getComputedStyle(document.documentElement);
      return ["--bar-size", "--bar-mark", "--bar-glow", "--bar-tick"].map((v) =>
        root.getPropertyValue(v).trim(),
      );
    });
  const before = await look();
  const change = async (key: string, value: unknown) => {
    await page.evaluate(
      ([k, v]) => {
        (window as any).changed = { ...(window as any).changed, [k]: v };
      },
      [key, value] as [string, unknown],
    );
    await say(page, "settings-changed", { setting: key, value });
  };
  await change("bar_scale", 130);
  await change("bar_mark", "#ff0000");
  await change("bar_glow", "strong");
  await change("bar_weight", "bold");
  await expect
    .poll(async () => (await look()).filter((v, i) => v !== before[i]).length)
    .toBe(4);
  await change("bar_side", 100);
  await expect
    .poll(async () => (await box(page)).width)
    .toBeGreaterThanOrEqual(185 + 200 - 1);
});

test("a line opened by pointing closes with the take", async ({ page }) => {
  await open(page, NOTCH, { overlay_style: "minimal" });
  await say(page, "show-overlay", "recording");
  const tall = async () => (await box(page)).height;
  await expect.poll(tall).toBe(32);
  await page.mouse.move(230, 10);
  await expect.poll(tall).toBeGreaterThan(40);
  // A script takes the notch while it is pointed at, then the bar is back.
  await page.evaluate(() => {
    (window as any).place = { position: "bottom", notch: null, drawn: false };
  });
  await say(page, "overlay-place");
  await expect(page.locator(".nt")).toHaveCount(0);
  await page.mouse.move(20, 380);
  await page.evaluate(() => ((window as any).place = undefined));
  await say(page, "hide-overlay");
  await say(page, "show-overlay", "recording");
  await page.waitForTimeout(2600);
  expect(await tall()).toBe(32);
});
