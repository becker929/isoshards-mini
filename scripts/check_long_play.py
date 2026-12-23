#!/usr/bin/env python3
"""Two things a phone needs: drawing that does not eat memory, and coming back to the same place.
Needs Google Chrome. Reads index.html from disk, so no server is touched."""
import json, os, pathlib, shutil, sys, tempfile, time

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from render_video import SEED_JS, Chrome  # noqa: E402

PAGE = (ROOT / "index.html").as_uri()
bad = []


def ok(name, passed, seen=""):
    print(("ok   " if passed else "FAIL ") + name + (f"  ({seen})" if seen != "" else ""))
    if not passed:
        bad.append(name)


def open_page(chrome, url, ready):
    chrome.call("Page.navigate", url=url)
    end = time.time() + 20
    while time.time() < end:
        try:
            if chrome.js(f"document.readyState === 'complete' && {ready}"):
                return
        except (RuntimeError, KeyError):
            pass
        time.sleep(0.05)
    raise SystemExit("The page did not open")


def fresh():
    profile = tempfile.mkdtemp()
    chrome = Chrome(profile)
    phone(chrome)
    return chrome, profile


def phone(chrome):
    chrome.call("Emulation.setDeviceMetricsOverride", width=390, height=844, deviceScaleFactor=1, mobile=True)
    chrome.call("Page.enable")


def memory():
    """Every machine at once, four minutes of play, day and night"""
    chrome, profile = fresh()
    try:
        chrome.call("Page.addScriptToEvaluateOnNewDocument", source=SEED_JS % 5)
        open_page(chrome, PAGE + "#film", "!!window.GAME")
        count = chrome.js("""(() => { GAME.stage('settle', 'calm', 'set shift 30');
          for (const r of GAME.REGIONS) if (r.n) GAME.stage('land r' + r.n);
          const types = Object.keys(GAME.TYPES).filter((t) => t !== 'hab' && t !== 'beacon'); let i = 0;
          for (const p of GAME.plots()) if (!GAME.getMachine(p.id) && i < types.length) GAME.stage(`machine ${p.id} ${types[i++]}`);
          GAME.wholeBase(); window.clk = 100; return new Set(GAME.state.machines.map((m) => m.type)).size; })()""")
        sizes = []
        for _ in range(12):
            chrome.js("GAME.stage('set pwr 200','set h2o 90','set o2 90','set bio 90'); for (let i = 0; i < 600; i++) { clk += 1/30; GAME.frame(1/30, clk); } 0")
            sizes.append(chrome.js("PAINTS.size"))
        ok("many kinds of machine on the land", count >= 20, count)
        ok("the drawing cache stays small", max(sizes) <= 200, sizes)
        ok("and it stops growing", sizes[-1] - sizes[5] <= 12)
    finally:
        chrome.close()
        shutil.rmtree(profile, ignore_errors=True)


LOOK = """JSON.stringify({ time: state.time, machines: state.machines.length, parts: state.parts, x: camPanX, y: camPanY, yaw: camYaw, zoom: camZoom,
  speed: simSpeed, sheet: sheet && [sheet.kind, sheet.id], crew: selectedCrewId, waiting, said: elToast.textContent })"""


def comes_back(sheet):
    """The page dies without warning, then opens again"""
    chrome, profile = fresh()
    try:
        open_page(chrome, PAGE, "typeof state === 'object' && !!state")
        time.sleep(3)
        chrome.js("""wasmSim.stage('settle', 'calm', 'set parts 200', 'land r1'); syncState(); flushUi(); setSimSpeed(2);
          camGoal = null; camYaw = camTargetYaw = 1.1; camZoom = 0.9; camPanX = 40; camPanY = -60; 0""")
        if sheet:
            chrome.js("openSheet({ kind: 'mach', id: state.machines[1].id }); 0")
        time.sleep(2.5)
        chrome.js("build(plots().find((p) => !getMachine(p.id)).id, 'battery'); 0")
        time.sleep(1.3)
        before = json.loads(chrome.js(LOOK))
        crash(chrome)
        open_page(chrome, PAGE, "typeof state === 'object' && !!state && waiting")
        time.sleep(1.5)
        after = json.loads(chrome.js(LOOK))
        name = "with a panel open" if sheet else "with nothing open"
        ok(f"{name}: under 3 seconds of play lost", 0 <= before["time"] - after["time"] <= 3 * 2, round(before["time"] - after["time"], 2))
        ok(f"{name}: the last order is kept", after["machines"] == before["machines"] and after["parts"] == before["parts"])
        ok(f"{name}: the camera is where it was", all(abs(before[k] - after[k]) < 0.02 * (100 if k in "xy" else 1) for k in ("x", "y", "yaw", "zoom")),
           [round(after[k], 2) for k in ("x", "y", "yaw", "zoom")])
        ok(f"{name}: same speed and panel", after["speed"] == before["speed"] and after["sheet"] == before["sheet"], after["sheet"])
        time.sleep(1)
        ok(f"{name}: time waits", json.loads(chrome.js(LOOK))["time"] == after["time"] and "Tap to go on" in after["said"], after["said"])
        for kind in ("mousePressed", "mouseReleased"):
            chrome.call("Input.dispatchMouseEvent", type=kind, x=200, y=200, button="left", clickCount=1)
        time.sleep(1)
        ok(f"{name}: one tap goes on", json.loads(chrome.js(LOOK))["time"] > after["time"])
    finally:
        chrome.close()
        shutil.rmtree(profile, ignore_errors=True)


def crash(chrome):
    """Kill the page the way a phone short of memory does: nothing in it gets to run again.
    The dead page cannot answer, so this does not wait, and goes on in a new tab."""
    os.write(chrome.to_w, json.dumps({"id": 0, "method": "Page.crash", "sessionId": chrome.session}).encode() + b"\0")
    time.sleep(0.5)
    chrome.session = None
    target = chrome.call("Target.createTarget", url="about:blank")["targetId"]
    chrome.session = chrome.call("Target.attachToTarget", targetId=target, flatten=True)["sessionId"]
    phone(chrome)


if __name__ == "__main__":
    memory()
    comes_back(False)
    comes_back(True)
    print("All good." if not bad else f"{len(bad)} failed.")
    sys.exit(bool(bad))
