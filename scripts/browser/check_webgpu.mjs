// Run from a temporary copy of this directory so npm never creates symlinks
// inside a Blood checkout. The input is the exact unpacked release archive.
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, resolve } from "node:path";
import { webkit } from "playwright";
import { PNG } from "pngjs";

const root = resolve(process.argv[2]);
const evidence = resolve(process.argv[3]);
await mkdir(evidence, { recursive: true });
const types = {
  ".html": "text/html", ".css": "text/css", ".wasm": "application/wasm",
  ".js": "text/javascript", ".wgsl": "text/plain", ".woff2":"font/woff2",
};
const server = createServer(async (req, res) => {
  const name = new URL(req.url, "http://127.0.0.1").pathname.slice(1);
  const type = types[extname(name)];
  if (type && /^[a-zA-Z0-9-]+[.][a-z0-9]+$/.test(name)) {
    const data = await readFile(join(root, name)).catch(() => null);
    if (data) {
      res.writeHead(200, {"Content-Type": type, "Cache-Control":"no-store"}).end(data);
      return;
    }
  }
  res.writeHead(404).end();
});

const results = [];
const errors = [];
const rects = {
  title: [242, 211, 680, 266],
  action: [244, 294, 475, 365],
  metrics: [236, 376, 1170, 498],
  sidebar: [8, 72, 205, 485],
};
function count(image, scale, [left, top, right, bottom], match) {
  let total = 0;
  for (let y = top * scale; y < bottom * scale; y++) {
    for (let x = left * scale; x < right * scale; x++) {
      const i = 4 * (y * image.width + x);
      if (match(image.data[i], image.data[i+1], image.data[i+2])) total++;
    }
  }
  return Math.round(total / (scale * scale));
}

async function capture(page, name, scale) {
  await page.waitForFunction(() => document.documentElement.dataset.motion === "rest");
  await page.evaluate(async () => {
    await document.fonts.ready;
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  });
  const image = PNG.sync.read(await page.screenshot({
    path: join(evidence, name + "-" + scale + "x.png"), scale: "device",
  }));
  const { width, height } = page.viewportSize();
  assert.equal(image.width, width * scale);
  assert.equal(image.height, height * scale);
  return image;
}

async function verify(browser, base, scale) {
  const page = await browser.newPage({
    viewport: {width:1200, height:800}, deviceScaleFactor:scale, reducedMotion:"reduce",
  });
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => {
    if (m.type() === "error" || /unavailable|Using Canvas 2D/i.test(m.text())) errors.push(m.text());
  });
  page.on("response", r => {
    if (r.status() >= 400) errors.push(r.status() + " " + r.url());
  });
  async function visit(query) {
    await page.goto(base + "?embed=1&" + query);
    await page.waitForFunction(() => document.documentElement.dataset.renderer ||
      !document.querySelector("#fallback").hidden);
    assert.equal(await page.locator("html").getAttribute("data-renderer"), "WebGPU", errors.join("\n"));
    assert.equal(await page.locator("html").getAttribute("data-font"), "Inter");
  }
  for (const mode of ["light", "dark"]) {
    await visit("category=overview&theme=" + mode);
    const image = await capture(page, "overview-" + mode, scale);
    const text = mode === "light"
      ? (r,g,b) => r < 130 && g < 130 && b < 130
      : (r,g,b) => r > 165 && g > 165 && b > 165;
    const red = (r,g,b) => r > 160 && g < 72 && b < 114;
    // Inactive categories use the muted token, including on the native hosts.
    const [gray,blueChannel] = mode === "light" ? [113,122] : [159,169];
    const muted = (r,g,b) => Math.abs(r-gray)<=2 && Math.abs(g-gray)<=2 && Math.abs(b-blueChannel)<=2;
    const ink = {
      title: count(image,scale,rects.title,text),
      action: count(image,scale,rects.action,red),
      metrics: count(image,scale,rects.metrics,text),
      sidebar: count(image,scale,rects.sidebar,muted),
    };
    console.log("WebGPU",mode,scale,ink);
    results.push({mode,scale,ink});
    // A successful bridge handshake, intact accessibility tree and even a
    // valid first band can all coexist with a blank content panel in WebKit.
    for (const [region, min] of Object.entries({title:1100,action:2600,metrics:650,sidebar:480})) {
      assert.ok(ink[region] >= min, nameOf(region,mode,scale) + ": " + ink[region] + " pixels");
    }
    const blue = page.getByRole("button", {name:"Blue",exact:true});
    const box = await blue.boundingBox();
    assert.ok(box);
    await page.mouse.click(box.x + box.width/2, box.y + box.height/2);
    await page.mouse.move(1,1);
    await page.waitForFunction(() => document.documentElement.style.getPropertyValue("--accent") === "#0485f7");
    assert.equal(await blue.getAttribute("aria-pressed"), "true");
    const switched = await capture(page,"blue-"+mode,scale);
    const primary = count(switched,scale,rects.action,(r,g,b)=>r<60 && g>80 && b>180);
    assert.ok(primary > 1800, "New accent did not paint after input: " + primary);
  }
  await page.setViewportSize({width:624,height:361});
  await visit("state=colorpicker-open&theme=light");
  const picker = await capture(page,"picker",scale);
  const warm = count(picker,scale,[160,40,360,240],(r,g,b)=>r>130 && g<105 && b<135);
  assert.ok(warm > 1200, "Missing ColorPicker overlay");
  await page.setViewportSize({width:1248,height:722});
  await page.waitForFunction(s => document.querySelector("#back").width === 1248*s,scale);
  const resized = await capture(page,"picker-zoom",scale);
  const enlarged = count(resized,scale*2,[160,40,360,240],(r,g,b)=>r>130 && g<105 && b<135);
  assert.ok(Math.abs(warm - enlarged) / warm < 0.05, "Resizing changed the overlay geometry");
  await page.setViewportSize({width:1200,height:800});
  await visit("category=alert-dialog-open&theme=light");
  const alert = await capture(page,"alert",scale);
  // The dialog dims the sidebar in linear light. A second canvas blending
  // in sRGB gives ~115 here. The native Metal surface reads ~177.
  const gray = count(alert,scale,[20,80,200,600],(r,g,b)=>
    r>=145 && r<200 && Math.abs(r-g)<12 && Math.abs(g-b)<12);
  console.log("Frosted backdrop",scale,gray);
  assert.ok(gray > 85000,"Inconsistent linear backdrop");
  // Chart areas are the only triangles. A renderer that skips that plane leaves lines over a bare page.
  await page.setViewportSize({width:726,height:420});
  await visit("component=areachart&theme=light");
  const area = await capture(page,"areachart",scale);
  const wash = count(area,scale,[60,120,700,300],(r,g,b)=>r>225 && r<250 && g>200 && g<232 && b>190 && b<235 && r-g>8);
  console.log("Chart area",scale,wash);
  assert.ok(wash > 30000,"The chart area did not paint: "+wash);
  await page.close();
}

function nameOf(region,mode,scale) { return mode + " " + scale + "x " + region; }

// Exercise the parent message protocol without reloading the document. Changes
// of layer, appearance, scale and viewport must all invalidate retained text.
async function catalogSweep(browser, base, scale, scenes) {
  const dir = join(evidence, "scenes-" + scale + "x");
  await mkdir(dir, {recursive:true});
  const page = await browser.newPage({
    viewport: {width:1200,height:800}, deviceScaleFactor:scale, reducedMotion:"reduce",
  });
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => {
    if (m.type() === "error" || /unavailable|Using Canvas 2D/i.test(m.text())) errors.push(m.text());
  });
  await page.goto(base + "?embed=1&category=overview&theme=light");
  await page.locator('html[data-renderer="WebGPU"]').waitFor({state:"attached"});
  let captures = 0;
  for (const scene of scenes) {
    assert.match(scene,/^(?:(?:state|focused|tile):)?[a-z][a-z0-9-]*$/);
    const [prefix, slug] = scene.split(":");
    const key = !slug ? "category" : prefix === "focused" ? "component" : prefix;
    const [width,height] = !slug ? [1200,800] : prefix === "focused" ? [726,420] : [624,361];
    if (page.viewportSize().width !== width) await page.setViewportSize({width,height});
    for (const theme of ["light", "dark"]) {
      const state = {type:"bloodheroui:set-view",[key]:slug || scene,theme};
      await page.evaluate(message => window.postMessage(message, location.origin), state);
      await page.waitForFunction(({scene,theme}) => {
        const data = document.documentElement.dataset;
        return data.scene === scene && data.theme === theme && data.motion === "rest";
      }, {scene,theme}).catch(e => { throw Error(scene + " / " + theme + ": " + e.message); });
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      const png = PNG.sync.read(await page.screenshot({
        path: join(dir,scene.replace(":","-") + "-" + theme + ".png"), scale:"device",
      }));
      assert.equal(png.width, width*scale);
      assert.equal(png.height, height*scale);
      const d = png.data;
      let mark = false;
      for (let i=4; i<d.length; i+=4) {
        if (Math.abs(d[i]-d[0])>5 || Math.abs(d[i+1]-d[1])>5 || Math.abs(d[i+2]-d[2])>5) { mark=true; break; }
      }
      assert.ok(mark, scene+" / "+theme+" is blank");
      captures++;
    }
    if (captures % 50 === 0) console.log(scale+"x",captures,"visible frames",scene);
  }
  await page.close();
  assert.equal(captures,scenes.length*2);
  console.log(scale+"x",captures,"visible browser frames across all scenes");
}

await new Promise(resolve => server.listen(0,"127.0.0.1",resolve));
let browser;
try {
  const base = "http://127.0.0.1:" + server.address().port + "/index.html";
  browser = await webkit.launch();
  for (const scale of [1,2]) await verify(browser,base,scale);
  if (process.argv[4]) {
    const {scenes} = JSON.parse(await readFile(process.argv[4],"utf8"));
    assert.equal(new Set(scenes).size,207);
    for (const scale of [1,2]) await catalogSweep(browser,base,scale,scenes);
  }
  assert.deepEqual(errors,[]);
  await writeFile(join(evidence,"report.json"),
    JSON.stringify({webkit:browser.version(),results},null,2)+"\n");
  console.log("WebKit WebGPU content, state changes, overlay and resize verified at both backing scales");
} finally {
  await browser?.close();
  server.closeAllConnections();
  server.close();
}
