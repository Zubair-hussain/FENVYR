// The pad on the missing page: type with your own keyboard, or tap the letters.
const DEFAULT = "404 code not found", LONGEST = 90;
const pad = document.querySelector(".keys"), out = document.querySelector("#typed"), count = document.querySelector("#chars");
let text = DEFAULT, fresh = true;

// A to Z, then the four keys that are not letters.
const COLOURS = ["white", "blush", "lilac", "blue", "yellow", "green", "peach", "coral"];
const KEYS = [..."abcdefghijklmnopqrstuvwxyz"].map((c, i) => [c, c.toUpperCase(), COLOURS[i % COLOURS.length]]);
KEYS.push(["Backspace", "\u232B", "white"], [" ", "space", "blush"], ["Enter", "\u21B5", "lilac"], [".", ".", "blue"]);

const buttons = new Map();
for (const [key, print, color] of KEYS) {
  const b = document.createElement("button");
  b.type = "button"; b.className = "key " + color;
  const face = document.createElement("span"), mark = document.createElement("b");
  mark.textContent = print;
  if (print.length > 1) mark.className = "word";
  face.append(mark); b.append(face);
  b.setAttribute("aria-label", key === " " ? "Space" : print.length === 1 && key.length === 1 ? print : key);
  b.addEventListener("click", (e) => { press(key); if (e.detail) b.blur(); });
  pad.append(b); buttons.set(key, b);
}

function show() { out.textContent = text; count.textContent = text.length; }
// The first change replaces the message that was there to begin with.
function start() { if (fresh) text = ""; fresh = false; }
function add(c) { start(); if (text.length < LONGEST) text += c; show(); }
function erase() { start(); text = text.slice(0, -1); show(); }
function reset() { text = DEFAULT; fresh = true; show(); }
function flash(name) {
  const b = buttons.get(name);
  if (b) { b.classList.add("down"); setTimeout(() => b.classList.remove("down"), 140); }
}

function press(key) {
  if (key === "Backspace") erase();
  else add(key === "Enter" ? "\n" : key);
}

document.querySelector(".knob").addEventListener("click", (e) => { reset(); if (e.detail) e.currentTarget.blur(); });

addEventListener("keydown", (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey || e.key === "Tab") return;
  // Enter and space on a focused link or button keep their usual job.
  if ((e.key === "Enter" || e.key === " ") && e.target.closest("a, button")) return;
  if (e.key === "Escape") reset();
  else if (e.key === "Backspace") erase();
  else if (e.key === "Enter") add("\n");
  else if (e.key.length === 1) add(e.key);
  else return;
  e.preventDefault();
  flash(e.key.length === 1 ? e.key.toLowerCase() : e.key);
});
show();
