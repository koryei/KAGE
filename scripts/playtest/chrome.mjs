import { spawn } from "node:child_process";
import { once } from "node:events";
import { constants } from "node:fs";
import { access, mkdtemp, readFile, readdir, rm } from "node:fs/promises";
import { homedir, tmpdir } from "node:os";
import path from "node:path";
import { setTimeout as delay } from "node:timers/promises";

async function findChrome() {
  if (process.env.CHROME) return process.env.CHROME;
  if (process.platform === "darwin") {
    return "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
  }

  const dirs = (process.env.PATH ?? "").split(path.delimiter).filter(Boolean);
  const candidates = ["chromium", "google-chrome", "chromium-browser", "google-chrome-stable"]
    .flatMap((name) => dirs.map((dir) => path.join(dir, name)));
  const cache = path.join(homedir(), ".cache", "ms-playwright");
  const builds = await readdir(cache).catch(() => []);
  for (const build of builds.sort((a, b) => b.localeCompare(a, "en", { numeric: true }))) {
    if (!build.startsWith("chromium-")) continue;
    for (const dir of ["chrome-linux64", "chrome-linux"]) {
      candidates.push(path.join(cache, build, dir, "chrome"));
    }
  }
  for (const file of candidates) {
    if (await access(file, constants.X_OK).then(() => true, () => false)) return file;
  }
  throw new Error("Chrome or Chromium not found. Set CHROME to the browser executable.");
}

function graphicsFlags() {
  if (process.platform === "darwin") return ["--use-angle=metal"];
  return ["--enable-webgl", "--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"];
}

export async function launchChrome() {
  const executable = await findChrome();
  const profile = await mkdtemp(path.join(tmpdir(), "kage-playtest-"));
  const chrome = spawn(executable, [
    "--headless=new",
    "--remote-debugging-port=0",
    `--user-data-dir=${profile}`,
    ...graphicsFlags(),
    "--ignore-gpu-blocklist",
    "--window-size=1280,800",
    "--mute-audio",
    "about:blank",
  ]);
  const close = async () => {
    if (chrome.kill()) await once(chrome, "close");
    await rm(profile, { recursive: true, force: true, maxRetries: 3 });
  };

  let diagnostics = "";
  chrome.stderr.on("data", (chunk) => { diagnostics = (diagnostics + chunk).slice(0, 2048); });
  try {
    await once(chrome, "spawn");
    // Chrome writes the port it picked into its profile folder.
    for (let tries = 0; tries < 100; tries++) {
      await delay(200);
      if (chrome.exitCode !== null || chrome.signalCode) {
        throw new Error(`Chrome exited: ${diagnostics.split("\n")[0]}`);
      }
      const port = await readFile(path.join(profile, "DevToolsActivePort"), "utf8")
        .then((text) => text.split("\n")[0])
        .catch(() => undefined);
      if (port) return { port, close };
    }
    throw new Error("Chrome did not start");
  } catch (error) {
    await close();
    throw error;
  }
}
