// Measure what only a real browser can show: painted pixels and in-app navigation.
import assert from "node:assert/strict";
import { PNG } from "pngjs";
import { round } from "./live_cases.mjs";
import { pixelDelta, rimLeak, textLines } from "./live_pixels.mjs";
import { serve } from "./serve.mjs";

const SCALE = 2;
const DESCRIPTION = "Create your first BloodHeroUI workspace to start tracking components and themes.";
const TEXT_BOX = [167, 193.6, 392, 41.2];
// An application shell that keeps one embedded gallery alive between its pages.
const SHELL = `<!doctype html><meta charset="utf-8"><style>
@font-face{font-family:BloodInter;src:url(/inter-latin.woff2);font-weight:100 900}
body{margin:0;background:#060607}iframe{border:0;display:block}</style><iframe title="Gallery"></iframe>`;

export async function measurePages(dir, area, engine) {
  const { base, close } = await serve(dir, { "shell.html": SHELL });
  const browser = await (await import("playwright"))[engine].launch();
  const facts = {}, errors = [];
  try {
    const open = async (width, height) => {
      const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: SCALE, reducedMotion: "reduce" });
      page.on("pageerror", e => errors.push(e.message));
      page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
      page.on("response", r => { if (r.status() >= 400) errors.push(r.status() + " " + r.url()); });
      return page;
    };
    const rest = async (frame, scene, timeout = 15_000) => {
      await frame.waitForFunction(scene => {
        const { renderer, motion, scene: shown, font } = document.documentElement.dataset;
        return renderer && font && motion === "rest" && (!scene || shown === scene);
      }, scene, { timeout });
      assert.equal(await frame.evaluate(() => document.documentElement.dataset.renderer), "WebGPU");
      await frame.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
    };
    const shot = async page => PNG.sync.read(await page.screenshot({ scale: "device" }));
    const still = async component => {
      const page = await open(726, 420);
      await page.goto(`${base}/index.html?embed=1&theme=dark&component=${component}`);
      await rest(page.mainFrame(), "focused:" + component);
      return { page, image: await shot(page) };
    };

    const surfaces = [
      async () => {
        const { image, page } = await still("colorarea");
        facts["colorarea.rim_leak"] = rimLeak(image, area, SCALE, true);
        await page.close();
      },
      async () => {
        const { image, page } = await still("emptystate");
        facts["emptystate.text_lines"] = textLines(image, TEXT_BOX, SCALE);
        // The browser's own layout of the same string, face, size and width.
        await page.goto(base + "/shell.html");
        facts.expected_lines = await page.evaluate(async ([text, width]) => {
          await document.fonts.load("400 14px BloodInter");
          const p = document.createElement("p");
          Object.assign(p.style, { font: "400 14px/20px BloodInter", width: width + "px", margin: 0 });
          p.textContent = text;
          document.body.append(p);
          return Math.round(p.offsetHeight / 20);
        }, [DESCRIPTION, TEXT_BOX[2]]);
        await page.close();
      },
    ];
    const navigation = async () => {
      // Navigate inside one document through pages of different shape, then compare
      // with a fresh load of the same component at the same size.
      const page = await open(1200, 800);
      await page.goto(base + "/shell.html");
      const place = (width, height) => page.evaluate(([w, h]) => {
        Object.assign(document.querySelector("iframe").style, { width: w + "px", height: h + "px" });
      }, [width, height]);
      const load = async query => {
        await page.evaluate(url => new Promise(done => {
          const frame = document.querySelector("iframe");
          frame.onload = done;
          frame.src = url;
        }), `${base}/index.html?embed=1&theme=dark&${query}`);
        return page.frames().find(frame => frame.url().startsWith(base + "/index.html"));
      };
      const go = message => page.evaluate(view => {
        document.querySelector("iframe").contentWindow.postMessage(
          { type: "bloodheroui:set-view", theme: "dark", ...view }, location.origin);
      }, message);
      const stage = frame => frame.evaluate(() => {
        const { width, height } = document.querySelector("#surface").getBoundingClientRect();
        const canvas = document.querySelector("#back");
        return [width, height, canvas.width / devicePixelRatio, canvas.height / devicePixelRatio];
      });
      const off = (size, target) => round(Math.max(...size.map((value, k) => Math.abs(value - target.size[k]))));
      const targets = [
        [{ component: "heroicon" }, "focused:heroicon", 726, 420],
        [{ state: "dropdown-open" }, "state:dropdown-open", 624, 361],
        [{ component: "accordion" }, "focused:accordion", 726, 420],
      ];
      const cold = [];
      for (const [view, scene, width, height] of targets) {
        await place(width, height);
        const frame = await load(new URLSearchParams(view));
        await rest(frame, scene);
        cold.push({ size: await stage(frame), image: await shot(page) });
      }
      // Start parked at the default size of a hidden embed, after a full-page view.
      await place(300, 150);
      const frame = await load("category=overview");
      await rest(frame, "overview");
      facts.parked = off(await stage(frame), cold[0]);
      facts["navigation.size_delta"] = 0;
      facts["navigation.pixel_delta"] = 0;
      for (const round_ of [0, 1]) for (const [i, [view, scene, width, height]] of targets.entries()) {
        await place(width, height);
        await go(view);
        await rest(frame, scene);
        facts["navigation.size_delta"] = Math.max(facts["navigation.size_delta"], off(await stage(frame), cold[i]));
        facts["navigation.pixel_delta"] = Math.max(facts["navigation.pixel_delta"], pixelDelta(await shot(page), cold[i].image));
        if (!round_) {
          await go({ category: "overlays" });
          await rest(frame, "overlays");
        }
      }
      facts["navigation.live_apps"] = 0;
      for (const app of ["hello", "form", "theme-switch", "workspace"]) {
        await go({ app });
        const shown = await rest(frame, "app:" + app, 4_000).then(() => true, () => false);
        if (!shown) break; // An unknown app leaves the previous page on screen.
        facts["navigation.live_apps"]++;
      }
      await page.close();
    };
    await Promise.all([navigation(), ...surfaces.map(measure => measure())]);
    assert.deepEqual(errors, []);
    return facts;
  } catch (error) {
    if (errors.length) error.message += "\nPage errors: " + errors.join("\n");
    throw error;
  } finally {
    await browser.close();
    close();
  }
}
