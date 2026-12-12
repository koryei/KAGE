// Drives KAGE in a real Chrome window (hidden) the way a player would: it holds
// the keys down, takes screenshots at interesting moments and writes down what
// the dashboard showed. The critic reads what this produces.
//
// Usage: node drive.mjs <game url> <output folder>
// Needs Node 22 or newer (for the built-in WebSocket) and Google Chrome.

import { spawn } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";

const [gameUrl, outDir] = process.argv.slice(2);
if (!gameUrl || !outDir) {
  console.error("usage: node drive.mjs <game url> <output folder>");
  process.exit(2);
}

const CHROME =
  process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const KEYS = {
  W: { code: "KeyW", key: "w", windowsVirtualKeyCode: 87 },
  A: { code: "KeyA", key: "a", windowsVirtualKeyCode: 65 },
  S: { code: "KeyS", key: "s", windowsVirtualKeyCode: 83 },
  D: { code: "KeyD", key: "d", windowsVirtualKeyCode: 68 },
  R: { code: "KeyR", key: "r", windowsVirtualKeyCode: 82 },
  SPACE: { code: "Space", key: " ", windowsVirtualKeyCode: 32 },
};

const sleep = (seconds) => new Promise((done) => setTimeout(done, seconds * 1000));

/** Starts Chrome and returns a function that sends it DevTools commands. */
async function openChrome(profile, errors) {
  const chrome = spawn(CHROME, [
    "--headless=new",
    "--remote-debugging-port=0",
    `--user-data-dir=${profile}`,
    "--use-angle=metal",
    "--ignore-gpu-blocklist",
    "--window-size=1280,800",
    "--mute-audio",
    "about:blank",
  ]);

  // Chrome writes the port it picked into its profile folder.
  let port;
  for (let tries = 0; tries < 100 && !port; tries++) {
    await sleep(0.2);
    port = await readFile(path.join(profile, "DevToolsActivePort"), "utf8")
      .then((text) => text.split("\n")[0])
      .catch(() => undefined);
  }
  if (!port) throw new Error("Chrome did not start");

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

  const send = (method, params = {}) =>
    new Promise((done, fail) => {
      waiting.set(++nextId, { done, fail });
      socket.send(JSON.stringify({ id: nextId, method, params }));
    });

  return { send, close: () => chrome.kill() };
}

async function main() {
  await mkdir(outDir, { recursive: true });
  const profile = await mkdtemp(path.join(tmpdir(), "kage-playtest-"));
  const errors = [];
  const shots = [];
  const { send, close } = await openChrome(profile, errors);

  const read = async (expression) =>
    (await send("Runtime.evaluate", { expression, returnByValue: true })).result.value;
  const key = (type, name) => send("Input.dispatchKeyEvent", { type, ...KEYS[name] });
  const down = (...names) => Promise.all(names.map((n) => key("rawKeyDown", n)));
  const up = (...names) => Promise.all(names.map((n) => key("keyUp", n)));

  const load = async (camera) => {
    const url = new URL(gameUrl);
    if (camera) url.searchParams.set("cam", camera);
    await send("Page.navigate", { url: url.href });
    for (let tries = 0; tries < 100; tries++) {
      await sleep(0.3);
      if (/\d+ FPS/.test(await read("document.body.innerText"))) {
        await sleep(2); // let the automatic exposure settle
        return;
      }
    }
    throw new Error(`the game never started drawing: ${errors.join(" | ")}`);
  };

  const shot = async (name, doing) => {
    const { data } = await send("Page.captureScreenshot", { format: "jpeg", quality: 88 });
    await writeFile(path.join(outDir, `${name}.jpg`), Buffer.from(data, "base64"));
    const dashboard = (await read("document.body.innerText")).replace(/\s+/g, " ");
    shots.push({ file: `${name}.jpg`, doing, dashboard });
  };

  try {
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
    await shot("start", "parked, chase camera");

    await down("W");
    await sleep(3);
    await shot("accelerating", "full throttle for 3 seconds");
    await down("A");
    await sleep(0.7);
    await shot("turning", "full throttle, hard left for 0.7 seconds");
    await up("W", "A");
    await down("S");
    await sleep(0.8);
    await shot("braking", "full brakes");
    await up("S");

    await down("R");
    await up("R");
    await sleep(1.5);
    await down("W");
    await sleep(2.5);
    await down("A", "SPACE");
    await sleep(0.8);
    await shot("handbrake", "handbrake turn");
    await up("W", "A", "SPACE");

    await down("R");
    await up("R");
    await sleep(1.5);
    await down("W");
    await sleep(1.5);
    await down("A");
    await sleep(4);
    await shot("crash", "steered into the buildings at speed and kept the throttle down");
    await up("W", "A");

    await writeFile(
      path.join(outDir, "report.json"),
      JSON.stringify({ shots, errors }, null, 2),
    );
    console.log(`${shots.length} screenshots, ${errors.length} errors`);
  } finally {
    close();
    await sleep(0.5);
    await rm(profile, { recursive: true, force: true });
  }
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
