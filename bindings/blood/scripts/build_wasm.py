#!/usr/bin/env python3
"""Build a zero-import ui.web application and stage the locked Blood browser runtime."""

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

from wasm_triangles import adapt_triangles

ROOT = Path(__file__).resolve().parents[1]
CACHE = Path(
    os.environ.get(
        "BLOOD_PKG_CACHE",
        Path(os.environ.get("LOCALAPPDATA", Path.home() / ".cache"))
        / "blood"
        / ("cache/v1/pkgs" if os.name == "nt" else "v1/pkgs"),
    )
)


def package(name):
    for record in (ROOT / "package.lock").read_text().split("LockedDep {")[1:]:
        if f'name: "{name}"' in record:
            digest = re.search('hash: "blake3:([0-9a-f]{64})"', record)[1]
            return CACHE / digest
    raise ValueError(f"Missing dependency {name}")


def replace(src, needle, replacement):
    if src.count(needle) != 1:
        raise ValueError(f"Blood host changed. Review adapter for {needle[:60]}")
    return src.replace(needle, replacement)


def adapt_window(src):
    src = replace(
        src,
        "export async function openWindow(bytes, width, height, reduced) {\n  const { module, instance: { exports: e } } = await WebAssembly.instantiate(bytes, {})",
        """const compiledModules = new Map()
export function compileSurfaceModule(url) {
  const key = String(url)
  let pending = compiledModules.get(key)
  if (!pending) {
    pending = (async () => {
      const res = await fetch(key)
      if (!res.ok) throw Error(`Failed to fetch ${key} (${res.status})`)
      if (typeof WebAssembly.compileStreaming === 'function') {
        try { return await WebAssembly.compileStreaming(res.clone()) } catch {}
      }
      return await WebAssembly.compile(await res.arrayBuffer())
    })().catch(err => { compiledModules.delete(key); throw err })
    compiledModules.set(key, pending)
  }
  return pending
}

export async function openWindow(bytes, width, height, reduced) {
  const isMod = bytes instanceof WebAssembly.Module
  const instantiated = await WebAssembly.instantiate(bytes, {})
  const module = isMod ? bytes : instantiated.module
  const e = (isMod ? instantiated : instantiated.instance).exports
  let lastFrameSeq = -1, lastFrameObj = null, lastMemBuf = null""",
    )
    src = replace(
        src,
        "      const flags = d.getUint8(A11Y.flags)",
        """      const flags = d.getUint8(A11Y.flags)
      const reserved = d.getUint16(A11Y.reserved, true)
      const padWord = d.getUint32(A11Y.pad, true)""",
    )
    src = replace(
        src,
        "        overlay: !!(flags & CTRL_OVERLAY),",
        """        passive: !!(reserved & 2),
        invalid: !!(flags & 64),
        multiline: !!(reserved & 1),
        textAlign: (reserved >>> 2) & 3,
        hiddenInk: !!(reserved & 16),
        pad: (reserved & 32) ? [padWord & 255, (padWord >>> 8) & 255, (padWord >>> 16) & 255, (padWord >>> 24) & 255] : null,
        rtl: !!(reserved & 64),
        overlay: !!(flags & CTRL_OVERLAY),""",
    )
    src = replace(
        src,
        "        const controls = readControls(buffer, nctrl, nnames)",
        """        const nodes = readControls(buffer, nctrl, nnames)
        const controls = nodes.filter(node => !node.passive)
        const labels = nodes.filter(node => node.passive && (!(flags & FLAG_MODAL) || node.overlay))""",
    )
    src = replace(
        src,
        "          controls,\n          surfaces,",
        "          controls, labels,\n          surfaces,",
    )
    src = replace(
        src,
        "        lastFocusRev = focusRev\n        return {\n          abi,",
        """        lastFocusRev = focusRev
        const theme = callExport(() => e.poraui_theme(handle)) >>> 0
        const cursorPolicy = (inter & 3) === 1 ? 'default' : (inter & 3) === 2 ? 'pointer' : 'auto'
        const scrollBehavior = ((inter >>> 2) & 3) === 1 ? 'instant' : 'smooth'
        lastFrameSeq = frameSeq
        lastMemBuf = buffer
        lastFrameObj = {
          abi, dark: !!(theme & 1), preset: (theme >>> 1) & 127, focusRGB: theme >>> 8, cursorPolicy, scrollBehavior, unchanged: false,""",
    )
    src = replace(
        src,
        """          runBytes: viewBytes(planes.runs, nr),
          runs,
        }
      })""",
        """          runBytes: viewBytes(planes.runs, nr),
          runs,
        }
        return lastFrameObj
      })""",
    )
    src = replace(
        src,
        "    get dead() { return dead },",
        """    get dead() { return dead },
    studio() {
      return guard(() => {
        ensurePlane(planes.input, 8192)
        const {ptr} = planes.input
        const n = callExport(() => e.poraui_studio(handle, ptr, 8192)) >>> 0
        if (!n || n > 8192) throw Error('Invalid theme response')
        return JSON.parse(decoder.decode(new Uint8Array(e.memory.buffer, ptr, n)))
      })
    },
    configure(options) {
      const payload = encoder.encode(JSON.stringify(options))
      if (payload.length > 4096) return false
      return guard(() => {
        ensurePlane(planes.input, Math.max(payload.length, 1))
        new Uint8Array(e.memory.buffer, planes.input.ptr, payload.length).set(payload)
        const ok = !!callExport(() => e.poraui_configure(handle, planes.input.ptr, payload.length))
        if (ok) { lastFrameSeq = -1; lastFrameObj = null }
        return ok
      })
    },""",
    )
    src = replace(
        src,
        "        return !!callExport(() => e.edit_surface(",
        "        lastFrameSeq = -1; lastFrameObj = null\n        return !!callExport(() => e.edit_surface(",
    )
    return replace(
        src,
        "        const wantQuads = hv.getUint32(HEADER.quads, true)",
        """        const inter = callExport(() => e.poraui_interaction(handle)) >>> 0
        const frameSeq = inter >>> 4
        if (!(flags & FLAG_QUIT) && lastFrameObj && frameSeq === lastFrameSeq && e.memory.buffer === lastMemBuf) {
          const focus = hv.getBigUint64(HEADER.focus, true)
          const deadlineNs = hv.getBigUint64(HEADER.deadlineNs, true)
          const focusRev = hv.getBigUint64(HEADER.focusRev, true)
          lastFocus = focus
          lastFocusRev = focusRev
          return { ...lastFrameObj, unchanged: true, wakeup: decodeWakeup(flags, deadlineNs), focus, focusRev }
        }
        const wantQuads = hv.getUint32(HEADER.quads, true)""",
    )


def adapt_host(src):
    src = replace(
        src,
        "import { load, renderer } from './render.js'",
        "import { load, renderer, create2d } from './render.js'",
    )
    src = replace(
        src,
        "import { openWindow } from './window.js'",
        "import { openWindow, compileSurfaceModule } from './window.js'",
    )
    src = replace(
        src,
        """export function ensureOverlayCanvases(surface, access) {
  const createdIds = []
  const placeAfter = (id, tag, ariaHidden, after) => {
    let c = document.getElementById(id)
    if (!c) {
      c = document.createElement(tag)
      c.id = id
      createdIds.push(id)
    }""",
        """export function ensureOverlayCanvases(surface, access) {
  const createdIds = []
  const scoped = surface.id !== 'surface'
  const placeAfter = (id, tag, ariaHidden, after) => {
    let c = scoped ? surface.querySelector(`[data-blood-layer="${id}"]`) : document.getElementById(id)
    if (!c) {
      c = document.createElement(tag)
      if (scoped) {
        c.dataset.bloodLayer = id
        if (id === 'access-overlay') c.dataset.bloodAccessOverlay = ''
      } else {
        c.id = id
        createdIds.push(id)
      }
    }""",
    )
    src = replace(
        src,
        """const HOST_STYLE_CSS = `@layer blood-ui-host {
  #surface { position: relative; }
  #surface > :is(canvas, #access, #access-overlay),
  :is(#access, #access-overlay) button { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  :is(#access, #access-overlay) button { margin: 0; background: none; border: 0; padding: 0; color: transparent; border-radius: 6px; }
  :is(#access, #access-overlay) button:focus-visible { outline: 1.5px solid #dee2e7; outline-offset: -5px; border-radius: 12px; }
  :is(#access, #access-overlay) input { position: absolute; top: 0; left: 0; margin: 0; pointer-events: auto; user-select: text; touch-action: auto; background: transparent; border: 0; padding: 0 10px; font: 13px system-ui; color: #efeff1; caret-color: #b9d5ff; border-radius: 6px; min-width: 0; box-sizing: border-box; outline: none; }
  :is(#access, #access-overlay):not(.blood-focus) input:focus-visible,
  :is(#access, #access-overlay).no-shapes input:focus-visible { outline: 1.5px solid #dee2e7; outline-offset: 2px; }
  @media (forced-colors: none) {
    :is(#access, #access-overlay).blood-focus:not(.no-shapes) button:focus-visible { outline: none; }
  }
  @media (forced-colors: active) {
    :is(#access, #access-overlay) input:focus { outline: 2px solid Highlight; }
  }
  :is(#access, #access-overlay).pointer-focus :is(input, button):focus { outline: none; }
  .blood-ui-sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; border: 0; pointer-events: none; }
}`""",
        """const HOST_STYLE_CSS = `@layer blood-ui-host {
  :is(#surface, [data-blood-surface]) { position: relative; width: 100%; height: 100%; outline: none; touch-action: none; user-select: none; }
  :is(#surface, [data-blood-surface]) > :is(canvas, #access, #access-overlay, [data-blood-access], [data-blood-access-overlay]),
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]) button { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]) button { margin: 0; background: none; border: 0; padding: 0; color: transparent; border-radius: 6px; }
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]) button:focus-visible { outline: 1.5px solid #dee2e7; outline-offset: -5px; border-radius: 12px; }
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]) :is(input, textarea) { position: absolute; top: 0; left: 0; margin: 0; pointer-events: auto; user-select: text; touch-action: auto; cursor: text; background: transparent; border: 0; padding: 0 10px; font: 14px BloodInter,system-ui,sans-serif; color: var(--blood-field-ink, #efeff1); caret-color: var(--blood-field-caret, #b9d5ff); border-radius: 6px; min-width: 0; box-sizing: border-box; outline: none; resize: none; }
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]) :is(input, textarea):disabled { cursor: default; }
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]) :is(input, textarea)[data-hidden-ink="1"] { color: transparent !important; caret-color: transparent !important; }
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]):not(.blood-focus) :is(input, textarea):focus-visible,
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]).no-shapes :is(input, textarea):focus-visible { outline: 1.5px solid #dee2e7; outline-offset: 2px; }
  @media (forced-colors: none) {
    :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]).blood-focus:not(.no-shapes) button:focus-visible { outline: none; }
  }
  @media (forced-colors: active) {
    :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]) :is(input, textarea):focus { outline: 2px solid Highlight; }
  }
  :is(#access, #access-overlay, [data-blood-access], [data-blood-access-overlay]).pointer-focus :is(input, textarea, button):focus { outline: none; }
  .blood-ui-sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; border: 0; pointer-events: none; }
}`""",
    )
    src = replace(
        src,
        """export async function start(opts = {}) {
  const surface = el('surface'), access = el('access'), back = el('back'), labelsEl = el('labels')
  const missing = [
    ['#surface', surface],
    ['#access', access],
    ['#back', back],
    ['#labels', labelsEl],
  ].filter(([, node]) => !node).map(([id]) => id)
  if (missing.length) {
    throw Error(`Missing required surface element: ${missing.join(', ')}`)
  }""",
        """const liveRegionRefs = new WeakMap()
function acquireLiveRegions(surface) {
  const doc = typeof document !== 'undefined' ? document : null
  if (!doc) return { polite: null, assertive: null, release: () => {} }
  let st = liveRegionRefs.get(doc)
  if (!st) {
    const live = ensureLiveRegions(surface)
    st = { refs: 0, polite: live.polite, assertive: live.assertive, createdIds: live.createdIds }
    liveRegionRefs.set(doc, st)
  }
  st.refs++
  let done = false
  return {
    polite: st.polite,
    assertive: st.assertive,
    release: () => {
      if (done) return
      done = true
      st.refs = Math.max(0, st.refs - 1)
      if (st.refs === 0) {
        for (const id of st.createdIds) doc.getElementById(id)?.remove()
        liveRegionRefs.delete(doc)
      }
    },
  }
}

function resolveCursor(frame, lx, ly, w, h, policy) {
  if (!frame || lx === null || ly === null) return ''
  const ctrls = frame.controls
  if (!ctrls || !ctrls.length) return ''
  const match = wantOverlay => {
    for (let i = ctrls.length - 1; i >= 0; i--) {
      const c = ctrls[i]
      if (!!c.overlay !== wantOverlay) continue
      const r = c.rect
      if (!r || lx < r[0] || lx > r[0] + r[2] || ly < r[1] || ly > r[1] + r[3]) continue
      if (wantOverlay && r[2] >= w - 2 && r[3] >= h - 2 && c.role === ROLE.button) continue
      return c
    }
    return null
  }
  const hit = match(true) ?? (!frame.modal ? match(false) : null)
  if (!hit) return ''
  if (hit.flags & A11Y_FLAG.disabled) return 'default'
  if (hit.role === ROLE.textField) return 'text'
  const interactive = hit.role === ROLE.button || hit.role === ROLE.switch ||
    hit.role === ROLE.listItem || !!(hit.flags & A11Y_FLAG.selectable)
  if (!interactive) return 'default'
  return policy === 'default' ? 'default' : 'pointer'
}

let tileUi = null, tileQueue = Promise.resolve(), tileNow = 0
const TILE_CAP_SIZES = { 'app:hello': [460, 340], 'app:form': [580, 760], 'app:theme-switch': [640, 600], 'app:workspace': [1040, 720] }
const tileSizeFor = scene => TILE_CAP_SIZES[scene] ?? ((scene.startsWith('tile:') || scene.startsWith('state:')) ? [624, 361] : [726, 420])
export function paintTile(canvas, { scene, dark = true, accent = 'default-blue', scale = 2, wasmUrl } = {}) {
  const run = async () => {
    if (!canvas || !canvas.isConnected) return false
    const mod = await compileSurfaceModule(wasmUrl ?? new URL('surface.wasm', import.meta.url).href)
    if (!canvas.isConnected) return false
    if (!tileUi || tileUi.dead) tileUi = await openWindow(mod, 624, 361, true)
    if (!tileUi.configure({ scene, dark, accent, reduced: true })) return false
    const [tw, th] = tileSizeFor(scene)
    const capScale = Number.isFinite(scale) ? Math.min(2, Math.max(1, scale)) : 2
    tileNow += 16.66667
    let frame = tileUi.step(tileNow, ev.resize, 0, tw * 16, th * 16)
    for (let i = 0; i < 24 && frame.wakeup.kind === 'now'; i++) {
      tileNow += 16.66667
      frame = tileUi.step(tileNow, 0, 0, 0, 0)
    }
    if (!canvas.isConnected) return false
    const draw = create2d(canvas)
    try { draw(frame, tw, th, capScale) } finally { draw.destroy?.() }
    return true
  }
  const job = tileQueue.then(run, run)
  tileQueue = job.catch(() => {})
  return job
}

export async function start(opts = {}) {
  let surface, access, back, labelsEl, ownsSurface = false
  if (opts?.container) {
    ownsSurface = true
    surface = document.createElement('div')
    surface.dataset.bloodSurface = ''
    surface.tabIndex = 0
    if (opts.logicalWidth) surface.dataset.logicalWidth = String(opts.logicalWidth)
    if (opts.logicalHeight) surface.dataset.logicalHeight = String(opts.logicalHeight)
    back = document.createElement('canvas')
    back.dataset.bloodLayer = 'back'
    back.setAttribute('aria-hidden', 'true')
    labelsEl = document.createElement('canvas')
    labelsEl.dataset.bloodLayer = 'labels'
    labelsEl.setAttribute('aria-hidden', 'true')
    access = document.createElement('div')
    access.dataset.bloodAccess = ''
    surface.append(back, labelsEl, access)
    opts.container.replaceChildren(surface)
  } else {
    surface = el('surface'); access = el('access'); back = el('back'); labelsEl = el('labels')
    const missing = [
      ['#surface', surface],
      ['#access', access],
      ['#back', back],
      ['#labels', labelsEl],
    ].filter(([, node]) => !node).map(([id]) => id)
    if (missing.length) {
      throw Error(`Missing required surface element: ${missing.join(', ')}`)
    }
  }""",
    )
    src = replace(
        src,
        """  let releaseHostStyle = () => {}
  let createdLiveIds = []
  let announcer = createAnnouncer(null, null)
  const removeCreatedOverlays = () => {
    announcer.destroy()
    for (const id of createdOverlayIds) el(id)?.remove()
    for (const id of createdLiveIds) el(id)?.remove()
    releaseHostStyle()
  }
  try {
    releaseHostStyle = ensureHostStyle()
    const live = ensureLiveRegions(surface)
    createdLiveIds = live.createdIds
    announcer = createAnnouncer(live.polite, live.assertive)
  } catch (err) {
    removeCreatedOverlays()
    throw err
  }""",
        """  let releaseHostStyle = () => {}
  let releaseLive = () => {}
  let announcer = createAnnouncer(null, null)
  const removeCreatedOverlays = () => {
    announcer.destroy()
    for (const id of createdOverlayIds) el(id)?.remove()
    releaseLive()
    releaseHostStyle()
    if (ownsSurface) surface.remove()
  }
  try {
    releaseHostStyle = ensureHostStyle()
    const live = acquireLiveRegions(surface)
    releaseLive = live.release
    announcer = createAnnouncer(live.polite, live.assertive)
  } catch (err) {
    removeCreatedOverlays()
    throw err
  }""",
    )
    src = replace(
        src,
        "    load('surface.wasm').then(r => r.arrayBuffer()),",
        "    compileSurfaceModule(opts?.wasmUrl ?? new URL('surface.wasm', import.meta.url).href),",
    )
    src = replace(
        src,
        """  let showShapes = el('back-toggle')?.checked !== false, showLabels = el('labels-toggle')?.checked !== false, lastInterleaved = false
  function applyShapesVis() {
    const vis = showShapes ? 'visible' : 'hidden'
    const backEl = el('back')
    if (backEl) backEl.style.visibility = vis
    const ov = el('overlay')
    if (ov) ov.style.visibility = vis
    access.classList.toggle('no-shapes', !showShapes)
    accessOverlay.classList.toggle('no-shapes', !showShapes)
  }
  function applyLabelsVis() {
    const vis = showLabels ? 'visible' : 'hidden'
    const lbl = el('labels')
    if (lbl) lbl.style.visibility = vis
    const ovl = el('overlay-labels')
    if (ovl) ovl.style.visibility = vis
  }""",
        """  const standaloneControls = opts?.standaloneControls !== false && !ownsSurface
  let showShapes = standaloneControls ? el('back-toggle')?.checked !== false : true
  let showLabels = standaloneControls ? el('labels-toggle')?.checked !== false : true
    let lastInterleaved = false, paused = false, pendingWake = false, cachedBox = null
  let lastPointerLx = null, lastPointerLy = null, appliedCursor = ''
  const invalidateBox = () => { cachedBox = null }
  const isSuspended = () => paused || (typeof document !== 'undefined' && document.visibilityState === 'hidden')
  const updateCursor = frame => {
    const policy = opts?.cursorPolicy ?? frame?.cursorPolicy ?? 'auto'
    const next = resolveCursor(frame ?? lastFrame, lastPointerLx, lastPointerLy, width, height, policy)
    if (next !== appliedCursor) { appliedCursor = next; surface.style.cursor = next }
  }
  // Fields are real inputs over the canvas, so they need the theme's own text and focus colors.
  let fieldInk = ''
  const paintFieldInk = frame => {
    const ink = frame.dark ? '#fcfcfc' : '#18181b', caret = '#' + (frame.focusRGB >>> 0).toString(16).padStart(6, '0')
    if (ink + caret === fieldInk) return
    fieldInk = ink + caret
    surface.style.setProperty('--blood-field-ink', ink)
    surface.style.setProperty('--blood-field-caret', caret)
  }
  function applyShapesVis() {
    const vis = showShapes ? 'visible' : 'hidden'
    if (back) back.style.visibility = vis
    if (overlayBack) overlayBack.style.visibility = vis
    access.classList.toggle('no-shapes', !showShapes)
    accessOverlay.classList.toggle('no-shapes', !showShapes)
  }
  function applyLabelsVis() {
    const vis = showLabels ? 'visible' : 'hidden'
    if (labelsEl) labelsEl.style.visibility = vis
    if (overlayLabels) overlayLabels.style.visibility = vis
  }""",
    )
    # Keep Blood's public ABI, clock, pointer queue, text and IME algorithms.
    src = replace(
        src,
        "  let scale = 1, serial = 0, sendSeq = 0, raf = 0, timer = 0, pointer = null, pointerCaptured = false",
        "  let scale = 1, viewX = 1, viewY = 1, backW = 0, backH = 0, serial = 0, sendSeq = 0, raf = 0, timer = 0, pointer = null, pointerCaptured = false",
    )
    src = replace(
        src,
        "    ui = await openWindow(bytes, posFinite(surface.clientWidth), height, matchMedia('(prefers-reduced-motion: reduce)').matches)",
        "    ui = await openWindow(bytes, posFinite(Number(surface.dataset?.logicalWidth)) || posFinite(surface.clientWidth), fixedHeight || posFinite(Number(surface.dataset?.logicalHeight)) || height, matchMedia('(prefers-reduced-motion: reduce)').matches)",
    )
    src = replace(
        src,
        "    const nextS = Math.min(rawDpr || 1, 3)",
        """    const cssW = nextW
    const cssH = nextH
    const dispW = posFinite(surface.getBoundingClientRect().width) || cssW
    const dispH = posFinite(surface.getBoundingClientRect().height) || cssH
    const logicalW = posFinite(Number(surface.dataset?.logicalWidth)) || cssW
    const logicalH = fixedHeight || posFinite(Number(surface.dataset?.logicalHeight)) || cssH
    const nextViewX = logicalW > 0 ? dispW / logicalW : 1
    const nextViewY = logicalH > 0 ? dispH / logicalH : 1
    const zoom = Math.max(nextViewX, nextViewY)
    const cap = Math.min(8192 / Math.max(1, logicalW, logicalH),
      Math.sqrt(8388608 / Math.max(1, logicalW * logicalH)))
    const nextS = Math.min((rawDpr || 1) * zoom, cap)""",
    )
    src = replace(
        src,
        """    if (!nextW || !nextH || (nextW === width && nextH === height && nextS === scale)) return
    width = nextW
    height = nextH
    scale = nextS
    for (const canvas of surface.querySelectorAll('canvas')) {
      canvas.width = Math.round(width * scale)
      canvas.height = Math.round(height * scale)
    }""",
        """    const nextBW = ((rawDpr || 1) * zoom <= cap) ? Math.max(1, Math.round(dispW * (rawDpr || 1))) : Math.max(1, Math.round(logicalW * nextS))
    const nextBH = ((rawDpr || 1) * zoom <= cap) ? Math.max(1, Math.round(dispH * (rawDpr || 1))) : Math.max(1, Math.round(logicalH * nextS))
    if (!logicalW || !logicalH || (logicalW === width && logicalH === height && nextS === scale &&
        nextViewX === viewX && nextViewY === viewY && nextBW === backW && nextBH === backH)) return
    width = logicalW
    height = logicalH
    scale = nextS
    viewX = nextViewX
    viewY = nextViewY
    backW = nextBW
    backH = nextBH
    for (const canvas of surface.querySelectorAll('canvas')) {
      canvas.width = nextBW
      canvas.height = nextBH
    }""",
    )
    src = replace(
        src,
        "if (typeof document !== 'undefined' && document.getElementById('surface')) {\n  start().catch(fail)\n}",
        "",
    )
    src = replace(
        src,
        """    listen(el('back-toggle'), 'change', e => {
      showShapes = !!e.target.checked
      applyShapesVis()
      repaintIfInterleaved()
    })
    listen(el('labels-toggle'), 'change', e => {
      showLabels = !!e.target.checked
      applyLabelsVis()
      repaintIfInterleaved()
    })
    showShapes = el('back-toggle')?.checked !== false
    showLabels = el('labels-toggle')?.checked !== false
    listen(el('inspect'), 'change', e => {
      access.classList.toggle('inspect', e.target.checked)
      accessOverlay.classList.toggle('inspect', e.target.checked)
    })""",
        """    if (standaloneControls) {
      listen(el('back-toggle'), 'change', e => {
        showShapes = !!e.target.checked
        applyShapesVis()
        repaintIfInterleaved()
      })
      listen(el('labels-toggle'), 'change', e => {
        showLabels = !!e.target.checked
        applyLabelsVis()
        repaintIfInterleaved()
      })
      showShapes = el('back-toggle')?.checked !== false
      showLabels = el('labels-toggle')?.checked !== false
      listen(el('inspect'), 'change', e => {
        access.classList.toggle('inspect', e.target.checked)
        accessOverlay.classList.toggle('inspect', e.target.checked)
      })
    }""",
    )
    src = replace(
        src,
        "    teardown.announce = announcer.announce",
        """    teardown.announce = announcer.announce
    teardown.surface = surface
    teardown.resize = resize
    teardown.setPaused = next => {
      const want = !!next
      if (paused === want) return
      paused = want
      if (paused) {
        if (raf) { cancelAnimationFrame(raf); raf = 0; pendingWake = true }
      } else if (pendingWake && !isSuspended() && !tornDown && !ui.dead) {
        pendingWake = false
        send()
      }
    }
    if (typeof document !== 'undefined') {
      listen(document, 'visibilitychange', () => {
        if (isSuspended()) {
          if (raf) { cancelAnimationFrame(raf); raf = 0; pendingWake = true }
        } else if (pendingWake && !tornDown && !ui.dead) {
          pendingWake = false
          send()
        }
      })
    }
    listen(window, 'scroll', invalidateBox, { capture: true, passive: true })
    listen(surface, 'pointerenter', invalidateBox)
    teardown.repaint = () => {
      if (tornDown || ui.dead || !lastFrame || !(width > 0 && height > 0)) return
      try { paint(lastFrame) } catch (err) { failRuntime(err) }
    }
    teardown.studio = () => ui.studio()
    teardown.configure = options => {
      stopWheelSmooth()
      if (tornDown || ui.dead || !ui.configure(options)) return false
      return !!send()
    }
    // Keep one dedicated offscreen handle for example/tile/app captures so live WebGPU state is never disturbed.
    let capUi = null, capCanvas = null, capDraw = null, capNow = 0
    const CAP_SIZES = { 'app:hello': [460, 340], 'app:form': [580, 760], 'app:theme-switch': [640, 600], 'app:workspace': [1040, 720] }
    const captureSizeFor = scene => CAP_SIZES[scene] ?? ((scene.startsWith('tile:') || scene.startsWith('state:')) ? [624, 361] : [726, 420])
    const closeCapture = () => {
      try { capUi?.close() } catch {}
      capUi = null
      capDraw?.destroy?.()
      capDraw = null
      if (capCanvas) { capCanvas.width = capCanvas.height = 0; capCanvas.remove?.(); capCanvas = null }
    }
    cleanups.push(closeCapture)
    const ensureCapture = async () => {
      if (tornDown) return null
      if (!capUi || capUi.dead) {
        capUi = await openWindow(bytes, 726, 420, true)
        if (tornDown) { closeCapture(); return null }
        capCanvas = document.createElement('canvas')
        if (typeof document !== 'undefined' && document.body) {
          capCanvas.style.display = 'none'
          capCanvas.setAttribute('aria-hidden', 'true')
          document.body.appendChild(capCanvas)
        }
        capCanvas.width = 726 * 2
        capCanvas.height = 420 * 2
        capDraw = create2d(capCanvas)
      }
      return true
    }
    teardown.captureBatch = async (scenes, { dark, accent, scale = 2, shouldCancel, onScene }) => {
      if (shouldCancel?.() || !(await ensureCapture())) return
      const capScale = Number.isFinite(scale) ? Math.min(2, Math.max(1, scale)) : 2
      for (const scene of scenes) {
        if (tornDown || shouldCancel?.()) return
        if (!capUi.configure({ scene, dark, accent, reduced: true })) continue
        const [capW, capH] = captureSizeFor(scene)
        capNow += 16.66667
        let frame = capUi.step(capNow, ev.resize, 0, capW * 16, capH * 16)
        for (let i = 0; i < 24 && frame.wakeup.kind === 'now'; i++) {
          capNow += 16.66667
          frame = capUi.step(capNow, 0, 0, 0, 0)
        }
        capDraw(frame, capW, capH, capScale)
        onScene?.(scene, capCanvas.toDataURL('image/png'))
        await new Promise(resolve => setTimeout(resolve, 0))
      }
    }
    if (opts.initial && !ui.configure(opts.initial)) throw Error('Unsupported gallery configuration')""",
    )
    src = replace(
        src,
        """    const mySeq = ++sendSeq
    let frame
    lastFrame = null
    lastInterleaved = false
    try {
      let preQuit = false
      if (type === ev.down) {
        bloodPointerMode = true
        blurredSinceInput = false
      } else if (type === ev.key) {
        lastInputWasPointer = false
        bloodPointerMode = false
        blurredSinceInput = false
      } else if (type === ev.access && mods === focus && syncFocusKeyMode && bloodPointerMode
          && (a !== 0 || b !== 0)) {
        // Post-blur keyboard focus (such as address-bar Tab with no keydown) drops JS
        // pointer mode inside onfocus; sync Blood's last_was_pointer before focusing.
        bloodPointerMode = false
        frame = ui.step(now, ev.key, 0, 0, 0)
        preQuit = !!frame.quit
      }
      lastStepNow = now
      if (!preQuit) frame = ui.step(now, type, mods, a, b)
      if (frame.quit) {
        setText('status', 'Closed')
        setText('counter', `${++serial} · closed`)
        teardown()
        return null
      }
      lastFrame = frame
      frame.pointerFocus = lastInputWasPointer
      paint(frame)
      sync(frame, type === ev.down)
    } catch (err) {
      failRuntime(err, serial === 0)
      return null
    }
    if (tornDown || ui.dead) return null
    if (sendSeq !== mySeq) return lastFrame
    const state = frame.wakeup.kind === 'now' ? 'moving' : frame.wakeup.kind === 'at' ? 'waiting' : 'at rest'
    setText('counter', `${++serial} · ${state}`)
    setText('stats', `${frame.count} shapes · ${frame.runs.length} labels · ${frame.controls.length} HTML controls`)
    clearSchedule()
    if (frame.wakeup.kind === 'now') {
      raf = requestAnimationFrame(() => { raf = 0; send() })
    } else if (frame.wakeup.kind === 'at') {""",
        """    const mySeq = ++sendSeq
    const prevFrame = lastFrame
    const prevInterleaved = lastInterleaved
    const prevPointerFocus = prevFrame ? !!prevFrame.pointerFocus : null
    let frame
    lastFrame = null
    lastInterleaved = false
    try {
      let preQuit = false
      if (type === ev.down) {
        bloodPointerMode = true
        blurredSinceInput = false
      } else if (type === ev.key) {
        if (a !== 27) lastInputWasPointer = false
        bloodPointerMode = false
        blurredSinceInput = false
      } else if (type === ev.access && mods === focus && syncFocusKeyMode && bloodPointerMode
          && (a !== 0 || b !== 0)) {
        // Post-blur keyboard focus (such as address-bar Tab with no keydown) drops JS
        // pointer mode inside onfocus; sync Blood's last_was_pointer before focusing.
        bloodPointerMode = false
        frame = ui.step(now, ev.key, 0, 0, 0)
        preQuit = !!frame.quit
      }
      lastStepNow = now
      if (!preQuit) frame = ui.step(now, type, mods, a, b)
      if (frame.quit) {
        setText('status', 'Closed')
        setText('counter', `${++serial} · closed`)
        teardown()
        return null
      }
      lastFrame = frame
      frame.pointerFocus = lastInputWasPointer
      const sameFrame = !!frame.unchanged && prevFrame !== null && type !== ev.down && type !== ev.resize && prevPointerFocus === lastInputWasPointer
      if (sameFrame) {
        lastInterleaved = prevInterleaved
      } else {
        paint(frame)
        sync(frame, type === ev.down)
      }
      updateCursor(frame)
      paintFieldInk(frame)
      opts.onFrame?.(frame, kind)
    } catch (err) {
      failRuntime(err, serial === 0)
      return null
    }
    if (tornDown || ui.dead) return null
    if (sendSeq !== mySeq) return lastFrame
    if (standaloneControls) {
      const state = frame.wakeup.kind === 'now' ? 'moving' : frame.wakeup.kind === 'at' ? 'waiting' : 'at rest'
      setText('counter', `${++serial} · ${state}`)
      setText('stats', `${frame.count} shapes · ${frame.runs.length} labels · ${frame.controls.length} HTML controls`)
    } else {
      ++serial
    }
    clearSchedule()
    if (frame.wakeup.kind === 'now') {
      if (isSuspended()) pendingWake = true
      else raf = requestAnimationFrame(() => { raf = 0; send() })
    } else if (frame.wakeup.kind === 'at') {""",
    )
    src = replace(
        src,
        """    const after = send(ev.scroll, 0, sx, sy, now)
    if (!after) return false
    return captureScroll || (before !== null && frameDigest(after) !== before)""",
        """    const after = send(ev.scroll, 0, sx, sy, now)
    if (!after) return false
    if (after.unchanged) return captureScroll
    return captureScroll || (before !== null && frameDigest(after) !== before)""",
    )
    src = replace(
        src,
        """  function readPoint(e) {
    const box = surface.getBoundingClientRect()
    const bw = posFinite(box?.width)
    const bh = posFinite(box?.height)
    if (!bw || !bh) return null
    const x = Math.round(16 * (e.clientX - box.left) * width / bw)
    const y = Math.round(16 * (e.clientY - box.top) * height / bh)
    return Number.isFinite(x) && Number.isFinite(y) ? [x, y] : null
  }""",
        """  function readPoint(e) {
    const box = cachedBox ?? (cachedBox = surface.getBoundingClientRect())
    const bw = posFinite(box?.width)
    const bh = posFinite(box?.height)
    if (!bw || !bh) { cachedBox = null; return null }
    const x = Math.round(16 * (e.clientX - box.left) * width / bw)
    const y = Math.round(16 * (e.clientY - box.top) * height / bh)
    return Number.isFinite(x) && Number.isFinite(y) ? [x, y] : null
  }""",
    )
    src = replace(
        src,
        "  function resize() {\n    if (tornDown || ui.dead) return",
        "  function resize() {\n    cachedBox = null\n    if (tornDown || ui.dead) return",
    )
    src = replace(
        src,
        """    listen(surface, 'pointermove', e => {
      if (isInputElement(e.target)) return
      if (e.isPrimary && (pointer === null || e.pointerId === pointer)) point(ev.move, e)
    })
    listen(surface, 'pointerup', onPointerUp)
    listen(surface, 'pointerleave', () => { if (pointer === null) send(ev.move, 0, -16, -16) })""",
        """    let pendingMove = null, moveRaf = 0, lastMoveNow = 0
    const cancelMove = () => {
      if (moveRaf) { cancelAnimationFrame(moveRaf); moveRaf = 0 }
      pendingMove = null
    }
    const flushMove = () => {
      if (moveRaf) { cancelAnimationFrame(moveRaf); moveRaf = 0 }
      if (!pendingMove || tornDown || ui.dead) { pendingMove = null; return }
      const pt = pendingMove
      pendingMove = null
      lastMoveNow = performance.now()
      send(ev.move, 0, pt[0], pt[1])
    }
    cleanups.push(cancelMove)
    listen(surface, 'pointerdown', flushMove, { capture: true })
    listen(surface, 'pointerup', flushMove, { capture: true })
    listen(surface, 'wheel', flushMove, { capture: true, passive: true })
    listen(surface, 'pointermove', e => {
      const pt = readPoint(e)
      if (!pt) return
      lastPointerLx = pt[0] / 16
      lastPointerLy = pt[1] / 16
      if (isInputElement(e.target)) { cancelMove(); updateCursor(lastFrame); return }
      if (e.isPrimary && (pointer === null || e.pointerId === pointer)) {
        const now = performance.now()
        if (!moveRaf && now - lastMoveNow >= 15) {
          lastMoveNow = now
          send(ev.move, 0, pt[0], pt[1])
        } else {
          pendingMove = pt
          if (!moveRaf) moveRaf = requestAnimationFrame(flushMove)
        }
      } else {
        updateCursor(lastFrame)
      }
    })
    listen(surface, 'pointerup', onPointerUp)
    listen(surface, 'pointerleave', () => {
      cancelMove()
      lastPointerLx = lastPointerLy = null
      if (appliedCursor) { appliedCursor = ''; surface.style.cursor = '' }
      if (pointer === null) send(ev.move, 0, -16, -16)
    })""",
    )
    src = replace(src, "function dispatchScroll(movePt, sx, sy) {", "function dispatchScroll(movePt, sx, sy, mods = 0) {")
    src = replace(src, "send(ev.scroll, 0, sx, sy, now)", "send(ev.scroll, mods, sx, sy, now)")
    src = replace(
        src,
        """    listen(surface, 'wheel', e => {
      if (tornDown || ui.dead || e.defaultPrevented || e.ctrlKey || e.metaKey) return
      if (!Number.isFinite(e.deltaX) || !Number.isFinite(e.deltaY)) return
      const mult = e.deltaMode === 1 ? 24 : e.deltaMode === 2 ? (height || 600) : 1
      // EV_SCROLL uses content-motion sign (+a content right, +b content down); DOM wheel is viewport-offset.
      const dx = -e.deltaX * mult
      const dy = -e.deltaY * mult
      if (!Number.isFinite(dx) || !Number.isFinite(dy)) return
      const sx = clampI32(dx * 16)
      const sy = clampI32(dy * 16)
      if ((dx === 0 && dy === 0) || (sx === 0 && sy === 0)) return
      if (dispatchScroll(readPoint(e), sx, sy)) e.preventDefault()
    }, { passive: false })""",
        """    let wheelRemX = 0, wheelRemY = 0, wheelFracX = 0, wheelFracY = 0
    let wheelRaf = 0, wheelLastNow = 0, lastWheelTs = 0, wheelPt = [0, 0], wheelMods = 0
    const stopWheelSmooth = () => {
      if (wheelRaf) { cancelAnimationFrame(wheelRaf); wheelRaf = 0 }
      wheelRemX = wheelRemY = wheelFracX = wheelFracY = 0
    }
    cleanups.push(stopWheelSmooth)
    const tickWheelSmooth = now => {
      wheelRaf = 0
      if (tornDown || ui.dead) { stopWheelSmooth(); return }
      const dt = Math.min(32, Math.max(1, wheelLastNow ? now - wheelLastNow : 16.6667))
      wheelLastNow = now
      const alpha = 1 - Math.exp(-dt / 55)
      const stepX = Math.abs(wheelRemX) < 0.35 ? wheelRemX : wheelRemX * alpha
      const stepY = Math.abs(wheelRemY) < 0.35 ? wheelRemY : wheelRemY * alpha
      const rawSx = stepX * 16 + wheelFracX
      const rawSy = stepY * 16 + wheelFracY
      const sx = clampI32(Math.trunc(rawSx))
      const sy = clampI32(Math.trunc(rawSy))
      wheelFracX = rawSx - sx
      wheelFracY = rawSy - sy
      wheelRemX -= sx / 16
      wheelRemY -= sy / 16
      if (sx !== 0 || sy !== 0) {
        if (!dispatchScroll(wheelPt, sx, sy, wheelMods)) { stopWheelSmooth(); return }
      }
      if (Math.abs(wheelRemX) >= 0.06 || Math.abs(wheelRemY) >= 0.06) {
        wheelRaf = requestAnimationFrame(tickWheelSmooth)
      } else {
        stopWheelSmooth()
      }
    }
    listen(surface, 'pointerdown', stopWheelSmooth, { capture: true })
    listen(surface, 'wheel', e => {
      if (tornDown || ui.dead || e.defaultPrevented || e.ctrlKey || e.metaKey) return
      if (!Number.isFinite(e.deltaX) || !Number.isFinite(e.deltaY)) return
      const mult = e.deltaMode === 1 ? 24 : e.deltaMode === 2 ? (height || 600) : 1
      // EV_SCROLL uses content-motion sign (+a content right, +b content down); DOM wheel is viewport-offset.
      const dx = -e.deltaX * mult
      const dy = -e.deltaY * mult
      if (!Number.isFinite(dx) || !Number.isFinite(dy)) return
      if (dx === 0 && dy === 0) return
      const pt = readPoint(e)
      // Charts zoom on Option or Alt with the wheel. Control and Command stay with the browser's page zoom.
      const mods = e.altKey ? 4 : 0
      if (mods !== wheelMods) stopWheelSmooth()
      const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches
      const policy = opts?.scrollBehavior ?? lastFrame?.scrollBehavior ?? 'smooth'
      const gap = e.timeStamp - lastWheelTs
      lastWheelTs = e.timeStamp
      const discrete = policy !== 'instant' && !reduced && (
        e.deltaMode !== 0 ||
        (e.deltaX === 0 && Math.abs(e.deltaY) >= 40 && (gap > 32 || Math.abs(e.deltaY) % 40 === 0 || Math.abs(e.deltaY) % 50 === 0))
      )
      if (!discrete) {
        stopWheelSmooth()
        const sx = clampI32(dx * 16), sy = clampI32(dy * 16)
        if ((sx !== 0 || sy !== 0) && dispatchScroll(pt, sx, sy, mods)) e.preventDefault()
        return
      }
      if (wheelRemY !== 0 && Math.sign(dy) !== Math.sign(wheelRemY)) { wheelRemY = 0; wheelFracY = 0 }
      if (wheelRemX !== 0 && Math.sign(dx) !== Math.sign(wheelRemX)) { wheelRemX = 0; wheelFracX = 0 }
      const firstDx = dx === 0 ? 0 : Math.sign(dx) * Math.min(Math.abs(dx), Math.max(1, Math.abs(dx) * 0.18))
      const firstDy = dy === 0 ? 0 : Math.sign(dy) * Math.min(Math.abs(dy), Math.max(1, Math.abs(dy) * 0.18))
      const fsx = clampI32(Math.round(firstDx * 16)), fsy = clampI32(Math.round(firstDy * 16))
      if (!dispatchScroll(pt, fsx, fsy, mods)) { stopWheelSmooth(); return }
      e.preventDefault()
      wheelPt = pt
      wheelMods = mods
      wheelRemX += dx - fsx / 16
      wheelRemY += dy - fsy / 16
      if (!wheelRaf && (Math.abs(wheelRemX) >= 0.06 || Math.abs(wheelRemY) >= 0.06)) {
        wheelLastNow = performance.now()
        wheelRaf = requestAnimationFrame(tickWheelSmooth)
      }
    }, { passive: false })""",
    )
    src = replace(src, "    fail(err)\n", "    opts.onError?.(err)\n    fail(err)\n")
    src = replace(
        src,
        "const keyCode = key => key === 'Enter' ? 13",
        """const navCodes = Object.freeze({ ArrowUp:63232, ArrowDown:63233, ArrowLeft:63234, ArrowRight:63235, Home:63273, End:63275, PageUp:63276, PageDown:63277 })
const keyCode = key => Object.hasOwn(navCodes, key) ? navCodes[key] : key === 'Enter' ? 13""",
    )
    src = replace(
        src,
        "      if (isTextTarget(e.target)) { syncKeyMode(); return }",
        """      if (isTextTarget(e.target)) {
        if (isNodeComposing(e.target) || e.keyCode === 229) return
        if (inSurface(e.target) && isInputElement(e.target) && e.target.tagName !== 'TEXTAREA' && ['ArrowDown','ArrowUp','Enter'].includes(e.key)) {
          e.preventDefault()
          send(ev.key, e.shiftKey ? 2 : 0, keyCode(e.key))
          return
        }
        syncKeyMode()
        return
      }""",
    )
    src = replace(
        src,
        "    b.style.transform = ''",
        "    b.style.transform = ''\n    b._bx = b._by = b._bw = b._bh = NaN",
    )
    src = replace(
        src,
        """    listen(window, 'blur', () => {
      sync?.noteTab(false)
      releasePointer()
      send(ev.cancel)
      blurredSinceInput = true
    })""",
        """    listen(window, 'keydown', e => {
      if ((e.ctrlKey || e.metaKey) && !e.isComposing && e.key.toLowerCase() === 'k') {
        if (opts?.globalHotkeys === false && !inSurface(document.activeElement)) return
        e.preventDefault()
        if (!e.repeat) send(ev.key, e.ctrlKey ? 8 : 1, 107)
      }
    })
    listen(window, 'blur', () => {
      cancelMove()
      lastPointerLx = lastPointerLy = null
      if (appliedCursor) { appliedCursor = ''; surface.style.cursor = '' }
      stopWheelSmooth()
      sync?.noteTab(false)
      releasePointer()
      send(ev.cancel)
      blurredSinceInput = true
    })""",
    )
    src = replace(
        src,
        "const isInputElement = node => !!node && (typeof HTMLInputElement !== 'undefined' ? node instanceof HTMLInputElement : node.tagName === 'INPUT')",
        "const isInputElement = node => !!node && (node.tagName === 'INPUT' || node.tagName === 'TEXTAREA')",
    )
    # Some embedded browser hosts update activeElement before delivering focus.
    # Establish admission for that exact, live DOM node without accepting stale edits.
    src = replace(
        src,
        "          return commit(cid, op, anchor, caret, text, basis)",
        """          if (lastFocus !== id && document.activeElement === b && b.isConnected && !b.disabled && !b.readOnly) {
            action(focus, id)
            if (lastFocus !== id || nodes.get(id) !== b) return false
          }
          return commit(cid, op, anchor, caret, text, basis)""",
    )
    src = replace(
        src,
        "  const onKeyDown = e => {\n    if (e.defaultPrevented || e.metaKey || e.altKey || e.ctrlKey || e.isComposing) {\n      noteTab(false)\n      return\n    }\n    const wasPointer = !!(getPointerMode && getPointerMode())",
        """  const trapModalTab = (e, wasPointer) => {
    if (!modalOpen || !accessOverlay || e.key !== 'Tab') return false
    const items = [...accessOverlay.children].filter(ch =>
      !ch.disabled && !ch.hidden && ch.dataset?.offscreen !== '1' &&
      ch.getAttribute?.('aria-hidden') !== 'true' && ch.tabIndex >= 0 && typeof ch.focus === 'function')
    if (!items.length) return false
    const cur = items.indexOf(document.activeElement)
    const next = e.shiftKey
      ? (cur <= 0 ? items[items.length - 1] : items[cur - 1])
      : (cur < 0 || cur >= items.length - 1 ? items[0] : items[cur + 1])
    e.preventDefault()
    setClass('pointer-focus', false)
    noteTab(true)
    if (wasPointer) send(ev.key, 0, 0)
    next.focus({ preventScroll: true })
    return true
  }
  const onKeyDown = e => {
    if (e.defaultPrevented || e.metaKey || e.altKey || e.ctrlKey || e.isComposing) {
      noteTab(false)
      return
    }
    const wasPointer = !!(getPointerMode && getPointerMode())""",
    )
    src = replace(
        src,
        """      if (e.key === 'Tab') {
        setClass('pointer-focus', false)
        noteTab(e)
        if (wasPointer) send(ev.key, 0, 0)
      } else {
        noteTab(false)
      }
      return""",
        """      if (e.key === 'Tab') {
        if (trapModalTab(e, wasPointer)) return
        setClass('pointer-focus', false)
        noteTab(e)
        if (wasPointer) send(ev.key, 0, 0)
      } else {
        noteTab(false)
      }
      return""",
    )
    src = replace(
        src,
        """      if (forward) {
        noteTab(false)
        e.preventDefault()
        setClass('pointer-focus', false)
        if (!e.repeat) send(ev.key, e.shiftKey ? 2 : 0, keyCode(e.key))
        else if (wasPointer) send(ev.key, 0, 0)
        return
      }""",
        """      if (forward) {
        noteTab(false)
        e.preventDefault()
        if (e.key !== 'Escape') setClass('pointer-focus', false)
        if (!e.repeat) send(ev.key, e.shiftKey ? 2 : 0, keyCode(e.key))
        else if (wasPointer) send(ev.key, 0, 0)
        return
      }""",
    )
    src = replace(
        src,
        "    if (code || isNavKey(e.key)) setClass('pointer-focus', false)\n    if (!code) {",
        "    if (trapModalTab(e, wasPointer)) return\n    if ((code && code !== 27) || isNavKey(e.key)) setClass('pointer-focus', false)\n    if (!code) {",
    )
    src = replace(
        src,
        """      const ownsKeys = (targetIn || (captureScroll && isRootTarget(e.target)))
        && (!active || activeIn || (captureScroll && isRootTarget(active)))
        && (targetIn || !isInteractiveOutside(e.target))
        && (!active || activeIn || !isInteractiveOutside(active))""",
        """      const hasOverlay = [...accessOverlay.children].some(ch => ch.dataset?.offscreen !== '1')
      const escapeOverlay = e.key === 'Escape' && hasOverlay
      const ownsKeys = (targetIn || ((captureScroll || escapeOverlay) && isRootTarget(e.target)))
        && (!active || activeIn || ((captureScroll || escapeOverlay) && isRootTarget(active)))
        && (targetIn || !isInteractiveOutside(e.target))
        && (!active || activeIn || !isInteractiveOutside(active))""",
    )
    src = replace(
        src,
        "    const code = keyCode(e.key)",
        """    const code = keyCode(e.key)
    if (code && e.target === document.activeElement && e.target.dataset?.id && !e.target.disabled) {
      const owner = BigInt('0x' + e.target.dataset.id)
      if (lastFocus !== owner && nodes.get(owner) === e.target) action(focus, owner)
    }""",
    )
    src = replace(
        src, "function create(id, input) {", "function create(id, input, multiline) {"
    )
    src = replace(
        src,
        "document.createElement(input ? 'input' : 'button')",
        "document.createElement(multiline ? 'textarea' : input ? 'input' : 'button')",
    )
    src = replace(
        src,
        "        const input = c.role === ROLE.textField",
        """        const input = c.role === ROLE.textField
        const multiline = input && c.multiline""",
    )
    src = replace(
        src,
        "if (b && input !== isInputElement(b))",
        """if (b && (input !== isInputElement(b) || multiline !== (b.tagName === 'TEXTAREA')))""",
    )
    src = replace(
        src, "b ??= create(c.id, input)", "b ??= create(c.id, input, multiline)"
    )
    src = replace(
        src,
        "        if (b.ariaLabel !== c.name) b.ariaLabel = c.name",
        """        const name = c.name || c.value
        if (b.ariaLabel !== name) b.ariaLabel = name""",
    )
    src = replace(
        src,
        """export function semantics(
  access, accessOverlay, send, commit, getPointerMode = null, onUserFocus = null,
) {""",
        """export function semantics(
  access, accessOverlay, send, commit, getPointerMode = null, onUserFocus = null, getViewScale = null,
) {""",
    )
    src = replace(
        src,
        "    }, () => lastInputWasPointer, resolveFocusMode)",
        "    }, () => lastInputWasPointer, resolveFocusMode, () => [viewX, viewY])",
    )
    src = replace(
        src,
        """      if (isInputElement(e.target)) {
        if (point(ev.down, e)) send(ev.cancel)
        return
      }""",
        """      if (isInputElement(e.target)) {
        const prevParent = e.target.parentNode
        if (point(ev.down, e)) send(ev.cancel)
        // Moving an input from #access to #access-overlay during pointerdown makes Chromium
        // target the compatibility mousedown at the old parent and steal focus to #surface.
        if (e.target.parentNode !== prevParent) e.preventDefault()
        return
      }""",
    )
    src = replace(
        src,
        """        b.style.transform = `translate3d(${x}px,${y}px,0)`
        b.style.width = `${w}px`
        b.style.height = `${h}px`""",
        """        const [vx, vy] = getViewScale ? getViewScale() : [1, 1]
        const vs = Math.min(vx, vy)
        const sx = x * vx, sy = y * vy, sw = w * vx, sh = h * vy
        if (b._bx !== sx || b._by !== sy) { b._bx = sx; b._by = sy; b.style.transform = `translate3d(${sx}px,${sy}px,0)` }
        if (b._bw !== sw) { b._bw = sw; b.style.width = `${sw}px` }
        if (b._bh !== sh) { b._bh = sh; b.style.height = `${sh}px` }""",
    )
    src = replace(
        src,
        "        if (input) b.syncEditor(c, frame)",
        """        if (input) {
          const align = c.textAlign === 1 ? 'center' : c.textAlign === 2 ? 'right' : 'left'
          if (b.style.textAlign !== align) b.style.textAlign = align
          const dir = c.rtl ? 'rtl' : ''
          if (b.dir !== dir) b.dir = dir
          const wantSize = vs !== 1 ? `${14 * vs}px` : ''
          if (b.style.fontSize !== wantSize) b.style.fontSize = wantSize
          const wantRadius = vs !== 1 ? `${12 * vs}px` : ''
          if (b.style.borderRadius !== wantRadius) b.style.borderRadius = wantRadius
          const pad = c.pad ? `${c.pad[0] * vy}px ${c.pad[1] * vx}px ${c.pad[2] * vy}px ${c.pad[3] * vx}px` : ''
          if (b._bloodPad !== pad) { b._bloodPad = pad; b.style.padding = pad }
          if (c.hiddenInk) { if (!b.dataset.hiddenInk) b.dataset.hiddenInk = '1' }
          else if (b.dataset.hiddenInk) delete b.dataset.hiddenInk
          b.syncEditor(c, frame)
        }
        if (!input && (c.flags & 8) && c.value === 'Busy') b.setAttribute('aria-busy','true')
        else b.removeAttribute('aria-busy')
        if (c.invalid) b.setAttribute('aria-invalid','true')
        else b.removeAttribute('aria-invalid')""",
    )
    # Blood 0.0.28 gives both checkboxes and switches the native Switch
    # role. Carry the platform state into DOM roles without inspecting labels.
    src = replace(
        src,
        "        const isPlainButton = !input && c.role !== ROLE.switch",
        """        const isRadio = !input && c.role !== ROLE.switch && !!(c.flags & A11Y_FLAG.selectable) && c.value === 'Radio option'
        const isPlainButton = !input && c.role !== ROLE.switch && !isRadio
        const isCombobox = input && (!!(c.flags & (A11Y_FLAG.expanded | A11Y_FLAG.selectable)) || c.value === 'Collapsed')""",
    )
    src = replace(
        src,
        "        if (isPlainButton && (c.flags & A11Y_FLAG.expanded)) b.setAttribute('aria-expanded', 'true')",
        """        if ((isPlainButton || isCombobox) && (c.flags & A11Y_FLAG.expanded)) b.setAttribute('aria-expanded', 'true')
        else if ((isPlainButton && c.value === 'Collapsed') || isCombobox) b.setAttribute('aria-expanded', 'false')""",
    )
    src = replace(
        src,
        """        if (c.role === ROLE.switch) {
          const wantRole = isMixedSwitch ? 'checkbox' : 'switch'""",
        """        if (c.role === ROLE.switch || isRadio) {
          const wantRole = isRadio ? 'radio' : isMixedSwitch || !c.value ? 'checkbox' : 'switch'""",
    )
    src = replace(
        src,
        """          if (b.role !== wantRole) b.role = wantRole
          if (b.ariaChecked !== checked) b.ariaChecked = checked
        } else if (b.role) {
          b.removeAttribute('role')
          b.removeAttribute('aria-checked')
        }""",
        """          if (b.role !== wantRole) b.role = wantRole
          if (b.ariaChecked !== checked) b.ariaChecked = checked
        } else if (isCombobox) {
          if (b.role !== 'combobox') b.role = 'combobox'
          b.removeAttribute('aria-checked')
        } else if (b.role) {
          b.removeAttribute('role')
          b.removeAttribute('aria-checked')
        }""",
    )
    return replace(
        src,
        "        const desc = !input && c.value && c.value !== c.name && !isMixedSwitch ? c.value : ''",
        "        const desc = isPlainButton && c.value && c.value !== c.name ? c.value : ''",
    )


def gpu_text(src):
    # Keep Blood's shape, clipping, and linear offscreen/present passes intact.
    # Insert the text atlas and backdrop frost inside the offscreen linear target
    # before `presentPipeline` converts to sRGB-premultiplied for presentation.
    src = (
        "import { makeTextAtlas, paintLines } from './atlas.js'\n"
        "import { frostOpacity, makeFrost } from './frost.js'\n" + src
    )
    src = replace(
        src,
        "function hasLayerDraws(layers) {",
        "function hasLayerDraws(layers, text = null) {",
    )
    src = replace(
        src,
        "  for (const layer of layers) {\n    if (!layer.qTotal && !layer.sTotal) continue",
        "  for (const layer of layers) {\n    if (!layer.qTotal && !layer.sTotal && !(text && text.plan.max[layer.plane] >= 0)) continue",
    )
    src = replace(
        src,
        "      if (bandCount(layer.sCounts, layer.sTotal, b) > 0) return true",
        """      if (bandCount(layer.sCounts, layer.sTotal, b) > 0) return true
      if (text && text.plan.counts[layer.plane * 256 + b]) return true""",
    )
    src = replace(
        src,
        """  const encodeLayers = (command, dst, layers) => {
    if (!dst) return
    if (!hasLayerDraws(layers)) {
      const clear = command.beginRenderPass({ colorAttachments: [{
        view: dst.view, loadOp: 'clear', clearValue: [0, 0, 0, 0], storeOp: 'store',
      }] })
      clear.end()
      return
    }
    const off = ensureOffscreen(dst.width, dst.height)
    const pass = command.beginRenderPass({ colorAttachments: [{
      view: off.view, loadOp: 'clear', clearValue: [0, 0, 0, 0], storeOp: 'store',
    }] })""",
        """  const encodePass = (command, offView, layers, loadOp, text) => {
    const pass = command.beginRenderPass({ colorAttachments: [{
      view: offView, loadOp, clearValue: [0, 0, 0, 0], storeOp: 'store',
    }] })""",
    )
    src = replace(
        src,
        """    flush()
    pass.end()
    const present = command.beginRenderPass({ colorAttachments: [{
      view: dst.view, loadOp: 'clear', clearValue: [0, 0, 0, 0], storeOp: 'store',
    }] })
    present.setPipeline(presentPipeline)
    present.setBindGroup(0, off.group)
    present.draw(3)
    present.end()
  }""",
        """    flush()
    pass.end()
  }

  const encodeLayers = (command, dst, layers, text = null, frostOpts = null) => {
    if (!dst) return
    if (!hasLayerDraws(layers, text)) {
      const clear = command.beginRenderPass({ colorAttachments: [{
        view: dst.view, loadOp: 'clear', clearValue: [0, 0, 0, 0], storeOp: 'store',
      }] })
      clear.end()
      return
    }
    const off = ensureOffscreen(dst.width, dst.height)
    if (frostOpts && frostOpts.strength > 0 && layers.length === 2) {
      encodePass(command, off.view, [layers[0]], 'clear', text)
      frost.encode(command, off.view, frostOpts.w, frostOpts.h, frostOpts.strength, frostOpts.scale)
      encodePass(command, off.view, [layers[1]], 'load', text)
    } else {
      encodePass(command, off.view, layers, 'clear', text)
    }
    const present = command.beginRenderPass({ colorAttachments: [{
      view: dst.view, loadOp: 'clear', clearValue: [0, 0, 0, 0], storeOp: 'store',
    }] })
    present.setPipeline(presentPipeline)
    present.setBindGroup(0, off.group)
    present.draw(3)
    present.end()
  }""",
    )
    src = replace(
        src, "      bounds, radii, band,", "      bounds, radii, band, alpha,"
    )
    src = replace(
        src,
        """export async function renderer(back, fail, overlay = null) {
  if (typeof navigator !== 'undefined' && navigator.gpu) {
    let device = null
    let destroyed = false
    try {
      const adapter = await navigator.gpu.requestAdapter()
      if (!adapter) throw Error('No WebGPU adapter')
      device = await adapter.requestDevice()
      if (!device) throw Error('No WebGPU device')
      const format = navigator.gpu.getPreferredCanvasFormat()
      const wgsl = await (await load(new URL('ui.wgsl', import.meta.url))).text()
      const passApi = await shapePass(device, wgsl, format)
      const gpu = back.getContext('webgpu')
      if (!gpu) throw Error('No WebGPU context')
      gpu.configure({ device, format, alphaMode: 'premultiplied' })
      let overlayGpu = null
      if (overlay) {
        overlayGpu = overlay.getContext('webgpu')
        if (!overlayGpu) throw Error('No WebGPU overlay context')
        overlayGpu.configure({ device, format, alphaMode: 'premultiplied' })
      }
      const acquireTarget = (ctx, canvas) => {
        const cw = canvas.width, ch = canvas.height
        if (!(Number.isFinite(cw) && cw >= 1 && Number.isFinite(ch) && ch >= 1)) return null
        const tex = ctx.getCurrentTexture()
        const tw = tex.width ?? cw, th = tex.height ?? ch
        if (!(Number.isFinite(tw) && tw >= 1 && Number.isFinite(th) && th >= 1)) return null
        return { view: tex.createView(), width: Math.floor(tw), height: Math.floor(th) }
      }
      device.lost?.then?.(() => {
        if (!destroyed) fail(Error('Graphics device lost. Reload to reconnect.'))
      })""",
        """const MAX_GPU_CONTEXTS = (typeof navigator !== 'undefined' && /AppleWebKit/.test(navigator.userAgent) && !/Chrome|Chromium|Edg/.test(navigator.userAgent)) ? 6 : 10
let sharedGpuPromise = null
let activeGpuContexts = 0
function acquireSharedGpu() {
  if (!sharedGpuPromise) {
    sharedGpuPromise = (async () => {
      const adapter = await navigator.gpu.requestAdapter()
      if (!adapter) throw Error('No WebGPU adapter')
      const device = await adapter.requestDevice()
      if (!device) throw Error('No WebGPU device')
      const format = navigator.gpu.getPreferredCanvasFormat()
      const target = format + '-srgb'
      const wgslUrl = new URL('ui.wgsl', import.meta.url)
      const passApi = await shapePass(device, await (await load(wgslUrl)).text(), format)
      const listeners = new Set()
      const notify = err => { for (const fn of [...listeners]) { try { fn(err) } catch {} } }
      device.addEventListener('uncapturederror', event => notify(Error('WebGPU: ' + event.error.message)))
      device.lost?.then?.(() => {
        sharedGpuPromise = null
        notify(Error('Graphics device lost. Reload to reconnect.'))
      })
      return { device, format, target, passApi, listeners }
    })().catch(err => { sharedGpuPromise = null; throw err })
  }
  return sharedGpuPromise
}

export async function renderer(back, fail, overlay = null) {
  if (typeof navigator !== 'undefined' && navigator.gpu && activeGpuContexts < MAX_GPU_CONTEXTS) {
    let gpu = null, overlayGpu = null, text = null, shared = null, counted = false
    let destroyed = false
    const onError = err => { if (!destroyed) fail(err) }
    try {
      shared = await acquireSharedGpu()
      if (activeGpuContexts >= MAX_GPU_CONTEXTS) throw Error('WebGPU context budget reached')
      const { device, format, target, passApi } = shared
      gpu = back.getContext('webgpu')
      if (!gpu) throw Error('No WebGPU context')
      gpu.configure({ device, format, alphaMode: 'premultiplied' })
      activeGpuContexts++
      counted = true
      text = await makeTextAtlas(device, target, paintRun)
      shared.listeners.add(onError)
      const ensureOverlayGpu = () => {
        if (!overlay) return null
        if (!overlayGpu) {
          overlayGpu = overlay.getContext('webgpu')
          if (!overlayGpu) return null
          overlayGpu.configure({ device, format, alphaMode: 'premultiplied' })
        }
        return overlayGpu
      }
      const acquireTarget = (ctx, canvas) => {
        const cw = canvas.width, ch = canvas.height
        if (!(Number.isFinite(cw) && cw >= 1 && Number.isFinite(ch) && ch >= 1)) return null
        const tex = ctx.getCurrentTexture()
        const tw = tex.width ?? cw, th = tex.height ?? ch
        if (!(Number.isFinite(tw) && tw >= 1 && Number.isFinite(th) && th >= 1)) return null
        return { view: tex.createView(), width: Math.floor(tw), height: Math.floor(th) }
      }""",
    )
    src = replace(
        src,
        "  const allocate = (size, usage) => device.createBuffer",
        "  const frost = await makeFrost(device, linearFormat)\n"
        "  const allocate = (size, usage) => device.createBuffer",
    )
    src = replace(
        src,
        "    try { uniforms.destroy?.() } catch {}",
        "    frost.destroy()\n    try { uniforms.destroy?.() } catch {}",
    )
    src = replace(
        src,
        "  return { prepare, encodeLayers, submitLayers, flushRetired, destroy }",
        "  return { prepare, encodeLayers, submitLayers, flushRetired, frost, destroy }",
    )
    src = replace(
        src,
        """      if (!layer.qTotal && !layer.sTotal) continue
      const max = Math.max(layer.qMax, layer.sMax)""",
        """      const max = Math.max(layer.qMax, layer.sMax, text ? text.plan.max[layer.plane] : -1)""",
    )
    src = replace(
        src,
        "        if (sn > 0) queue('stroke', layer.sFirst ? layer.sFirst[b] : layer.sBase, sn)",
        """        if (sn > 0) queue('stroke', layer.sFirst ? layer.sFirst[b] : layer.sBase, sn)
        const key = layer.plane * 256 + b
        if (text && text.plan.counts[key]) {
          flush()
          text.draw(pass, key)
          activeKind = null
        }""",
    )
    src = replace(
        src,
        "        const makeLayer = wantOverlay => ({",
        """        const makeLayer = wantOverlay => ({
          plane: wantOverlay ? 1 : 0,""",
    )
    a = src.index("        const baseShapes = part.baseCount")
    b = src.index("        const makeLayer = wantOverlay", a)
    src = src[:a] + src[b:]
    a = src.index("        // When a shape in a higher band")
    b = src.index("      const destroy = () =>", a)
    src = (
        src[:a]
        + """        const mixed = showShapes && showLabels && !!baseInk
        text.prepare(mixed ? frame.runs : [], back.width, back.height, scale)
        const baseDst = acquireTarget(gpu, back)
        // Configure the overlay swapchain lazily only when HTML editors or embedded surfaces live between layers.
        const hasOv = ovLayer.qTotal + ovLayer.sTotal > 0 || text.plan.max[1] >= 0
        const wantSplit = !!overlay && hasOv && (
          frame.controls.some(c => c.role === ROLE.textField && !c.overlay) ||
          frame.surfaces.some(s => s.visible && !s.overlay))
        const activeOvGpu = wantSplit ? ensureOverlayGpu() : overlayGpu
        const split = !!(wantSplit && activeOvGpu)
        const ovDst = (split || overlayDirty) && activeOvGpu ? acquireTarget(activeOvGpu, overlay) : null
        const strength = !split && ovLayer.qTotal ? frostOpacity(frame, w, h, decodeHalf) : 0
        if (baseDst || ovDst) {
          try {
            const command = device.createCommandEncoder()
            if (baseDst) {
              if (strength) {
                passApi.encodeLayers(command, baseDst, [baseLayer, ovLayer], text, { w, h, strength, scale })
              } else if (split) {
                passApi.encodeLayers(command, baseDst, [baseLayer], text)
              } else {
                passApi.encodeLayers(command, baseDst, [baseLayer, ovLayer], text)
              }
            }
            if (ovDst) {
              passApi.encodeLayers(command, ovDst, split ? [ovLayer] : [], text)
            }
            device.queue.submit([command.finish()])
          } finally {
            passApi.flushRetired()
          }
        }
        overlayDirty = !!(split && ovDst)
        if (!strength && frame.wakeup.kind !== 'now') passApi.frost.release()
        // The labels-only inspector still uses Blood's original Canvas painter.
        if (!mixed || inkDirty) {
          const runs = mixed ? [] : frame.runs
          if (baseInk) labels(baseInk, runs, w, h, scale, split ? 'base' : 'all', true)
          if (overlayInk) labels(overlayInk, runs, w, h, scale, 'overlay', true)
          inkDirty = !mixed
        }
        return true
      }
"""
        + src[b:]
    )
    src = replace(
        src,
        """      const destroy = () => {
        if (destroyed) return
        destroyed = true
        try { overlayGpu?.unconfigure?.() } catch {}
        try { gpu.unconfigure?.() } catch {}
        try { passApi.destroy?.() } catch {}
        try { device?.destroy?.() } catch {}
        device = null
      }
      return ['WebGPU', draw, destroy]
    } catch (err) {
      destroyed = true
      try { device?.destroy?.() } catch {}
      console.warn('Using Canvas 2D:', err.message)
    }""",
        """      const destroy = () => {
        if (destroyed) return
        destroyed = true
        shared?.listeners?.delete?.(onError)
        try { overlayGpu?.unconfigure?.() } catch {}
        try { gpu?.unconfigure?.() } catch {}
        try { text?.destroy?.() } catch {}
        if (counted) { counted = false; activeGpuContexts = Math.max(0, activeGpuContexts - 1) }
      }
      return ['WebGPU', draw, destroy]
    } catch (err) {
      destroyed = true
      shared?.listeners?.delete?.(onError)
      try { overlayGpu?.unconfigure?.() } catch {}
      try { gpu?.unconfigure?.() } catch {}
      try { text?.destroy?.() } catch {}
      if (counted) { counted = false; activeGpuContexts = Math.max(0, activeGpuContexts - 1) }
      console.warn('Using Canvas 2D:', err.message)
    }""",
    )
    return src


def adapt_render(src):
    if src.count("{s}px system-ui,sans-serif") != 5:
        raise ValueError("Check upstream sans-serif face bindings")
    src = src.replace("{s}px system-ui,sans-serif", "{s}px BloodInter,system-ui,sans-serif")
    src = gpu_text(src)
    src = replace(
        src,
        "  const color = p => decodePremulColor(data, p)",
        """  const color = p => decodePremulColor(data, p)
  const grounds = []
  const linToSrgbUnit = c => !(c > 0) ? 0 : c >= 1 ? 1 : c < 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055
  const minAlphaFor = (bg, res) => res < bg && bg > 0 ? (bg - res) / bg : res > bg && bg < 1 ? (res - bg) / (1 - bg) : 0
  const findGround = (cx, cy) => {
    for (let i = grounds.length - 1; i >= 0; i--) {
      const g = grounds[i]
      if (cx >= g[0] && cx <= g[2] && cy >= g[1] && cy <= g[3]) return g
    }
    return null
  }
  const solveLinearOver = (off, bg) => {
    const rawA = half(off + 6)
    if (!(rawA > 0) || !Number.isFinite(rawA)) return 'transparent'
    if (rawA >= 0.999 || !bg) return color(off)
    const a = Math.min(1, rawA), inv = 1 - a
    const dr = linToSrgbUnit(half(off) + bg[4] * inv)
    const dg = linToSrgbUnit(half(off + 2) + bg[5] * inv)
    const db = linToSrgbUnit(half(off + 4) + bg[6] * inv)
    const br = linToSrgbUnit(bg[4]), bgc = linToSrgbUnit(bg[5]), bb = linToSrgbUnit(bg[6])
    const sa = Math.min(1, Math.max(a, minAlphaFor(br, dr), minAlphaFor(bgc, dg), minAlphaFor(bb, db)))
    if (!(sa > 0)) return 'transparent'
    const ch = (base, dest) => Math.min(255, Math.max(0, Math.round(255 * (base + (dest - base) / sa))))
    return `rgba(${ch(br, dr)},${ch(bgc, dg)},${ch(bb, db)},${sa})`
  }""",
    )
    src = replace(
        src,
        "      if (flags & QUAD_CLIP_INDEX) {\n        const c = readClipSlot(frame.clips, fbClipCount, flags >>> 16)\n        clip(ctx, c.rect, c.radii)\n      } else {\n        clip(ctx, [\n          data.getFloat32(p + QUAD.clip, true),\n          data.getFloat32(p + QUAD.clip + 4, true),\n          data.getFloat32(p + QUAD.clip + 8, true),\n          data.getFloat32(p + QUAD.clip + 12, true),\n        ])\n      }",
        """      let clipRect
      if (flags & QUAD_CLIP_INDEX) {
        const c = readClipSlot(frame.clips, fbClipCount, flags >>> 16)
        clipRect = c.rect
        clip(ctx, clipRect, c.radii)
      } else {
        clipRect = [
          data.getFloat32(p + QUAD.clip, true),
          data.getFloat32(p + QUAD.clip + 4, true),
          data.getFloat32(p + QUAD.clip + 8, true),
          data.getFloat32(p + QUAD.clip + 12, true),
        ]
        clip(ctx, clipRect)
      }
      const ground = findGround(x + w * 0.5, y + h * 0.5)""",
    )
    src = replace(
        src,
        "        ctx.fillStyle = color(p + QUAD.fill)",
        """        // Canvas 2D composites translucent fills in display sRGB while Blood emits
        // premultiplied linear RGBA. Solve the equivalent sRGB src-over paint
        // against the opaque linear ground directly behind this quad.
        const fill = p + QUAD.fill
        const fillA = half(fill + 6)
        if ((flags & QUAD_OVERLAY) && kind === QUAD_KIND.rect && x === 0 && y === 0 &&
            Math.abs(w * scale - ctx.canvas.width) <= 2 && Math.abs(h * scale - ctx.canvas.height) <= 2 &&
            half(fill) === 0 && half(fill + 2) === 0 && half(fill + 4) === 0) {
          ctx.fillStyle = 'rgba(0,0,0,' + (1 - linToSrgbByte(1 - fillA)/255) + ')'
        } else if (kind === QUAD_KIND.rect && fillA > 0 && fillA < 0.999 && ground) {
          ctx.fillStyle = solveLinearOver(fill, ground)
        } else ctx.fillStyle = color(fill)
        if (kind === QUAD_KIND.rect && fillA >= 0.999 && Number.isFinite(fillA)) {
          let gx0 = x, gy0 = y, gx1 = x + w, gy1 = y + h
          if (clipRect[0] || clipRect[1] || clipRect[2] || clipRect[3]) {
            gx0 = Math.max(gx0, clipRect[0]); gy0 = Math.max(gy0, clipRect[1])
            gx1 = Math.min(gx1, clipRect[0] + clipRect[2]); gy1 = Math.min(gy1, clipRect[1] + clipRect[3])
          }
          if (gx1 > gx0 && gy1 > gy0) grounds.push([gx0, gy0, gx1, gy1, half(fill), half(fill + 2), half(fill + 4)])
        }""",
    )
    src = replace(
        src,
        "          strokeStyle = color(p + QUAD.secondInk)",
        "          strokeStyle = (fillA <= 0.001 && ground) ? solveLinearOver(p + QUAD.secondInk, ground) : color(p + QUAD.secondInk)",
    )
    src = replace(
        src,
        "  let overlayDirty = false\n  let baseDirty = false\n  const draw = (frame, w, h, scale, targets = null) => {",
        """  const draw = make2dDraw(ctx, ovCtx)
  return ['Canvas 2D', draw, () => {}]
}

function make2dDraw(ctx, ovCtx = null) {
  let overlayDirty = false
  let baseDirty = false, previousFrost = 0
  const draw = (frame, w, h, scale, targets = null) => {
    const strength = ovCtx ? frostOpacity(frame, w, h, decodeHalf) : 0
    if (strength !== previousFrost) {
      const style = strength ? 'blur(' + (22 * strength) + 'px)' : ''
      ovCtx.canvas.style.backdropFilter = style
      previousFrost = strength
    }""",
    )
    src = replace(
        src,
        "    return baseInterleave || ovInterleave || crossLayer\n  }\n  return ['Canvas 2D', draw, () => {}]\n}",
        """    return baseInterleave || ovInterleave || crossLayer
  }
  return draw
}

export function create2d(canvas) {
  const ctx = canvas.getContext('2d')
  const inkCanvas = document.createElement('canvas')
  if (typeof document !== 'undefined' && document.body) {
    inkCanvas.style.display = 'none'
    inkCanvas.setAttribute('aria-hidden', 'true')
    document.body.appendChild(inkCanvas)
  }
  const inkCtx = inkCanvas.getContext('2d')
  const draw = make2dDraw(ctx, null)
  const paint = (frame, w, h, scale) => {
    const bw = Math.max(1, Math.round(w * scale)), bh = Math.max(1, Math.round(h * scale))
    if (canvas.width !== bw || canvas.height !== bh) { canvas.width = bw; canvas.height = bh }
    if (inkCanvas.width !== bw || inkCanvas.height !== bh) { inkCanvas.width = bw; inkCanvas.height = bh }
    draw(frame, w, h, scale, { baseInk: inkCtx, showShapes: true, showLabels: true })
    ctx.setTransform(1, 0, 0, 1, 0, 0)
    ctx.drawImage(inkCanvas, 0, 0)
  }
  paint.destroy = () => { inkCanvas.width = inkCanvas.height = 0; inkCanvas.remove?.() }
  return paint
}""",
    )
    src = replace(
        src,
        "      let overlayDirty = false\n      const draw =",
        "      let overlayDirty = false, inkDirty = false\n      const draw =",
    )
    # The zero-import ui.web host estimates one average advance per scalar. Fit
    # actual system glyphs in the measured run to avoid clipping wide capitals.
    # Retain the host's line break and clip rectangles including rounded corners.
    a = src.index("    // Intersect with the shifted screen-space run box")
    b = src.index("    if (", a)
    src = (
        src[:a]
        + "    // Respect the original clip and fit system glyphs to the declared advance.\n"
        + src[b:]
    )
    src = replace(
        src, "      ink.fillText(text, tx, 0)", "      ink.fillText(text, tx, 0, w)"
    )
    src = replace(
        src,
        "      align: rawAlign & 3,",
        "      align: rawAlign & 3,\n      trimCap: (rawAlign & 4) !== 0,\n      pol: (rawAlign & 16) ? 1 : ((rawAlign & 32) ? 2 : 0),",
    )
    src = replace(
        src,
        """    ink.textAlign = ['left', 'center', 'right'][align] ?? 'left'
    ink.fillStyle = fill
    const tx = x + (align & 3) * w / 2
    const cy = Math.round((y + h / 2) * scale) / scale
    if (scaleY !== 1) {
      ink.translate(0, cy)
      ink.scale(1, scaleY)
      ink.fillText(text, tx, 0, w)
    } else {
      ink.fillText(text, tx, cy)
    }""",
        """    ink.textBaseline = 'alphabetic'
    ink.textAlign = ['left', 'center', 'right'][align] ?? 'left'
    ink.fillStyle = fill
    const tx = x + (align & 3) * w / 2
    const cap = ink.measureText('H').actualBoundingBoxAscent || size * 0.7
    const mFont = ink.measureText('Hg')
    const asc = Number.isFinite(mFont.fontBoundingBoxAscent) && mFont.fontBoundingBoxAscent > 0
      ? mFont.fontBoundingBoxAscent : size
    const desc = Number.isFinite(mFont.fontBoundingBoxDescent) && mFont.fontBoundingBoxDescent >= 0
      ? mFont.fontBoundingBoxDescent : size * 0.2
    const rawBy = (r.trimCap && cap > 0) ? y + (h + cap) / 2 : y + (h + asc - desc) / 2
    const by = Math.round(rawBy * scale) / scale
    if (scaleY !== 1) {
      ink.translate(0, by)
      ink.scale(1, scaleY)
      ink.fillText(text, tx, 0, w)
    } else {
      paintLines(ink, r, tx, by, scale)
    }""",
    )
    if src.count("ink.textBaseline = 'middle'") != 2:
        raise ValueError("Expected two ink.textBaseline = 'middle' sites in render.js")
    src = src.replace("ink.textBaseline = 'middle'", "ink.textBaseline = 'alphabetic'")
    return adapt_triangles(src)


def build(out, module=None):
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="poraui-wasm-") as tmp:
        stage = Path(tmp)
        if module:
            shutil.copyfile(module, stage / "surface.wasm")
        else:
            subprocess.run(
                [
                    "blood",
                    "build",
                    "gallery",
                    "--emit",
                    "cdylib",
                    "--target",
                    "wasm32-unknown-unknown",
                    "-o",
                    str(stage / "surface.wasm"),
                ],
                cwd=ROOT,
                check=True,
            )
        for file in [
            "abi.js",
            "editor.js",
            "host.js",
            "render.js",
            "trap.js",
            "window.js",
        ]:
            src = (package("ui.web") / "js" / file).read_text()
            if file == "window.js":
                src = adapt_window(src)
            if file == "render.js":
                src = adapt_render(src)
            if file == "host.js":
                src = adapt_host(src)
            (stage / file).write_text(src)
        shutil.copyfile(package("ui") / "linux/shaders.wgsl.inc", stage / "ui.wgsl")
        for path in (ROOT / "gallery/browser").iterdir():
            if path.is_file() and path.suffix in {".html", ".css", ".js"}:
                shutil.copyfile(path, stage / path.name)
        fonts = ROOT / "assets" / "inter"
        shutil.copyfile(fonts / "inter-latin.woff2", stage / "inter-latin.woff2")
        notice_path = ROOT / "NOTICE"
        if not notice_path.is_file():
            notice_path = ROOT.parents[1] / "NOTICE"
        (stage / "NOTICE.txt").write_bytes(
            notice_path.read_bytes() + b"\n\n" + (fonts / "OFL.txt").read_bytes()
        )
        digest = hashlib.sha256()
        for file in sorted(stage.iterdir()):
            digest.update(file.name.encode())
            digest.update(file.read_bytes())
        stamp = digest.hexdigest()[:16]
        (stage / "bundle.json").write_text(
            json.dumps({"id": stamp, "bytes": (stage / "surface.wasm").stat().st_size})
            + "\n"
        )
        for file in sorted(stage.iterdir(), key=lambda x: x.name == "index.html"):
            shutil.copyfile(file, out / file.name)
        print(
            f"Gallery {stamp} · {(out / 'surface.wasm').stat().st_size} bytes · {out}"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "dist/wasm32-web")
    parser.add_argument("--module", type=Path, help="Stage an already-built module")
    args = parser.parse_args()
    build(args.out.resolve(), args.module)
