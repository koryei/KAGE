// Drives KAGE in a real Chrome window (hidden) the way a player would: it holds
// the keys down, takes screenshots at interesting moments and writes down what
// the dashboard showed. The critic reads what this produces.
//
// Usage: node drive.mjs <game url> <output folder>
// Needs Node 22 or newer (for the built-in WebSocket) and Chrome or Chromium.

import { writeFile, mkdir } from "node:fs/promises";
import path from "node:path";
import { launchChrome } from "./chrome.mjs";

const [gameUrl, outDir] = process.argv.slice(2);
if (!gameUrl || !outDir) {
  console.error("usage: node drive.mjs <game url> <output folder>");
  process.exit(2);
}

const KEYS = {
  W: { code: "KeyW", key: "w", windowsVirtualKeyCode: 87 },
  A: { code: "KeyA", key: "a", windowsVirtualKeyCode: 65 },
  S: { code: "KeyS", key: "s", windowsVirtualKeyCode: 83 },
  D: { code: "KeyD", key: "d", windowsVirtualKeyCode: 68 },
  R: { code: "KeyR", key: "r", windowsVirtualKeyCode: 82 },
  SPACE: { code: "Space", key: " ", windowsVirtualKeyCode: 32 },
  E: { code: "KeyE", key: "e", windowsVirtualKeyCode: 69 },
  T: { code: "KeyT", key: "t", windowsVirtualKeyCode: 84 },
};

const sleep = (seconds) => new Promise((done) => setTimeout(done, seconds * 1000));

async function connect(port, errors) {
  const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  const socket = new WebSocket(pages.find((p) => p.type === "page").webSocketDebuggerUrl);
  await new Promise((done, fail) => {
    socket.onopen = done;
    socket.onerror = fail;
  });

  let nextId = 0;
  const waiting = new Map();
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.id) {
      const { done, fail } = waiting.get(message.id);
      waiting.delete(message.id);
      message.error ? fail(new Error(message.error.message)) : done(message.result);
    } else if (message.method === "Runtime.exceptionThrown") {
      const details = message.params.exceptionDetails;
      errors.push(details.exception?.description ?? details.text);
    } else if (message.method === "Runtime.consoleAPICalled" && message.params.type === "error") {
      errors.push(message.params.args.map((a) => a.value ?? a.description).join(" "));
    }
  };

  return (method, params = {}) =>
    new Promise((done, fail) => {
      waiting.set(++nextId, { done, fail });
      socket.send(JSON.stringify({ id: nextId, method, params }));
    });
}

// Runs in the page. A 10 Hz telemetry poll misses most frame intervals and can
// miss the highest point of a jump. Start fresh after each screenshot or pause.
function startRecording() {
  const frames = [];
  let peak = 0;
  let previous;
  let id;
  function record(now) {
    if (previous !== undefined) frames.push(now - previous);
    previous = now;
    peak = Math.max(peak, JSON.parse(document.body.dataset.telemetry).altitude);
    id = requestAnimationFrame(record);
  }
  id = requestAnimationFrame(record);
  window.stopRecording = () => {
    cancelAnimationFrame(id);
    return { frames, peak };
  };
}

function frameStats(frames) {
  if (!frames.length) return { averageFrameMs: null, p95FrameMs: null };
  const sorted = frames.toSorted((a, b) => a - b);
  const mean = frames.reduce((sum, ms) => sum + ms, 0) / frames.length;
  return {
    averageFrameMs: Number(mean.toFixed(2)),
    p95FrameMs: Number(sorted[Math.ceil(0.95 * frames.length) - 1].toFixed(2)),
  };
}

/** The handful of numbers that say how a manoeuvre went. */
function summarise(runs) {
  const degrees = (radians) => Math.round(((radians * 180) / Math.PI) * 10) / 10;
  const out = {};
  for (const [name, { samples, frames, peak }] of Object.entries(runs)) {
    if (!samples.length) continue;
    const column = (key) => samples.map((s) => Number(s[key]) || 0);
    out[name] = {
      ...frameStats(frames),
      topKmh: Math.round(Math.max(...column("kmh"))),
      endKmh: Math.round(column("kmh").at(-1)),
      maxRollDegrees: degrees(Math.max(...column("roll").map(Math.abs))),
      maxPitchDegrees: degrees(Math.max(...column("pitch").map(Math.abs))),
      airborneSeconds: samples.filter((s) => s.airborne).length / 10,
      // Height of the car above sea level, so it includes the hill it is on.
      highestElevationMetres: Math.round(Math.max(...column("y")) * 10) / 10,
      lowestHealth: Math.round(Math.min(...column("health")) * 100) / 100,
      dents: Math.max(...column("dents")),
      propsBroken: Math.max(...column("broken")),
      // Falls below 120 when frames are so slow that the game runs in slow motion.
      slowestPhysicsHz: Math.round(Math.min(...column("hz"))),
    };
    if (name === "jump") {
      out[name].jumpApexMetres = Math.max(peak, ...column("altitude"));
    }
  }
  return out;
}

async function main() {
  await mkdir(outDir, { recursive: true });
  const errors = [];
  const shots = [];
  const runs = {};
  const { port, close } = await launchChrome();
  let send;

  const read = async (expression) =>
    (await send("Runtime.evaluate", { expression, returnByValue: true })).result.value;
  const key = (type, name) => send("Input.dispatchKeyEvent", { type, ...KEYS[name] });
  const down = (...names) => Promise.all(names.map((n) => key("rawKeyDown", n)));
  const up = (...names) => Promise.all(names.map((n) => key("keyUp", n)));

  // A lost graphics context still counts frames while drawing nothing, so a
  // healthy looking frame rate proves nothing without this check.
  let lost = false;
  const load = async (camera, place) => {
    lost = false;
    const url = new URL(gameUrl);
    if (place) url.searchParams.set("at", place);
    if (camera) url.searchParams.set("cam", camera);
    await send("Page.navigate", { url: url.href });
    for (let tries = 0; tries < 100; tries++) {
      await sleep(0.3);
      if (await telemetry()) {
        await sleep(2); // let the automatic exposure settle
        return;
      }
    }
    throw new Error(`the game never started drawing: ${errors.join(" | ")}`);
  };

  const telemetry = () =>
    read("JSON.parse(document.body?.dataset.telemetry || 'null')");

  // Holds keys for a while, noting what the car did ten times a second.
  const hold = async (run, keys, seconds) => {
    const result = (runs[run] ??= { samples: [], frames: [], peak: 0 });
    await down(...keys);
    await read(`(${startRecording})()`);
    for (let i = 0; i < seconds * 10; i++) {
      await sleep(0.1);
      const now = await telemetry();
      if (now) result.samples.push(now);
    }
    const { frames, peak } = await read("window.stopRecording()");
    await up(...keys);
    result.frames.push(...frames);
    result.peak = Math.max(result.peak, peak);
  };

  const checkGraphics = async (when) => {
    const gone = await read(
      "document.getElementById('game').getContext('webgl2').isContextLost()",
    );
    if (gone && !lost) errors.push(`the graphics context was lost (noticed at: ${when})`);
    lost ||= gone;
  };

  const shot = async (name, doing) => {
    await checkGraphics(name);
    const { data } = await send("Page.captureScreenshot", { format: "jpeg", quality: 88 });
    await writeFile(path.join(outDir, `${name}.jpg`), Buffer.from(data, "base64"));
    const dashboard = (await read("document.body.innerText")).replace(/\s+/g, " ");
    shots.push({ file: `${name}.jpg`, doing, dashboard });
  };

  try {
    send = await connect(port, errors);
    await send("Runtime.enable");
    await send("Page.enable");
    await send("Emulation.setDeviceMetricsOverride", {
      width: 1280,
      height: 800,
      deviceScaleFactor: 1,
      mobile: false,
    });

    for (const camera of ["side", "front", "high"]) {
      await load(camera);
      await shot(camera, `parked, ${camera} camera`);
    }

    await load();
    await shot("start", "parked downtown, chase camera");
    await hold("launch", ["W"], 4);
    await shot("accelerating", "full throttle for 4 seconds");
    await hold("brake", ["S"], 1.2);
    await shot("braking", "full brakes");

    await load(undefined, "spawn");
    await hold("corner", ["W"], 2.5);
    await hold("corner", ["W", "A"], 1);
    await shot("turning", "hard left at speed");

    await load(undefined, "runway");
    await hold("run-up", ["W"], 2.5);
    await hold("handbrake", ["A", "SPACE"], 1);
    await shot("handbrake", "handbrake slide: look for smoke and skid marks");

    await load(undefined, "spawn");
    await hold("crash", ["W"], 1.5);
    await hold("crash", ["W", "A"], 4);
    await shot("crash", "steered off the road into street furniture and buildings");

    await load(undefined, "hills");
    await shot("hills", "at the foot of the steep streets");
    await hold("jump", ["W"], 5);
    await shot("jump", "full throttle over the crests");
    await hold("jump", ["W"], 1.5);
    await shot("landing", "after the jump");

    await load(undefined, "bridge");
    await hold("bridge", ["W"], 3);
    await shot("bridge", "driving on the suspension bridge");

    await load(undefined, "runway");
    await shot("runway", "coastal airfield with the parked jet");

    await load(undefined, "helipad");
    await shot("helipad", "car beside the helicopter");
    await down("E");
    await up("E");
    await hold("flight", ["SPACE"], 8);
    await hold("flight", ["W"], 3);
    await shot("flying", "flying the helicopter");

    await load(undefined, "spawn");
    await down("T");
    await up("T");
    await sleep(0.5);
    await shot("tuner", "live handling tuner open");

    await writeFile(
      path.join(outDir, "report.json"),
      JSON.stringify({ shots, errors, summary: summarise(runs) }, null, 2),
    );
    console.log(`${shots.length} screenshots, ${errors.length} errors`);
    for (const error of errors) console.log(`  ${error.split("\n")[0]}`);
  } finally {
    await close();
  }
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
