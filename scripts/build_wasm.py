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
        "        overlay: !!(flags & CTRL_OVERLAY),",
        """        passive: !!(d.getUint16(A11Y.reserved, true) & 2),
        invalid: !!(flags & 64),
        multiline: !!(d.getUint16(A11Y.reserved, true) & 1),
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
    # Use the public ABI. Do not fork the renderer, clock, pointer queue, text or IME algorithms.
    src = replace(
        src,
        "if (typeof document !== 'undefined' && document.getElementById('surface')) {\n  start().catch(fail)\n}",
        "",
    )
    src = replace(
        src,
        "    teardown.announce = announcer.announce",
        """    teardown.announce = announcer.announce
    teardown.studio = () => ui.studio()
    teardown.configure = options => {
      if (tornDown || ui.dead || !ui.configure(options)) return false
      return !!send()
    }
    if (opts.initial && !ui.configure(opts.initial)) throw Error('Unsupported gallery configuration')""",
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
        "        if (input) b.syncEditor(c, frame)",
        """        if (input) {
          b.placeholder = c.name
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
        const isPlainButton = !input && c.role !== ROLE.switch && !isRadio""",
    )
    src = replace(
        src,
        "        if (isPlainButton && (c.flags & A11Y_FLAG.expanded)) b.setAttribute('aria-expanded', 'true')",
        """        if (isPlainButton && (c.flags & A11Y_FLAG.expanded)) b.setAttribute('aria-expanded', 'true')
        else if (isPlainButton && c.value === 'Collapsed') b.setAttribute('aria-expanded', 'false')""",
    )
    src = replace(
        src,
        """        if (c.role === ROLE.switch) {
          const wantRole = isMixedSwitch ? 'checkbox' : 'switch'""",
        """        if (c.role === ROLE.switch || isRadio) {
          const wantRole = isRadio ? 'radio' : isMixedSwitch || !c.value ? 'checkbox' : 'switch'""",
    )
    return replace(
        src,
        "        const desc = !input && c.value && c.value !== c.name && !isMixedSwitch ? c.value : ''",
        "        const desc = isPlainButton && c.value && c.value !== c.name ? c.value : ''",
    )


def adapt_render(src):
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
    return replace(
        src, "      ink.fillText(text, tx, cy)", "      ink.fillText(text, tx, cy, w)"
    )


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
        shutil.copyfile(ROOT / "NOTICE", stage / "NOTICE.txt")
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
