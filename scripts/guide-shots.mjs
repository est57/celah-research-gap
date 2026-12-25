// Takes the pictures of the user guide from the browser preview (sample data), as listed
// in guide-shots.json, with numbers on the parts the text explains.
// Start the preview with `npm run dev`, then run `node scripts/guide-shots.mjs [name ...]`.
import { mkdirSync, readFileSync } from "node:fs";
import { chromium } from "@playwright/test";

const BASE = process.env.BASE ?? "http://127.0.0.1:1420";
const OUT = "docs/panduan/gambar";
const WIDTH = 1200;
const WORKERS = 4;
// What only the preview shows: its notices, and a collection count of 0.
const HIDE = ".notice:not(.pdf-ai-consent):not(.keep), .nav-item .count, .opt-hint, .statusbar { display: none !important; }";

/** Runs in the page: the element for ".css" or [".css", "text it starts with"], on screen if possible. */
function find([sel, text]) {
  const all = [...document.querySelectorAll(sel)].filter((e) => e.getClientRects().length && e.textContent.trim().startsWith(text));
  const seen = (e) => {
    const r = e.getBoundingClientRect();
    return e.contains(document.elementFromPoint(r.left + Math.min(12, r.width / 2), r.top + Math.min(12, r.height / 2)));
  };
  return all.find(seen) ?? all[0];
}
const pair = (target) => (Array.isArray(target) ? target : [target, ""]);

async function act(page, target, what) {
  const ok = await page.evaluate(([src, t, w]) => {
    const el = new Function(`return (${src})`)()(t);
    if (!el) return false;
    if (w === "click") el.click();
    else el.scrollIntoView({ block: "start" });
    return true;
  }, [find.toString(), pair(target), what]);
  if (!ok) throw new Error(`not found: ${pair(target).join(" ")}`);
  await page.waitForTimeout(700);
}

/** Draws the numbers: beside plain text, and on the top left corner of anything else. */
async function number(page, marks) {
  const missing = await page.evaluate(([src, targets]) => {
    const look = new Function(`return (${src})`)();
    return targets.filter((t, i) => {
      const el = look(t);
      if (!el) return true;
      const r = el.getBoundingClientRect();
      if (r.top < 0 || r.top > innerHeight - 10) return true;
      const text = el.matches("span, label, h2, strong, p, input[type=radio], input[type=checkbox]");
      const [x, y] = text ? [r.left - 25, r.top + Math.min(r.height, 24) / 2 - 11] : [r.left - 14, r.top - 13];
      const dot = document.createElement("div");
      dot.textContent = String(i + 1);
      dot.style.cssText = `position:fixed;z-index:9999;left:${Math.max(2, x)}px;top:${Math.max(2, y)}px;width:22px;height:22px;border-radius:50%;background:#c2410c;color:#fff;font:700 13px/22px sans-serif;text-align:center;box-shadow:0 0 0 2px #fff`;
      document.body.append(dot);
      return false;
    });
  }, [find.toString(), marks.map(pair)]);
  if (missing.length) throw new Error(`no element for ${JSON.stringify(missing)}`);
}

/** The area around the given elements, or the whole window. */
async function area(page, selectors, width, height) {
  if (!selectors) return { x: 0, y: 0, width, height: height - 26 }; // without the empty status bar row
  const boxes = await Promise.all(selectors.map((s) => page.locator(s).first().boundingBox()));
  const [x, y] = [Math.min(...boxes.map((b) => b.x)), Math.min(...boxes.map((b) => b.y))].map((v, i) => Math.max(0, v - (i ? 3 : 26)));
  const right = Math.min(width, Math.max(...boxes.map((b) => b.x + b.width)) + 8);
  const bottom = Math.min(height, Math.max(...boxes.map((b) => b.y + b.height)) + 3);
  return { x, y, width: right - x, height: bottom - y };
}

async function shoot(browser, s) {
  const { width = WIDTH, height = 900 } = s;
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1.5 });
  await page.addInitScript(() => localStorage.setItem("celah.display", JSON.stringify({ theme: "light", language: "id" })));
  await page.goto(BASE);
  await page.waitForTimeout(900);
  await page.addStyleTag({ content: HIDE + (s.style ?? "") });
  await act(page, [".nav-item", s.screen], "click");
  if (s.tab) await act(page, [".tab", s.tab], "click");
  for (const c of s.click ?? []) await act(page, c, "click");
  if (s.to) await act(page, s.to, "scroll");
  await number(page, s.marks ?? []);
  await page.screenshot({ path: `${OUT}/${s.name}.png`, clip: await area(page, s.clip, width, height) });
  await page.close();
}

mkdirSync(OUT, { recursive: true });
const only = process.argv.slice(2);
const queue = JSON.parse(readFileSync("scripts/guide-shots.json", "utf8")).filter((s) => !only.length || only.some((o) => s.name.includes(o)));
const browser = await chromium.launch();
await Promise.all(Array.from({ length: WORKERS }, async () => {
  for (let s = queue.shift(); s; s = queue.shift()) {
    await shoot(browser, s).catch((e) => {
      console.error(`${s.name}: ${e.message}`);
      process.exitCode = 1;
    });
  }
}));
await browser.close();
