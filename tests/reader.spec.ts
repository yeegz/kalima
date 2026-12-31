import { expect, test, type Page } from "@playwright/test";

// Exercise the actual reader entry point. The fixture supplies only the IPC
// boundary and deliberately starts well past the first screen of text.
const fixture = `
  import { mockIPC, mockWindows } from "/node_modules/@tauri-apps/api/mocks.js";
  import { emit } from "/node_modules/@tauri-apps/api/event.js";
  import { CLASSIC } from "/src/reader/look.ts";
  mockWindows("script_reader");
  const state = {
    open: true, closing: false, tucked: false, version: 1, title: "Talk",
    place: 534, phase: "listening", docked: true, notch: [200, 32],
    options: {look: CLASSIC, view: "words", private: true},
    answer: null, answering: false, trouble: null, private: true
  };
  const sample = "Thank you for being here today. We have a lot to talk about.".split(" ");
  const words = Array.from({length: 600}, (_, i) => ({
    text: i === 534 ? "internationalization" : sample[i % sample.length],
    line: Math.floor(i / 26), sentence: Math.floor(i / 13),
    spaced: true, silent: false
  }));
  mockIPC(cmd => {
    if (cmd === "reader_state") return structuredClone(state);
    if (cmd === "reader_script") return {words};
    return null;
  }, {shouldMockEvents: true});
  window.addEventListener("change-reader", e => {
    const {view, look, docked, tucked} = e.detail;
    state.options = {...state.options, view, look: {...CLASSIC, ...look}};
    Object.assign(state, {docked, tucked});
    emit("reader-state", structuredClone(state));
  });
  await import("/src/reader/main.tsx");
`;

/** The reader's page, with `script` in place of its own entry point. */
const serve = (page: Page, script: string) =>
  page.route("**/src/reader/index.html", async (route) => {
    const response = await route.fetch();
    const body = (await response.text()).replace(
      // Vite adds a query to it once the file has changed.
      /src="\/src\/reader\/main\.tsx[^"]*"><\/script>/,
      () => `>${script}</script>`,
    );
    await route.fulfill({ response, body });
  });

for (const motion of ["no-preference", "reduce"] as const) {
  test(`reader holds its place when changing views with ${motion} motion`, async ({
    page,
  }) => {
    await page.emulateMedia({ reducedMotion: motion });
    await serve(page, fixture);
    await page.goto("/src/reader/index.html");
    const card = page.locator(".rd-card");
    const current = card.locator('.rd-word[data-at="now"]').last();
    await expect(card).toHaveAttribute("data-mode", "open");
    await expect(current).toHaveAttribute("data-w", "534");
    if (motion === "reduce")
      await expect(card).toHaveAttribute("data-motion", "off");
    const change = (
      view: string,
      look: Record<string, unknown>,
      docked: boolean,
      tucked = false,
    ) =>
      page.evaluate(
        (detail) => {
          window.dispatchEvent(new CustomEvent("change-reader", { detail }));
        },
        { view, look, docked, tucked },
      );
    for (const [width, text, lines] of [
      [360, 40, 1],
      [720, 14, 6],
      [480, 22, 3],
    ]) {
      for (const [view, selector] of [
        ["sentence", ".rd-one"],
        ["word", ".rd-alone"],
        ["words", ".rd-view"],
      ]) {
        await change(
          view,
          { width, text, lines, show_cues: true },
          lines !== 6,
        );
        const next = card.locator(selector);
        await expect(next).toBeAttached();
        if (view === "word") {
          await expect(next.locator(".rd-word")).toHaveCount(1);
        }
        const track = next.locator(".rd-track");
        const offset = () =>
          track.evaluate((el) => (el as HTMLElement).style.transform);
        const start = view === "words" ? await offset() : null;
        await expect(card.locator(".rd-text")).toHaveCount(1);
        await expect(current).toHaveAttribute("data-w", "534");
        await expect
          .poll(() =>
            current.evaluate((word) => {
              const rect = word.getBoundingClientRect();
              const row = document
                .querySelector(".rd-row")!
                .getBoundingClientRect();
              const card = document
                .querySelector(".rd-card")!
                .getBoundingClientRect();
              return (
                rect.width > 0 &&
                rect.top >= row.bottom - 1 &&
                rect.left >= card.left - 1 &&
                rect.right <= card.right + 1 &&
                rect.bottom <= card.bottom + 1
              );
            }),
          )
          .toBe(true);
        if (start !== null) {
          expect(await offset()).toBe(start);
          expect(
            await track.evaluate((el) =>
              el
                .getAnimations()
                .some(
                  (a) =>
                    a instanceof CSSTransition &&
                    a.transitionProperty === "transform",
                ),
            ),
          ).toBe(false);
        }
      }
    }
    const colours = {
      colour: "#ffffff",
      glow_colour: "#0fa3a3",
      mark_colour: "#f7b500",
      glow_size: 135,
      show_neighbours: true,
      motion: "off",
    };
    await change("word", colours, true);
    const reel = card.locator(".rd-reel");
    await expect(reel.locator('[data-in="yes"]')).toHaveCount(3);
    await expect(current).toHaveCSS("color", "rgb(255, 255, 255)");
    await expect(current).toHaveCSS("text-shadow", /15, 163, 163/);
    const mark = reel.locator(".rd-marker").first();
    await expect
      .poll(() =>
        mark.evaluate((el) => getComputedStyle(el, "::after").backgroundColor),
      )
      .toBe("rgb(247, 181, 0)");
    await expect
      .poll(() =>
        card.evaluate((el) => el.style.getPropertyValue("--rd-spread")),
      )
      .toBe("1.35");
    await change(
      "word",
      { ...colours, show_neighbours: false, glow: "off", mark: "none" },
      true,
    );
    await expect(reel.locator(".rd-word")).toHaveCount(1);
    await expect(current).toHaveAttribute("data-w", "534");
    for (const layer of ["::before", "::after"]) {
      await expect
        .poll(() =>
          mark.evaluate(
            (el, pseudo) => getComputedStyle(el, pseudo).opacity,
            layer,
          ),
        )
        .toBe("0");
    }
    await change(
      "words",
      { show_status: false, show_buttons: false },
      false,
      true,
    );
    await expect(card).toHaveAttribute("data-mode", "tucked");
    await expect(card.locator(".rd-row")).toHaveCSS("height", "36px");
  });
}

type Told = Record<string, unknown> & {
  look?: Record<string, unknown>;
  pace?: "voice" | "steady";
  speed?: number;
};

/** The reader with a script of its own, one sentence for each line. Lines
    starting with # are headings. */
const read = async (page: Page, lines: string[], told: Told = {}) => {
  const words = lines.flatMap((text, line) =>
    text
      .replace(/^# /, "")
      .split(" ")
      .map((word) => ({
        text: word,
        line,
        sentence: line,
        section: 0,
        spaced: true,
        silent: text.startsWith("# "),
      })),
  );
  await serve(
    page,
    `
    import { mockIPC, mockWindows } from "/node_modules/@tauri-apps/api/mocks.js";
    import { emit } from "/node_modules/@tauri-apps/api/event.js";
    import { CLASSIC } from "/src/reader/look.ts";
    mockWindows("script_reader");
    const words = ${JSON.stringify(words)};
    const state = {
      open: true, closing: false, tucked: false, version: 1, title: "Talk",
      place: 0, phase: "listening", docked: true, notch: [200, 32],
      options: {look: {...CLASSIC, motion: "off"}, view: "words", pace: "voice",
                speed: 140, private: true},
      left: 0,
      answer: null, answering: false, trouble: null, private: true
    };
    window.tell = ({look, view, pace, speed, ...rest}) => {
      const { options } = state;
      state.options = {...options, view: view ?? options.view,
                       pace: pace ?? options.pace, speed: speed ?? options.speed,
                       look: {...options.look, ...look}};
      Object.assign(state, rest);
      return emit("reader-state", structuredClone(state));
    };
    window.asked = [];
    mockIPC((cmd, args) => {
      const what = args?.command ?? args?.place;
      window.asked.push(what === undefined ? cmd : cmd + ":" + what);
      if (cmd === "reader_state") return structuredClone(state);
      if (cmd === "reader_script") return {words, sections: []};
      if (cmd === "get_app_settings") return {app_language: window.language ?? "en"};
      return null;
    }, {shouldMockEvents: true});
    window.tell(${JSON.stringify(told)});
    await import("/src/reader/main.tsx");
  `,
  );
  await page.goto("/src/reader/index.html");
  await expect(page.locator(".rd-card")).toHaveAttribute("data-mode", "open");
};
const tell = (page: Page, told: Told) =>
  page.evaluate((what) => {
    void (window as unknown as { tell: (told: unknown) => unknown }).tell(what);
  }, told);
const asked = (page: Page) =>
  page.evaluate(() => (window as unknown as { asked: string[] }).asked);
const word = (page: Page, i: number) => page.locator(`.rd-word[data-w="${i}"]`);
/** The mark that is out, as the word it is on should be. */
const markOf = (page: Page) =>
  page.evaluate(() => {
    const mark = [...document.querySelectorAll<HTMLElement>(".rd-marker")].find(
      (el) => el.style.getPropertyValue("--run") === "1",
    );
    const { left, top, width, height } = mark!.getBoundingClientRect();
    return { left, top, width, height };
  });

for (const said of ["hide", "dim"]) {
  test(`an answer stays as it is while it is said, with "${said}" for a script`, async ({
    page,
  }) => {
    await read(page, ["We open at nine and close at five."], {
      place: 4,
      look: { said },
      answer: { question: "When are you open?" },
    });
    await expect(word(page, 0)).toHaveAttribute("data-at", "said");
    await expect(word(page, 0)).toHaveCSS("color", "rgba(255, 255, 255, 0.86)");
    // The same words as a script do go.
    await tell(page, { answer: null, version: 2 });
    await expect(page.locator(".rd-whole")).toHaveCount(0);
    await expect(word(page, 0)).toHaveCSS(
      "color",
      said === "hide" ? "rgba(255, 255, 255, 0)" : "rgba(255, 255, 255, 0.47)",
    );
  });
}

test("an answer is told to be shown only once it is alone on the card", async ({
  page,
}) => {
  await read(page, ["We open at nine."]);
  expect(await asked(page)).not.toContain("reader_shown");
  await tell(page, { answer: { question: "When?" }, version: 2 });
  await expect.poll(() => asked(page)).toContain("reader_shown");
  await expect(page.locator(".rd-page .rd-layer")).toHaveCount(1);
  await expect(page.locator(".rd-whole")).toHaveCount(1);
});

test("a tall answer scrolls to the word being said", async ({ page }) => {
  const answer = Array(16).fill("wonderful").join(" ");
  await read(page, [answer], {
    look: { text: 40, width: 360 },
    answer: { question: "What was it like for the people who came?" },
  });
  const block = page.locator(".rd-block");
  const tall = await block.evaluate((el) => el.scrollHeight - el.clientHeight);
  expect(tall).toBeGreaterThan(40);
  for (const place of [5, 10, 15, 0]) {
    await tell(page, { place });
    await expect(word(page, place)).toHaveAttribute("data-at", "now");
    const [seen, box, notice] = await Promise.all([
      word(page, place).boundingBox(),
      block.boundingBox(),
      page.locator(".rd-seen").boundingBox(),
    ]);
    expect(seen!.y).toBeGreaterThanOrEqual(notice!.y + notice!.height - 1);
    expect(seen!.y + seen!.height).toBeLessThanOrEqual(box!.y + box!.height);
  }
});

test("a long word in a heading is as large as the heading", async ({
  page,
}) => {
  await read(page, ["# Introduction to this", "We start here."], {
    place: 3,
    look: { text: 36, width: 480 },
  });
  const size = (i: number) =>
    word(page, i).evaluate((el) => parseFloat(getComputedStyle(el).fontSize));
  expect(await size(0)).toBeCloseTo(36 * 0.66, 1);
  expect(await size(0)).toBe(await size(1));
});

test("words too long for the card are made smaller, or break", async ({
  page,
}) => {
  const address = `https://example.com/${"path/".repeat(20)}`;
  const thai = "ขอบคุณทุกคนที่มาในวันนี้".repeat(5);
  await read(page, [`An internationalization of ${address} ${thai} now`], {
    look: { text: 36, width: 360, lines: 6 },
  });
  const column = await page.locator(".rd-track").boundingBox();
  for (const [i, rows, smaller] of [
    [1, 1, true],
    [3, 2, false],
    [4, 2, false],
  ] as const) {
    const found = await word(page, i).evaluate((el) => ({
      rects: [...el.getClientRects()].map((r) => ({ x: r.x, right: r.right })),
      size: parseFloat(getComputedStyle(el).fontSize),
    }));
    if (rows === 1) expect(found.rects).toHaveLength(1);
    else expect(found.rects.length).toBeGreaterThan(1);
    if (smaller) expect(found.size).toBeLessThan(36);
    else expect(found.size).toBe(36);
    for (const { x, right } of found.rects) {
      expect(x).toBeGreaterThanOrEqual(column!.x - 1);
      expect(right).toBeLessThanOrEqual(column!.x + column!.width + 1);
    }
  }
});

test("a hyphenated word stays whole, and one that breaks is marked where it starts", async ({
  page,
}) => {
  const dashed = "state-of-the-art";
  const long = "ขอบคุณทุกคนที่มาในวันนี้ที่นี่ด้วยกัน".repeat(3);
  await read(page, [`We made this ${dashed} for all of you here ${long} ok`], {
    look: { lines: 3 },
  });
  for (const view of ["words", "sentence"]) {
    let broke = false;
    for (let width = 360; width <= 720; width += 40) {
      await tell(page, { view, place: 3, look: { width } });
      const text = page.locator(view === "words" ? ".rd-view" : ".rd-one");
      await expect(text.last()).toHaveCSS("width", `${width - 52}px`);
      await expect(page.locator(".rd-text")).toHaveCount(1);
      for (const place of [3, 9]) {
        await tell(page, { place });
        // The sentence before may still be on its way out.
        await expect(word(page, place)).toHaveCount(1);
        await expect(word(page, place)).toHaveAttribute("data-at", "now");
        const rects = () =>
          word(page, place).evaluate((el) => {
            // Its letters: the box of a word may be as tall as the line.
            const letters = document.createRange();
            letters.selectNodeContents(el);
            return [...letters.getClientRects()].map((r) => ({
              left: r.left,
              top: r.top,
              width: r.width,
              height: r.height,
            }));
          });
        if (place === 3) expect(await rects()).toHaveLength(1);
        else broke ||= (await rects()).length > 1;
        await expect
          .poll(async () => {
            const [mark, [first]] = [await markOf(page), await rects()];
            return Math.max(
              ...(["left", "top", "width", "height"] as const).map((side) =>
                Math.abs(mark[side] - first[side]),
              ),
            );
          })
          .toBeLessThan(2);
      }
    }
    expect(broke).toBe(true);
  }
});

test("neighbours of one word keep their sides in a right-to-left line", async ({
  page,
}) => {
  await read(page, ["وصلنا في 2025 إلى Kalima هنا"], {
    view: "word",
    look: { show_neighbours: true },
  });
  for (const place of [1, 2, 3, 4]) {
    await tell(page, { place });
    await expect(word(page, place)).toHaveAttribute("data-at", "now");
    const [before, now, after] = await Promise.all(
      [place - 1, place, place + 1].map((i) => word(page, i).boundingBox()),
    );
    expect(before!.x).toBeGreaterThan(now!.x);
    expect(after!.x).toBeLessThan(now!.x);
  }
});

test("words fly between views only where nothing is in their way", async ({
  page,
}) => {
  await read(page, ["Thank you for coming."], {
    place: 1,
    look: { motion: "lively" },
  });
  const flying = page.locator(".rd-flight span");
  await page.waitForTimeout(800);
  await tell(page, { view: "sentence" });
  await expect(flying).toHaveCount(4);
  await expect(flying).toHaveCount(0);
  await tell(page, { view: "word" });
  await expect(page.locator(".rd-alone")).toBeAttached();
  await expect(flying).toHaveCount(0);
  await tell(page, { view: "words" });
  await expect(page.locator(".rd-view")).toBeAttached();
  await expect(flying).toHaveCount(0);
});

test("going on and closing are told apart, and hidden buttons come back", async ({
  page,
}) => {
  await read(page, ["Thank you for coming."], { phase: "paused" });
  const key = (name: string) => page.getByRole("button", { name, exact: true });
  const close = key("Close the reader");
  await expect(key("Go on")).toHaveClass(/rd-start/);
  // White whatever the words are: never the red of the one that closes.
  await tell(page, { look: { colour: "#ff453a" } });
  expect(
    await key("Go on").evaluate(
      (el) => getComputedStyle(el, "::before").backgroundColor,
    ),
  ).toBe("rgb(255, 255, 255)");
  await expect(key("Go on")).toHaveCSS("color", "rgb(0, 0, 0)");
  await expect(close).not.toHaveClass(/rd-start/);
  await close.hover();
  await expect(close).toHaveCSS("background-color", "rgba(255, 86, 74, 0.9)");
  await page.mouse.move(5, 500);
  await expect(close).not.toHaveCSS(
    "background-color",
    "rgba(255, 86, 74, 0.9)",
  );
  // Where the window isn't told of the pointer.
  await close.evaluate((el) => el.setAttribute("data-over", ""));
  await expect(close).toHaveCSS("background-color", "rgba(255, 86, 74, 0.9)");
  await tell(page, { phase: "finished" });
  await key("From the top").click();
  expect(await asked(page)).toContain("reader_do:restart");
  await tell(page, { phase: "listening" });
  await expect(key("Pause")).not.toHaveClass(/rd-start/);

  await page.mouse.move(5, 500);
  await tell(page, { look: { show_buttons: false, show_status: false } });
  await expect(close).toBeHidden();
  await expect(page.locator(".rd-rule")).toHaveCSS("opacity", "0");
  const at = await word(page, 1).boundingBox();
  await page.mouse.move(at!.x + 5, at!.y + 5);
  await expect(close).toBeVisible();
  await expect(page.locator(".rd-rule")).toHaveCSS("opacity", "1");
  // The words don't move under the eye.
  expect((await word(page, 1).boundingBox())!.y).toBeCloseTo(at!.y, 0);
});

test("the reader opens in the language Kalima has by then", async ({
  page,
}) => {
  await read(page, ["Thank you for coming."]);
  await expect(page.getByRole("button", { name: "Pause" })).toBeVisible();
  await tell(page, { open: false });
  await expect(page.locator(".rd-card")).toHaveCount(0);
  await page.evaluate(() => Object.assign(window, { language: "ar" }));
  await tell(page, { open: true, version: 2 });
  await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
  await expect(page.locator(".rd-status")).not.toHaveText("Listening");
  // Every button still has its place beside the notch.
  const keys = page.locator('.rd-end .rd-key[data-hidden="false"]');
  await expect(keys).toHaveCount(3);
  await expect
    .poll(async () => {
      const row = await page.locator(".rd-end").boundingBox();
      const boxes = await Promise.all(
        (await keys.all()).map((key) => key.boundingBox()),
      );
      return boxes.every(
        (box) => box!.x >= row!.x - 1 && box!.x + 28 <= row!.x + row!.width + 1,
      );
    })
    .toBe(true);
});

test("at a steady pace there is nothing to answer, and every move is over in time", async ({
  page,
}) => {
  await read(page, ["I am so glad to see you all here."], {
    look: { motion: "lively" },
  });
  const answer = page.getByRole("button", { name: "Suggest an answer" });
  await expect(answer).toBeVisible();
  await tell(page, { pace: "steady", phase: "steady" });
  await expect(answer).toBeHidden();
  await expect(page.locator(".rd-status")).toContainText("Steady pace");
  for (const speed of [60, 140, 260]) {
    await tell(page, { speed });
    // "I" is the shortest there is: 0.61 of a word.
    const shortest = (60000 / speed) * 0.61;
    await expect
      .poll(() =>
        page
          .locator(".rd-marker")
          .first()
          .evaluate(
            (el) => parseFloat(getComputedStyle(el).transitionDuration) * 1000,
          ),
      )
      .toBeLessThan(shortest);
  }
  await tell(page, { pace: "voice", phase: "listening" });
  await expect(answer).toBeVisible();
});

test("without a script it listens for questions, whatever the pace", async ({
  page,
}) => {
  await read(page, [], { pace: "steady" });
  await expect(
    page.getByRole("button", { name: "Suggest an answer" }),
  ).toBeVisible();
});

test("the time left goes in calm steps and moves nothing else", async ({
  page,
}) => {
  await read(page, ["Thank you for coming."], { left: 167 });
  const time = page.locator(".rd-time");
  await expect(time).toHaveCSS("opacity", "0");
  await tell(page, { look: { show_time: true } });
  await expect(time).toHaveCSS("opacity", "1");
  await expect(time).toHaveText("2:50 left");
  const places = () =>
    page.evaluate(() =>
      [...document.querySelectorAll(".rd-card, .rd-status, .rd-key, .rd-word")]
        .map((el) => {
          const { x, y, width, height } = el.getBoundingClientRect();
          return [x, y, width, height].map(Math.round).join();
        })
        .join(" "),
    );
  await page.waitForTimeout(200);
  const before = await places();
  // By voice it is a guess: told five times in a second, it changes once.
  const seen = new Set<string>();
  const began = Date.now();
  for (const left of [160, 151, 158, 149, 71]) {
    await tell(page, { left });
    seen.add((await time.textContent())!);
    await page.waitForTimeout(200);
  }
  if (Date.now() - began < 3000) expect(seen.size).toBeLessThanOrEqual(2);
  await expect(time).toHaveText("1:15 left", { timeout: 7000 });
  expect(await places()).toBe(before);
  // At a steady pace it is a clock.
  await tell(page, { pace: "steady", phase: "steady", left: 71 });
  await expect(time).toHaveText("1:11 left");
});

test("mirrored, the words turn round and nothing else does", async ({
  page,
}) => {
  const line =
    "We made this for all of you and we hope that it helps you every day";
  await read(page, [line, line, line, line], { place: 3 });
  const key = page.locator(".rd-close");
  const [was, keyWas] = [
    await word(page, 1).boundingBox(),
    await key.boundingBox(),
  ];
  const card = (await page.locator(".rd-card").boundingBox())!;
  await tell(page, { look: { mirror: true } });
  await expect
    .poll(async () => (await word(page, 1).boundingBox())!.x)
    .toBeCloseTo(2 * card.x + card.width - was!.x - was!.width, 0);
  expect(await key.boundingBox()).toEqual(keyWas);
  // The word that is clicked, the mark and the rows shown are the right ones.
  await word(page, 5).click();
  expect(await asked(page)).toContain("reader_go_to:5");
  await tell(page, { place: 40 });
  await expect(word(page, 40)).toHaveAttribute("data-in", "yes");
  await expect
    .poll(async () => {
      const [mark, box] = [
        await markOf(page),
        (await word(page, 40).boundingBox())!,
      ];
      return Math.max(
        Math.abs(mark.left - box.x),
        Math.abs(mark.width - box.width),
      );
    })
    .toBeLessThan(2);
});

test("mirrored, words fly from where they are to where they go", async ({
  page,
}) => {
  await read(page, ["Thank you for coming."], {
    place: 1,
    look: { motion: "lively", mirror: true },
  });
  await page.waitForTimeout(900);
  const from = (await word(page, 3).boundingBox())!;
  await tell(page, { view: "sentence" });
  await expect(page.locator(".rd-flight span")).toHaveCount(4);
  const ends = await page.evaluate(() => {
    const copy = document.querySelector('.rd-flight [data-w="3"]')!;
    const at = (time: number) => {
      for (const a of copy.getAnimations()) {
        a.pause();
        a.currentTime = time;
      }
      return copy.getBoundingClientRect().x;
    };
    const target = document.querySelector('.rd-one [data-w="3"]')!;
    return [at(0), at(429), target.getBoundingClientRect().x];
  });
  expect(Math.abs(ends[0] - from.x)).toBeLessThan(2);
  expect(Math.abs(ends[1] - ends[2])).toBeLessThan(2);
});

test("a status has the room it needs beside the notch", async ({ page }) => {
  await read(page, ["Thank you for coming."], { look: { width: 360 } });
  await tell(page, { trouble: "no_writer" });
  const status = page.locator(".rd-status .rd-layer > span").last();
  await expect(status).toHaveText("No AI to write it");
  await expect
    .poll(() => status.evaluate((el) => el.scrollHeight - el.clientHeight))
    .toBeLessThanOrEqual(1);
});

test("the countdown shows over the words, then gives way to them", async ({
  page,
}) => {
  await read(page, ["Thank you for coming."], { count: 3 });
  const count = page.locator(".rd-count");
  const words = page.locator(".rd-words");
  const places = () =>
    page.evaluate(() =>
      [...document.querySelectorAll(".rd-card, .rd-word")]
        .map((el) => {
          const { x, y, width, height } = el.getBoundingClientRect();
          return [x, y, width, height].map(Math.round).join();
        })
        .join(" "),
    );
  await expect(count).toHaveText("3");
  await expect(words).toHaveCSS("opacity", "0.4");
  await page.waitForTimeout(600);
  const before = await places();
  await tell(page, { count: 2 });
  await expect(count).toHaveText("2");
  await expect(count).toHaveCount(1);
  await tell(page, { count: 0 });
  await expect(count).toHaveCount(0);
  await expect(words).toHaveCSS("opacity", "1");
  expect(await places()).toBe(before);
});

test("a language that no speech model hears is named, until the words move", async ({
  page,
}) => {
  await read(page, ["שלום לכולם ותודה שבאתם."], {
    unheard: "he",
    look: { show_status: false },
  });
  const card = page.locator(".rd-card");
  await expect(card).toContainText("Hebrew: No speech model");
  await tell(page, { unheard: null, place: 1 });
  await expect(card).not.toContainText("Hebrew");
});

test("a word stays whole where writing has no spaces, and is marked in full", async ({
  page,
}) => {
  // Joined with a mark here, as `read` splits at spaces.
  const words =
    "このプロジェクトは|二年前に|小さな|チームで|始めました。|なぜ|人々は|好きなアプリを|使わなくなるのでしょうか。".split(
      "|",
    );
  await read(page, [words.join(" ")], { look: { width: 360 } });
  for (const view of ["words", "sentence"]) {
    await tell(page, { view });
    for (const i of words.keys()) {
      await tell(page, { place: i });
      await expect(word(page, i).last()).toHaveAttribute("data-at", "now");
      const rows = await word(page, i)
        .last()
        .evaluate((el) => {
          const letters = document.createRange();
          letters.selectNodeContents(el);
          const tops = [...letters.getClientRects()].map((r) => r.top);
          return Math.max(...tops) - Math.min(...tops);
        });
      expect(rows).toBeLessThan(2);
    }
  }
});
