import { start } from "./host.js"

const root = document.documentElement
const main = document.querySelector("main")
const stage = document.querySelector("#surface")
const loading = document.querySelector("#loading")
const fallback = document.querySelector("#fallback")
const nav = document.querySelector("nav")
const themeButton = document.querySelector("#theme")
const search = new URLSearchParams(location.search)
const embedded = search.get("embed") === "1"
const motion = matchMedia("(prefers-reduced-motion: reduce)")
const standalone = window.parent === window
const presetIds = ["blood-red","default","poracode","emerald","rose","amber","violet","cyan"]
const skin = new Set(presetIds)
const valid = value => typeof value === "string" && /^[a-z][a-z0-9-]{0,48}$/.test(value)
const validExample = value => typeof value === "string" && /^[a-z][a-z0-9-]{0,48}:[a-z0-9][a-z0-9-]{0,48}$/.test(value)
const validApp = value => typeof value === "string" && /^(hello|form|theme-switch|workspace)$/.test(value)
const validScene = value => typeof value === "string" && /^[a-z0-9][a-z0-9:-]{0,120}$/.test(value)
const APP_SIZES = { "app:hello": [460, 340], "app:form": [580, 760], "app:theme-switch": [640, 600], "app:workspace": [1040, 720] }
// A sandboxed first-party embed has an opaque origin. Bind a one-use port to
// its exact parent origin and a private URL fragment. Static same-origin apps
// can also use the window.postMessage interface below without a port.
const channel = location.hash.slice(1)
let target = null
if (!standalone && /^[a-f0-9]{32}$/.test(channel)) {
  const { port1, port2 } = new MessageChannel()
  target = port1
  port1.onmessage = event => receive(event.data)
  parent.postMessage({ type: "poraui-blood:connect", channel }, location.origin, [port2])
}
const send = (type, options = {}) => {
  if (tornDown) return
  const data = { type: "poraui-blood:" + type, ...options }
  if (target) target.postMessage(data)
  else if (!standalone) parent.postMessage(data, location.origin)
}
const selected = data => {
  if (data.ambient === "blood" || data.ambient === "flowers") return "ambient:" + data.ambient
  if (validExample(data.example)) return "example:" + data.example
  if (validApp(data.app)) return "app:" + data.app
  for (const [name, prefix] of [["component","focused:"],["tile","tile:"],["state","state:"],["category",""]]) {
    if (valid(data[name])) return prefix + (data[name] === "interop" ? "rune-kit-interop" : data[name])
  }
  return "overview"
}
let scene = selected(Object.fromEntries(search))
let dark = search.get("theme") === "dark"
let accent = skin.has(search.get("accent")) ? search.get("accent") : "default"
let focusRGB = -1
let host
let applying = false
let broken = false
let ready = false
let batchToken = 0
let pendingBatch = null
// Keep descriptive content available to screen readers without creating
// invisible buttons. Reuse DOM nodes while the semantic text is unchanged.
const descriptions = document.querySelector("#semantics")
let previousLabels = []
function describe(frame) {
  const labels = frame.labels
  const dialog = document.querySelector("#access-overlay")
  if (frame.modal) dialog?.setAttribute("aria-describedby", "semantics")
  else dialog?.removeAttribute("aria-describedby")
  for (let i=0; i<labels.length; i++) {
    const current = labels[i], old = previousLabels[i]
    if (old && old.id===current.id && old.role===current.role && old.name===current.name &&
        old.value===current.value && old.flags===current.flags) continue
    const node = document.createElement(current.role===5 ? "h2" : "div")
    node.textContent = current.name || current.value
    if (current.flags & 8) node.setAttribute("aria-disabled", "true")
    if (current.invalid) node.setAttribute("aria-invalid", "true")
    const existing = descriptions.children[i]
    if (existing) existing.replaceWith(node)
    else descriptions.appendChild(node)
  }
  while (descriptions.childElementCount>labels.length) descriptions.lastElementChild.remove()
  previousLabels = labels
}
function appearance(value) {
  dark = value
  root.dataset.theme = value ? "dark" : "light"
  themeButton.textContent = value ? "Light" : "Dark"
  nav.querySelector("a").href = "./index.html?theme=" + root.dataset.theme + "&accent=" + accent
}
function size() {
  const view = scene.includes(":") ? scene.split(":")[0] : "shell"
  root.dataset.scene = scene
  stage.dataset.mode = view
  nav.hidden = embedded || view === "shell"
  const w = main.clientWidth || 1, h = main.clientHeight || 1
  const fullAmbient = view === "ambient"
  const [baseW,baseH] = fullAmbient ? [w, h] : (APP_SIZES[scene] ?? ((view === "focused" || view === "example") ? [726,420] : view === "shell" ? [Math.max(embedded ? 1200 : 1080,w),Math.max(embedded ? 800 : 690,h)] : [624,361]))
  const scale = fullAmbient ? 1 : Math.min(w/baseW,h/baseH)
  const logicalH = fullAmbient ? h : (view === "shell" ? Math.max(baseH,h/scale) : baseH)
  const fullShell = fullAmbient || (view === "shell" && w >= baseW && h >= baseH)
  const cssW = fullShell ? w : Math.max(1, Math.round(baseW * scale))
  const cssH = fullShell ? h : Math.max(1, Math.round(logicalH * scale))
  stage.dataset.logicalWidth = String(baseW)
  stage.dataset.logicalHeight = String(logicalH)
  Object.assign(stage.style, {
    width: cssW+"px", height: cssH+"px",
    left: Math.round(Math.max(0,(w-cssW)/2))+"px", top: Math.round(Math.max(0,(h-cssH)/2))+"px",
    transform: "",
  })
  host?.resize()
}
function showFallback(error) {
  if (broken) return
  broken = true
  loading.hidden = true
  stage.hidden = true
  fallback.hidden = false
  const img = fallback.querySelector("img")
  const name = valid(scene.replaceAll(":","-")) ? scene.replaceAll(":","-") : "overview"
  img.onload = () => { img.hidden = false }
  img.src = "../snapshots/" + name + (dark ? "-dark.png" : "-light.png")
  fallback.querySelector("a").href = location.href
  send("unavailable")
  console.warn("PoraUI surface unavailable", error)
}
function apply(patch) {
  if (!host || broken) return false
  applying = true
  const prevScene = scene
  try {
    if (patch.scene && patch.scene !== scene) {
      scene = patch.scene
      size()
    }
    if (!host.configure(patch)) {
      if (scene !== prevScene) { scene = prevScene; size() }
      return false
    }
    if (patch.scene) size()
    if (typeof patch.dark === "boolean") appearance(patch.dark)
    return true
  } finally { applying = false }
}
function message(event) {
  if (event.origin !== location.origin || event.source !== parent) return
  receive(event.data)
}
async function runCaptureBatch(d) {
  const token = ++batchToken
  const batchId = d.id
  const batchDark = typeof d.dark === "boolean" ? d.dark : dark
  const batchAccent = skin.has(d.accent) ? d.accent : accent
  const scenes = d.scenes.filter(validScene)
  if (broken || tornDown) return
  if (!host || typeof host.captureBatch !== "function") {
    pendingBatch = d
    return
  }
  try {
    await document.fonts?.ready
    if (tornDown || token !== batchToken) return
    await host.captureBatch(scenes, {
      dark: batchDark,
      accent: batchAccent,
      scale: Number.isFinite(d.scale) ? Math.min(2, Math.max(1, d.scale)) : 2,
      shouldCancel: () => tornDown || token !== batchToken,
      onScene: (name, dataUrl) => send("captured", { id: batchId, scene: name, dark: batchDark, accent: batchAccent, dataUrl }),
    })
    if (!tornDown && token === batchToken) send("capture-done", { id: batchId })
  } catch (error) {
    if (!tornDown && token === batchToken) {
      console.warn("PoraUI capture batch failed", error)
      send("capture-done", { id: batchId })
    }
  }
}
function receive(d) {
  if (!d || typeof d !== "object") return
  if (d.type === "poraui-blood:resize") {
    size()
    return
  }
  if (d.type === "poraui-blood:capture-batch") {
    if (!(typeof d.id === "number" || typeof d.id === "string") || !Array.isArray(d.scenes)) return
    void runCaptureBatch(d)
    return
  }
  const patch = {}
  switch (d.type) {
    case "poraui-blood:set-theme":
      if (typeof d.dark !== "boolean") return
      patch.dark = d.dark
      break
    case "poraui-blood:set-theme-doc":
      if (skin.has(d.accent)) patch.accent = d.accent
      if (Object.hasOwn(d, "document") || Object.hasOwn(d, "doc")) {
        const input = d.document ?? d.doc
        if (!input || !(typeof input === "string" || typeof input === "object")) return
        try { patch.document = typeof input === "string" ? input : JSON.stringify(input) }
        catch { return }
        if (typeof patch.document !== "string" || patch.document.length > 4096) return
      }
      for (const k of ["dark","reset","vibrant"]) if (typeof d[k] === "boolean") patch[k] = d[k]
      for (const [k,min,max] of [["l",0,1],["c",0,0.45],["h",0,360],["radius",0,64],["borderWidth",0,8]]) {
        if (Number.isFinite(d[k])) patch[k] = Math.min(max,Math.max(min,d[k]))
      }
      break
    case "poraui-blood:set-state":
      for (const k of ["disabled","pending","invalid"]) if (typeof d[k] === "boolean") patch[k] = d[k]
      break
    case "poraui-blood:set-accent":
      if (!skin.has(d.accent)) return
      patch.accent = d.accent
      break
    case "poraui-blood:set-cursor-policy":
      if (!["auto", "default", "pointer"].includes(d.cursorPolicy)) return
      patch.cursorPolicy = d.cursorPolicy
      break
    case "poraui-blood:set-scroll-behavior":
      if (!["smooth", "instant"].includes(d.scrollBehavior)) return
      patch.scrollBehavior = d.scrollBehavior
      break
    case "poraui-blood:set-view":
      patch.scene = selected(d)
      if (d.theme === "dark" || d.theme === "light") patch.dark = d.theme === "dark"
      break
    default: return
  }
  if (!apply(patch)) return
  if (host && !broken && d.type === "poraui-blood:set-theme-doc" && Number.isSafeInteger(d.request)) {
    send("studio", {request:d.request, snapshot:host.studio()})
  }
}
appearance(dark)
size()
const observer = new ResizeObserver(size)
observer.observe(main)
const onMotion = () => apply({ reduced: motion.matches })
motion.addEventListener("change", onMotion)
let dprMedia = null
const onDprChange = () => {
  if (tornDown) return
  watchDpr()
  size()
}
function watchDpr() {
  dprMedia?.removeEventListener("change", onDprChange)
  dprMedia = matchMedia(`(resolution: ${window.devicePixelRatio || 1}dppx)`)
  dprMedia.addEventListener("change", onDprChange)
}
watchDpr()
const onFontsDone = () => {
  queueMicrotask(() => {
    if (tornDown) return
    if (document.fonts?.check?.("500 14px BloodInter")) root.dataset.font = "Inter"
    host?.repaint?.()
  })
}
document.fonts?.addEventListener?.("loadingdone", onFontsDone)
themeButton.onclick = () => apply({ dark: !dark })
window.addEventListener("message",message)
let tornDown = false
window.addEventListener("pagehide",e => {
  if (e.persisted) return
  tornDown = true
  observer.disconnect()
  motion.removeEventListener("change",onMotion)
  dprMedia?.removeEventListener("change", onDprChange)
  dprMedia = null
  document.fonts?.removeEventListener?.("loadingdone", onFontsDone)
  window.removeEventListener("message",message)
  if (target) {
    target.onmessage = null
    target.close()
    target = null
  }
  host?.()
  host = undefined
})
try {
  // Rasterize the first text atlas only after the actual UI face is ready.
  // The host can still paint with local system fonts if a font request fails.
  try {
    const loaded = await Promise.all(
      ["400", "500", "600", "700"].map(w => document.fonts.load(`${w} 14px BloodInter`))
    )
    await document.fonts.ready
    root.dataset.font = loaded.some(list => list.length > 0) ? "Inter" : "system"
  } catch {
    root.dataset.font = "system"
  }
  if (tornDown) {
    // Page tore down while waiting for fonts; avoid starting the Wasm host.
  } else {
    const initial = {scene,dark,reduced:motion.matches,accent}
    for (const k of ["disabled","pending","invalid","vibrant"]) {
      if (search.get(k) === "1") initial[k] = true
    }
    for (const k of ["l","c","h","radius","borderWidth"]) {
      if (search.has(k) && Number.isFinite(Number(search.get(k)))) initial[k] = Number(search.get(k))
    }
    if (["auto", "default", "pointer"].includes(search.get("cursorPolicy"))) initial.cursorPolicy = search.get("cursorPolicy")
    if (["smooth", "instant"].includes(search.get("scrollBehavior"))) initial.scrollBehavior = search.get("scrollBehavior")
    host = await start({
      initial, captureScroll: !embedded || !scene.includes(":"),
      onFrame(frame, renderer) {
        if (tornDown) return
        const state = frame.wakeup.kind === "now" ? "moving" : frame.wakeup.kind === "at" ? "scheduled" : "rest"
        if (root.dataset.motion !== state) root.dataset.motion = state
        describe(frame)
        if (frame.focusRGB !== focusRGB) {
          focusRGB = frame.focusRGB
          root.style.setProperty("--accent", "#" + focusRGB.toString(16).padStart(6,"0"))
        }
        const selectedAccent = presetIds[frame.preset]
        if (selectedAccent && selectedAccent !== accent) {
          accent = selectedAccent
          appearance(dark)
          if (!applying && ready) send("accent-changed", {accent})
        }
        if (frame.dark !== dark) { appearance(frame.dark); if (!applying) send("theme-changed",{dark}) }
        if (!ready) {
          ready = true
          root.dataset.renderer = renderer
          loading.hidden = true
          queueMicrotask(() => send("ready",{scene,renderer}))
        }
      },
      onError:showFallback,
    })
    if (tornDown) {
      host?.()
      host = undefined
    } else if (pendingBatch) {
      const queued = pendingBatch
      pendingBatch = null
      void runCaptureBatch(queued)
    }
  }
} catch (error) { showFallback(error) }
