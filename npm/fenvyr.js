#!/usr/bin/env node
// Starts Fenvyr. The first time, and after an update of this package, it gets the
// programs with the install script that is part of the package, which checks their hash.
"use strict";
const { spawn, spawnSync } = require("node:child_process");
const { existsSync, readdirSync } = require("node:fs");
const { homedir } = require("node:os");
const { delimiter, join } = require("node:path");
const { createInterface } = require("node:readline/promises");
const { version } = require("../package.json");

const windows = process.platform === "win32", exe = windows ? ".exe" : "";
const base = process.env.FENVYR_HOME || join(homedir(), ".fenvyr"), app = join(base, "app");
// These work without a model.
const PLAIN = /^(errors|undo|search|find|symbol|docs|index|sightaud|cloud|seo|access|connect|disconnect|claude|openai|figma|canva|github|gitlab|notion|slack|update|plugins?|models|trust|untrust|status|help|-h|--help|--version)$/;
const OPTIONS = { "--small": "-Small", "--large": "-Large", "--create": "-Create" };

// Runs one of our scripts and tells whether it worked.
function script(file, options) {
  const env = { FENVYR_DOWNLOAD: `https://github.com/Zubair-hussain/FENVYR/releases/download/v${version}`, ...process.env, FENVYR_NO_PATH: "1", FENVYR_BIN: join(base, "bin") };
  // npm already puts the command on the PATH, so the script has nothing to say about it.
  if (!windows) env.PATH = `${env.PATH}${delimiter}${env.FENVYR_BIN}`;
  // Newer PowerShells leave a list of modules here that Windows PowerShell cannot load.
  else for (const k of Object.keys(env)) if (/^psmodulepath$/i.test(k)) delete env[k];
  const run = windows
    ? ["powershell.exe", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", `${file}.ps1`, ...options.map((o) => OPTIONS[o] || "-NoModels")]]
    : ["sh", [`${file}.sh`, ...options]];
  // What the scripts say goes to stderr, so it never mixes with the output of a command.
  return spawnSync(...run, { env, stdio: ["ignore", 2, 2] }).status === 0;
}

function installed() {
  const said = spawnSync(join(app, `fenvyr-engine${exe}`), ["--version"], { encoding: "utf8" }).stdout || "";
  return existsSync(join(app, `fenvyr${exe}`)) ? (/\d+\.\d+\.\d+/.exec(said) || [""])[0] : "";
}

function older(a, b) {
  const [x, y] = [a, b].map((v) => v.split("-")[0].split(".").map(Number)), i = x.findIndex((n, k) => n !== y[k]);
  return i >= 0 && x[i] < y[i];
}

// With the cloud models connected, nothing has to be downloaded.
const hasModel = () => existsSync(join(base, "cloud.json")) || existsSync(join(base, "models")) && readdirSync(join(base, "models")).some((f) => f.endsWith(".gguf"));

async function main(args) {
  const setup = args[0] === "setup";
  if (setup && args.slice(1).some((a) => !OPTIONS[a])) throw new Error("use: fenvyr setup [--small | --large] [--create]");
  const have = installed();
  if (!have || older(have, version)) {
    console.error(have ? `Updating Fenvyr ${have} to ${version}` : `Getting Fenvyr ${version}, about 20 MB`);
    if (!script(join(__dirname, "..", "install"), ["--no-models"]) && !have) throw new Error("the installation did not finish. Run the same command again");
  }
  const models = (options) => { if (!script(join(app, "scripts", "setup"), options)) throw new Error("the model could not be set up. Run: fenvyr setup"); };
  if (setup) { models(args.slice(1)); console.error("Ready. Start it in your project with: fenvyr"); return 0; }

  if (!hasModel() && !args.some((a) => PLAIN.test(a))) {
    const hint = "Get it with: fenvyr setup (1.1 GB), fenvyr setup --small (0.4 GB) or fenvyr setup --large (4.7 GB)";
    if (process.stdin.isTTY && process.stderr.isTTY) {
      const ask = createInterface({ input: process.stdin, output: process.stderr });
      const answer = await ask.question("Fenvyr needs a model for code, 1.1 GB. It is downloaded once and then works offline.\nDownload it now? [Y/n] "); ask.close();
      if (/^\s*(y|yes)?\s*$/i.test(answer)) models([]); else console.error(hint);
    } else console.error(`No model for code yet. ${hint}`);
  }

  return new Promise((done, fail) => {
    const child = spawn(join(app, `fenvyr${exe}`), args, { stdio: "inherit" });
    // Ctrl+C reaches the program itself; this one waits for it to close properly.
    process.on("SIGINT", () => {}); for (const s of ["SIGTERM", "SIGHUP"]) process.on(s, () => child.kill(s));
    child.on("error", fail); child.on("exit", (code) => done(code ?? 1));
  });
}

main(process.argv.slice(2)).then((code) => { process.exitCode = code; }, (e) => { console.error(`error: ${e.message}`); process.exitCode = 2; });
