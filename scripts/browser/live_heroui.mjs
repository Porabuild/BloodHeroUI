// Measure the same facts on the public HeroUI documentation, in real Chromium.
import assert from "node:assert/strict";
import { PNG } from "pngjs";
import { jump, round } from "./live_cases.mjs";
import { rimLeak } from "./live_pixels.mjs";

const DOCS = "https://heroui.com/en/docs/react/components/";
const PAGES = 4;

const box = locator => locator.evaluate(e => {
  const { x, y, width, height } = e.getBoundingClientRect();
  return [x, y, width, height];
});
const inset = ([x, , w], [a, , c]) => round(Math.max(Math.abs(a - x), Math.abs(x + w - (a + c))));
const opaque = color => color !== "rgba(0, 0, 0, 0)" && color !== "transparent";
const background = locator => locator.evaluate(e => getComputedStyle(e).backgroundColor);

// The documentation hydrates after it paints. Repeat an action until it takes effect.
async function until(page, act, check, what) {
  for (let i = 0; i < 20; i++) {
    await act();
    for (let k = 0; k < 5; k++) {
      if (await check()) return;
      await page.waitForTimeout(60);
    }
  }
  throw Error(`HeroUI did not respond: ${what}`);
}

const ringed = page => page.evaluate(() => {
  const style = getComputedStyle(document.activeElement);
  const shadow = style.boxShadow.split(/,(?![^(]*\))/).some(s => /\b4px\b/.test(s) && !/rgba\(0, 0, 0, 0\)/.test(s));
  return Number(document.activeElement.matches(":focus-visible") && (shadow || style.outlineStyle !== "none"));
});

async function focus(page, name, target, key) {
  await target.scrollIntoViewIfNeeded();
  await until(page, () => target.click(), () => page.evaluate(() => document.activeElement !== document.body), name);
  const mouse = await ringed(page);
  for (const k of [key].flat()) await page.keyboard.press(k);
  await page.waitForTimeout(250);
  return { [`focus.${name}.mouse_ring`]: mouse, [`focus.${name}.key_ring`]: await ringed(page) };
}

const TASKS = {
  async accordion(page) {
    const card = page.locator(".accordion--surface:visible").first();
    const rows = card.locator(".accordion__trigger");
    await rows.nth(1).scrollIntoViewIfNeeded();
    const rest = await background(rows.nth(1));
    await rows.nth(1).hover();
    await page.waitForTimeout(350);
    const hovered = await background(rows.nth(1));
    assert.ok(opaque(hovered) && hovered !== rest, "The accordion row has no hover fill");
    const facts = { "accordion.hover_inset": inset(await box(card), await box(rows.nth(1))) };
    Object.assign(facts, await focus(page, "accordion", rows.nth(1), "Tab"));
    facts["focus.accordion.inset"] = inset(await box(card), await box(page.locator(":focus")));
    return facts;
  },
  async toolbar(page) {
    const buttons = page.locator(".toolbar:visible .button-group").first().locator(".button");
    await buttons.first().waitFor();
    const fills = await buttons.evaluateAll(all => all.map(e => getComputedStyle(e).backgroundColor));
    return { "toolbar.rest_cover": round(fills.filter(opaque).length / fills.length) };
  },
  async button(page) {
    const target = page.locator(".preview .button:visible").first();
    return focus(page, "button", target, ["Shift+Tab", "Tab"]);
  },
  async "range-calendar"(page) {
    const root = page.locator(".range-calendar:visible").first();
    const cells = root.locator(".range-calendar__cell:not([data-outside-month]):not([data-disabled])");
    const chosen = () => root.locator("[data-selected=true]").count();
    await cells.nth(8).scrollIntoViewIfNeeded();
    const before = await chosen();
    await until(page, () => cells.nth(8).click(), async () => (await chosen()) !== before || before === 1, "range start");
    const [x, y, w, h] = await box(cells.nth(8));
    let held = 0, dropouts = 0;
    for (let at = y + h / 2; at < y + h / 2 + 80; at += 2) {
      await page.mouse.move(x + w / 2, at);
      await page.evaluate(() => new Promise(requestAnimationFrame));
      const days = await chosen();
      if (days < held) dropouts++;
      held = Math.max(held, days);
    }
    assert.ok(held > 7, "The range never grew");
    return { "calendar.sweep_dropouts": dropouts };
  },
  async "list-box#multi-select"(page) {
    const list = page.locator("[role=listbox][aria-multiselectable=true]:visible").first();
    const rows = list.locator("[role=option]");
    // Hydration replaces the server-rendered list, so the first scroll can lose its target.
    let shown = false;
    await until(page, () => rows.first().scrollIntoViewIfNeeded().then(() => { shown = true; }, () => {}), async () => shown, "list");
    for (let i = 0; i < 3; i++) {
      const selected = async () => (await rows.nth(i).getAttribute("aria-selected")) === "true";
      if (!(await selected())) await until(page, () => rows.nth(i).click(), selected, `list row ${i}`);
    }
    const chosen = await rows.evaluateAll(all => all.filter(e => e.ariaSelected === "true").map(e => {
      const { y, height } = e.getBoundingClientRect();
      return [y, height];
    }));
    return {
      "listbox.selected_rows": chosen.length,
      "listbox.row_gap": round(Math.min(...chosen.slice(1).map(([y], i) => y - chosen[i][0] - chosen[i][1]))),
      ...await focus(page, "listbox", rows.first(), "ArrowDown"),
    };
  },
  async tabs(page) {
    const list = page.locator(".preview .tabs:visible").first();
    const height = (await box(list.locator(".tabs__list-container").first()))[3];
    return {
      "tabs.track_height": round(height),
      ...await focus(page, "tabs", list.locator(".tabs__tab").first(), "ArrowRight"),
    };
  },
  async "pagination#with-ellipsis"(page) {
    const root = page.locator(".pagination:visible").filter({ hasText: "…" }).first();
    await root.scrollIntoViewIfNeeded();
    const slide = () => root.evaluate(async e => {
      const links = [...e.querySelectorAll(".pagination__link")];
      const before = e.textContent;
      links.find(link => link.textContent === "12").click();
      const seen = new Map();
      let changed = false;
      for (let i = 0; i < 30; i++) {
        await new Promise(requestAnimationFrame);
        changed ||= e.textContent !== before;
        if (!changed) continue;
        const origin = e.getBoundingClientRect().x;
        for (const item of e.querySelectorAll(".pagination__item")) {
          if (!/^(\d+|…)$/.test(item.textContent)) continue;
          const list = seen.get(item.textContent) ?? seen.set(item.textContent, []).get(item.textContent);
          list.push(item.getBoundingClientRect().x - origin);
        }
      }
      return changed ? Math.max(...[...seen.values()].map(list => Math.max(...list) - Math.min(...list))) : null;
    });
    let result = null;
    for (let i = 0; i < 20 && result === null; i++) result = await slide();
    assert.notEqual(result, null, "HeroUI pagination did not change page");
    return { "pagination.label_slide": round(result) };
  },
  async "progress-circle"(page) {
    // The public demo has no trigger that changes the value. Its styles state what can
    // move: only the ring's dash offset is animated, so any text inside stays put.
    const moving = await page.locator(".progress-circle:visible").first().evaluate(root =>
      [root, ...root.querySelectorAll("*")].filter(e => {
        const style = getComputedStyle(e);
        const animated = style.animationName !== "none" || parseFloat(style.transitionDuration) > 0;
        return animated && style.transitionProperty !== "stroke-dashoffset";
      }).length);
    assert.equal(moving, 0, "HeroUI now animates more than the progress ring");
    return { "progress.label_drift": 0 };
  },
  async toast(page) {
    const toasts = page.locator(".toast");
    const push = name => page.locator("button").filter({ hasText: name }).first();
    await push("Default toast").scrollIntoViewIfNeeded();
    await until(page, () => push("Default toast").click(), async () => (await toasts.count()) > 0, "first toast");
    await page.waitForTimeout(700);
    await page.evaluate(() => {
      const ids = new WeakMap();
      let next = 0;
      window.frames60 = [];
      const sample = time => {
        window.frames60.push([time, [...document.querySelectorAll(".toast")].map(e => {
          if (!ids.has(e)) ids.set(e, next++);
          const { y, height } = e.getBoundingClientRect();
          return [ids.get(e), y + height, height, Number(getComputedStyle(e).opacity)];
        })]);
        requestAnimationFrame(sample);
      };
      requestAnimationFrame(sample);
    });
    const take = async () => {
      await page.waitForTimeout(700);
      return page.evaluate(() => window.frames60.splice(0));
    };
    const worst = (frames, skip) => {
      const paths = new Map();
      for (const [time, list] of frames) for (const [id, y] of list) {
        (paths.get(id) ?? paths.set(id, []).get(id)).push([time, y]);
      }
      return Math.max(...[...paths].filter(([id]) => !skip.has(id)).map(([, path]) => jump(path)));
    };
    const ids = frames => new Set(frames.at(-1)[1].map(([id]) => id));
    const added = (now, then) => new Set([...now].filter(id => !then.has(id)));
    let known = ids(await take()), pushed = 0;
    for (const name of ["Success toast", "Danger toast"]) {
      await push(name).click();
      const frames = await take();
      const all = ids(frames);
      pushed = Math.max(pushed, worst(frames, added(all, known)));
      known = all;
    }
    await toasts.first().hover();
    await take();
    await page.locator(".toast__close-button").first().click({ force: true });
    const frames = await take();
    const left = ids(frames);
    const gone = added(new Set(frames[0][1].map(([id]) => id)), left);
    assert.equal(gone.size, 1, "One HeroUI toast should close");
    const overlap = frames.filter(([, list]) => list.some(([id, bottom, height, opacity]) => gone.has(id) && opacity > 0.5 &&
      list.some(([other, b, h]) => other !== id && bottom - height < b - 1 && b - h < bottom - 1))).length;
    return { "toast.push_jump": pushed, "toast.dismiss_jump": worst(frames, gone), "toast.dismiss_overlap": overlap };
  },
  async dropdown(page) {
    const trigger = page.locator(".preview .button:visible").first();
    const panel = page.locator(".dropdown__popover");
    await trigger.scrollIntoViewIfNeeded();
    await until(page, () => trigger.click(), async () => (await panel.count()) > 0, "dropdown");
    await page.waitForTimeout(450);
    const scrims = await page.evaluate(() => [...document.querySelectorAll("body *")].filter(e => {
      const style = getComputedStyle(e), r = e.getBoundingClientRect();
      const paints = !/^(rgba\(0, 0, 0, 0\)|transparent)$/.test(style.backgroundColor) || style.backdropFilter !== "none";
      return style.position === "fixed" && paints && r.width >= innerWidth - 10 && r.height >= innerHeight - 10;
    }).length);
    return {
      "dropdown.scrim": scrims,
      "dropdown.anchor_offset": round(Math.abs((await box(panel))[0] - (await box(trigger))[0])),
    };
  },
  async autocomplete(page) {
    const trigger = page.locator("[data-slot=autocomplete-trigger]:visible").first();
    const field = page.locator(".autocomplete__popover .search-field__group");
    await trigger.scrollIntoViewIfNeeded();
    await until(page, () => trigger.click(), async () => (await field.count()) > 0, "autocomplete");
    const [radius, height] = await field.evaluate(e => [parseFloat(getComputedStyle(e).borderRadius), e.offsetHeight]);
    return { "search.radius_ratio": round(Math.min(0.5, radius / height)) };
  },
  async "color-area"(page) {
    const area = page.locator(".color-area:visible").first();
    await area.scrollIntoViewIfNeeded();
    const [x, y, width, height] = await box(area);
    const clip = { x: x - 12, y: y - 12, width: width + 24, height: height + 24 };
    const image = PNG.sync.read(await page.screenshot({ clip, scale: "device" }));
    return { "colorarea.rim_leak": rimLeak(image, [12, 12, width, height], 2) };
  },
  async "button#navigation"(page) {
    // Leave through the sidebar and come back without a document load.
    const target = page.locator(".preview .button:visible").first();
    const cold = await box(target);
    await page.evaluate(() => { window.sameDocument = true; });
    const go = async slug => {
      const link = page.locator(`a[href$="/components/${slug}"]:visible`).first();
      await until(page, () => link.click(), async () => page.url().endsWith("/" + slug), `navigate to ${slug}`);
    };
    await go("switch");
    await go("button");
    await target.waitFor();
    await page.waitForTimeout(400);
    assert.ok(await page.evaluate(() => window.sameDocument), "HeroUI reloaded instead of navigating");
    const warm = await box(target);
    return { "navigation.size_delta": round(Math.max(Math.abs(warm[2] - cold[2]), Math.abs(warm[3] - cold[3]))) };
  },
};

export async function measureHeroui() {
  const { chromium } = await import("playwright");
  const browser = await chromium.launch();
  const facts = {}, failures = [];
  let version = null;
  try {
    const context = await browser.newContext({
      viewport: { width: 1440, height: 1000 }, deviceScaleFactor: 2, colorScheme: "dark",
    });
    const queue = Object.entries(TASKS);
    await Promise.all(Array.from({ length: PAGES }, async () => {
      for (let task; (task = queue.shift());) {
        const [slug, run] = task;
        for (let attempt = 1; ; attempt++) {
          const page = await context.newPage();
          page.setDefaultTimeout(12_000);
          try {
            const response = await page.goto(DOCS + slug.replace("#navigation", ""), { waitUntil: "load", timeout: 30_000 });
            assert.equal(response.status(), 200, slug);
            await page.evaluate(() => document.fonts.ready);
            version ??= await page.evaluate(() => document.body.innerText.match(/\bv?(3\.\d+\.\d+)\b/)?.[1] ?? null);
            Object.assign(facts, await run(page));
            break;
          } catch (error) {
            if (attempt === 2) { failures.push(`${slug}: ${error.message.split("\n")[0]}`); break; }
          } finally {
            await page.close();
          }
        }
      }
    }));
  } finally {
    await browser.close();
  }
  if (failures.length) throw Error("Live HeroUI could not be measured\n  " + failures.join("\n  "));
  return { version, facts };
}
