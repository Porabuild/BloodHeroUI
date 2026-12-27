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
        const theme = e.bloodhero_theme(handle) >>> 0
        return {
          abi, dark: !!(theme & 1), preset: (theme >>> 1) & 127, focusRGB: theme >>> 8,""",
    )
    return replace(
        src,
        "    get dead() { return dead },",
        """    get dead() { return dead },
    studio() {
      return guard(() => {
        ensurePlane(planes.input, 8192)
        const {ptr} = planes.input
        const n = e.bloodhero_studio(handle, ptr, 8192) >>> 0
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
        return !!e.bloodhero_configure(handle, planes.input.ptr, payload.length)
      })
    },""",
    )


def adapt_host(src):
    src = replace(
        src,
        "import { load, renderer } from './render.js'",
        "import { load, renderer, create2d } from './render.js'",
    )
    src = replace(src, "font: 13px system-ui;", "font: 14px BloodInter,system-ui,sans-serif;")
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
        "    teardown.announce = announcer.announce",
        """    teardown.announce = announcer.announce
    teardown.resize = resize
    teardown.repaint = () => {
      if (tornDown || ui.dead || !lastFrame || !(width > 0 && height > 0)) return
      try { paint(lastFrame) } catch (err) { failRuntime(err) }
    }
    teardown.studio = () => ui.studio()
    teardown.configure = options => {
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
        "      if (type === ev.key) lastInputWasPointer = false",
        "      if (type === ev.key && a !== 27) lastInputWasPointer = false",
    )
    src = replace(
        src,
        "      sync(frame, type === ev.down)",
        """      sync(frame, type === ev.down)
      opts.onFrame?.(frame, kind)""",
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
        "      if (e.target.isComposing?.()) return",
        """      if (e.target.isComposing?.()) return
      if (e.target.tagName !== 'TEXTAREA' && ['ArrowDown','ArrowUp','Enter'].includes(e.key)) {
        e.preventDefault()
        send(ev.key, e.shiftKey ? 2 : 0, keyCode(e.key))
        return
      }""",
    )
    src = replace(
        src,
        "    listen(window, 'blur', () => { releasePointer(); send(ev.cancel) })",
        """    listen(window, 'keydown', e => {
      if ((e.ctrlKey || e.metaKey) && !e.isComposing && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        if (!e.repeat) send(ev.key, e.ctrlKey ? 8 : 1, 107)
      }
    })
    listen(window, 'blur', () => { releasePointer(); send(ev.cancel) })""",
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
        "  const onKeyDown = e => {\n    if (e.defaultPrevented || e.metaKey || e.altKey || e.ctrlKey || e.isComposing) return\n    const wasPointer = !!(getPointerMode && getPointerMode())",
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
    if (wasPointer) send(ev.key, 0, 0)
    next.focus({ preventScroll: true })
    return true
  }
  const onKeyDown = e => {
    if (e.defaultPrevented || e.metaKey || e.altKey || e.ctrlKey || e.isComposing) return
    const wasPointer = !!(getPointerMode && getPointerMode())""",
    )
    src = replace(
        src,
        """      if (e.key === 'Tab') {
        setClass('pointer-focus', false)
        if (wasPointer) send(ev.key, 0, 0)
      }
      return""",
        """      if (e.key === 'Tab') {
        if (trapModalTab(e, wasPointer)) return
        setClass('pointer-focus', false)
        if (wasPointer) send(ev.key, 0, 0)
      }
      return""",
    )
    src = replace(
        src,
        """      if (e.key === 'Escape' && isEditableTarget(e.target) && inAccess(e.target)) {
        e.preventDefault()
        setClass('pointer-focus', false)
        if (!e.repeat) send(ev.key, e.shiftKey ? 2 : 0, 27)
        else if (wasPointer) send(ev.key, 0, 0)
        return
      }""",
        """      if (e.key === 'Escape' && isEditableTarget(e.target) && inAccess(e.target)) {
        e.preventDefault()
        if (!e.repeat) send(ev.key, e.shiftKey ? 2 : 0, 27)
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
        "export function semantics(access, accessOverlay, send, commit, getPointerMode = null) {",
        "export function semantics(access, accessOverlay, send, commit, getPointerMode = null, getViewScale = null) {",
    )
    src = replace(
        src,
        "    }, () => lastInputWasPointer)",
        "    }, () => lastInputWasPointer, () => [viewX, viewY])",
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
        b.style.transform = `translate3d(${x * vx}px,${y * vy}px,0)`
        b.style.width = `${w * vx}px`
        b.style.height = `${h * vy}px`""",
    )
    src = replace(
        src,
        "        if (input) b.syncEditor(c, frame)",
        """        if (input) {
          b.placeholder = c.name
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
    # Blood 0.0.23 gives both checkboxes and switches the native Switch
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
    # Keep Blood's shape, clipping and layout code intact. The browser
    # compositor must not read its own WebGPU presentation canvas between
    # bands. Insert the text pipeline at the native band boundary instead.
    src = (
        "import { makeTextAtlas, paintLines } from './atlas.js'\n"
        "import { frostOpacity, makeFrost } from './frost.js'\n" + src
    )
    src = replace(
        src,
        "      gpu.configure({ device, format, viewFormats: [target], alphaMode: 'premultiplied' })",
        """      gpu.configure({ device, format, viewFormats: [target], alphaMode: 'premultiplied',
        usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING })""",
    )
    src = replace(
        src,
        "  const encodeLayers = (command, view, layers) => {",
        "  const encodeLayers = (command, view, layers, loadOp = 'clear') => {",
    )
    src = replace(
        src,
        "      view, loadOp: 'clear', clearValue:",
        "      view, loadOp, clearValue:",
    )
    src = replace(
        src, "      bounds, radii, band,", "      bounds, radii, band, alpha,"
    )
    src = replace(
        src,
        "    let device = null\n    let destroyed = false",
        "    let device = null\n    let onUncapturedError = null\n    let destroyed = false",
    )
    src = replace(
        src,
        "      const format = navigator.gpu.getPreferredCanvasFormat()",
        """      onUncapturedError = event => {
        if (!destroyed) fail(Error('WebGPU: ' + event.error.message))
      }
      device.addEventListener('uncapturederror', onUncapturedError)
      const format = navigator.gpu.getPreferredCanvasFormat()""",
    )
    src = replace(
        src,
        "        try { device?.destroy?.() } catch {}\n        device = null",
        """        try { if (onUncapturedError) device?.removeEventListener?.('uncapturederror', onUncapturedError) } catch {}
        onUncapturedError = null
        try { device?.destroy?.() } catch {}
        device = null""",
    )
    src = replace(
        src,
        "      destroyed = true\n      try { device?.destroy?.() } catch {}",
        """      destroyed = true
      try { if (onUncapturedError) device?.removeEventListener?.('uncapturederror', onUncapturedError) } catch {}
      onUncapturedError = null
      try { device?.destroy?.() } catch {}""",
    )
    src = replace(
        src,
        "  const allocate = (size, usage) => device.createBuffer",
        "  const [text, frost] = await Promise.all([makeTextAtlas(device, format, paintRun), makeFrost(device, format)])\n"
        "  const allocate = (size, usage) => device.createBuffer",
    )
    src = replace(
        src,
        "    try { uniforms.destroy?.() } catch {}",
        "    text.destroy()\n    frost.destroy()\n    try { uniforms.destroy?.() } catch {}",
    )
    src = replace(
        src,
        "  return { prepare, encodeLayers, submitLayers, destroy }",
        "  return { prepare, encodeLayers, submitLayers, text, frost, destroy }",
    )
    src = replace(
        src,
        """      if (!layer.qTotal && !layer.sTotal) continue
      const max = Math.max(layer.qMax, layer.sMax)""",
        """      const max = Math.max(layer.qMax, layer.sMax, text.plan.max[layer.plane])""",
    )
    src = replace(
        src,
        "        if (sn > 0) queue('stroke', layer.sFirst ? layer.sFirst[b] : layer.sBase, sn)",
        """        if (sn > 0) queue('stroke', layer.sFirst ? layer.sFirst[b] : layer.sBase, sn)
        const key = layer.plane * 256 + b
        if (text.plan.counts[key]) {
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
    return (
        src[:a]
        + """        const mixed = showShapes && showLabels && !!baseInk
        passApi.text.prepare(mixed ? frame.runs : [], back.width, back.height, scale)
        const baseView = gpu.getCurrentTexture().createView({ format: target })
        const command = device.createCommandEncoder()
        // Blend on the linear render target. A second canvas is required
        // only when HTML editors or embedded surfaces live between layers.
        const hasOv = ovLayer.qTotal + ovLayer.sTotal > 0 || passApi.text.plan.max[1] >= 0
        const split = overlayGpu && hasOv && (
          frame.controls.some(c => c.role === ROLE.textField && !c.overlay) ||
          frame.surfaces.some(s => s.visible && !s.overlay))
        const strength = !split && ovLayer.qTotal ? frostOpacity(frame, w, h, decodeHalf) : 0
        if (strength) {
          passApi.encodeLayers(command, baseView, [baseLayer])
          passApi.frost.encode(command, baseView, w, h, strength, scale)
          passApi.encodeLayers(command, baseView, [ovLayer], 'load')
        } else if (split) {
          passApi.encodeLayers(command, baseView, [baseLayer])
        } else {
          passApi.encodeLayers(command, baseView, [baseLayer, ovLayer])
        }
        if (split || overlayDirty) {
          const ovView = overlayGpu.getCurrentTexture().createView({ format: target })
          passApi.encodeLayers(command, ovView, split ? [ovLayer] : [])
        }
        overlayDirty = !!split
        device.queue.submit([command.finish()])
        if (!strength && frame.wakeup.kind !== 'now') passApi.frost.release()
        // The labels-only inspector still uses Blood's original Canvas painter.
        if (!mixed || inkDirty) {
          const runs = mixed ? [] : frame.runs
          if (baseInk) labels(baseInk, runs, w, h, scale, overlayGpu ? 'base' : 'all', true)
          if (overlayInk) labels(overlayInk, runs, w, h, scale, 'overlay', true)
          inkDirty = !mixed
        }
        return true
      }
"""
        + src[b:]
    )


def adapt_render(src):
    if src.count("{s}px system-ui,sans-serif") != 5:
        raise ValueError("Check upstream sans-serif face bindings")
    src = src.replace("{s}px system-ui,sans-serif", "{s}px BloodInter,system-ui,sans-serif")
    src = gpu_text(src)
    src = replace(
        src,
        """        g.addColorStop(0, color(p + QUAD.fill))
        g.addColorStop(1, color(p + QUAD.secondInk))""",
        """        const decodeStop = off => {
          const rawA = half(off + 6)
          if (!(rawA > 0) || !Number.isFinite(rawA)) return null
          const a = Math.min(1, rawA)
          return [linToSrgbByte(half(off) / rawA), linToSrgbByte(half(off + 2) / rawA), linToSrgbByte(half(off + 4) / rawA), a]
        }
        const s0 = decodeStop(p + QUAD.fill)
        const s1 = decodeStop(p + QUAD.secondInk)
        g.addColorStop(0, s0 ? `rgba(${s0[0]},${s0[1]},${s0[2]},${s0[3]})` : s1 ? `rgba(${s1[0]},${s1[1]},${s1[2]},0)` : 'transparent')
        g.addColorStop(1, s1 ? `rgba(${s1[0]},${s1[1]},${s1[2]},${s1[3]})` : s0 ? `rgba(${s0[0]},${s0[1]},${s0[2]},0)` : 'transparent')""",
    )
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
    return src


def build(out, module=None):
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="bloodhero-wasm-") as tmp:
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
        (stage / "NOTICE.txt").write_bytes(
            (ROOT / "NOTICE").read_bytes() + b"\n\n" + (fonts / "OFL.txt").read_bytes()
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
