// Exports the icons (see scripts/icons.sh and design/icons/README.md). One browser page draws each
// SVG at its exact size, so nothing is ever resized from a bigger picture.
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const SRC = join(ROOT, "design/icons");
const STAMP = join(SRC, "exported.json");
const ID = "io.github.lin8x.fluidbudgeting";
const read = (p) => readFileSync(join(SRC, p), "utf8");
const list = (d) => readdirSync(join(SRC, d)).filter((f) => f.endsWith(".svg")).sort();
const sha = (b) => createHash("sha256").update(b).digest("hex");

// ---- are the exports current? ----
const sources = ["variants.json", ...["app", "avatars", "empty", "glyphs/material", "glyphs/fluent"].flatMap((d) => list(d).map((f) => `${d}/${f}`))];
const sourceHash = sha(sources.map((f) => f + "\n" + read(f).replaceAll("\r\n", "\n")).join("\n") + readFileSync(fileURLToPath(import.meta.url), "utf8").replaceAll("\r\n", "\n"));
if (process.argv.includes("--check")) {
  const stamp = existsSync(STAMP) ? JSON.parse(readFileSync(STAMP, "utf8")) : { files: [] };
  const missing = stamp.files.filter((f) => !existsSync(join(ROOT, f)));
  if (stamp.source !== sourceHash || missing.length) {
    console.error(missing.length ? `Missing icon exports:\n  ${missing.join("\n  ")}` : "design/icons changed since the icons were exported.");
    console.error("Run scripts/icons.sh and commit the result.");
    process.exit(1);
  }
  console.log(`Icons are current (${stamp.files.length} files)`);
  process.exit(0);
}

// ---- composing ----
const { variants } = JSON.parse(read("variants.json"));
const inner = (svg) => svg.replace(/^[\s\S]*?<svg[^>]*>/, "").replace(/<\/svg>\s*$/, "");
const ART = { big: inner(read("app/wallet.svg")), small: inner(read("app/wallet-small.svg")), mono: inner(read("app/wallet-mono.svg")) };

// The Big Sur grid: an 824 px rounded square with continuous corners, centered on a 1024 px canvas.
const BODY = (() => {
  const x = 100, w = 824, r = 185.4, R = x + w, n = (v) => +v.toFixed(2);
  const c = [[1.52866483, 0], [1.08849323, 0], [0.86840689, 0], [0.631494, 0.074911], [0.372824, 0.169059], [0.169059, 0.372824], [0.074911, 0.631494], [0, 0.868407], [0, 1.088493], [0, 1.52866483]].map(([a, b]) => [a * r, b * r]);
  const rev = [...c].reverse();
  const corner = (p) => { const s = p.map(([a, b]) => `${n(a)} ${n(b)}`); return `L${s[0]}C${s[1]} ${s[2]} ${s[3]}C${s[4]} ${s[5]} ${s[6]}C${s[7]} ${s[8]} ${s[9]}`; };
  return `M${n(x + 1.52866483 * r)} ${x}` + corner(c.map(([a, b]) => [R - a, x + b])) + corner(rev.map(([a, b]) => [R - a, R - b])) + corner(c.map(([a, b]) => [x + a, R - b])) + corner(rev.map(([a, b]) => [x + a, x + b])) + "Z";
})();
const stops = (id, [a, b]) => `<linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`;
const glow = (v) => (v === "dark" ? 0.16 : 0.38);
const svgOpen = (box, w, h) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${box}" width="${w}" height="${h}">`;
const backdrop = (v) => stops("bg", variants[v].background) + `<radialGradient id="glow" cx=".5" cy="0" r=".75"><stop offset="0" stop-color="#fff" stop-opacity="${glow(v)}"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>`;

function object(v, small) {
  const o = variants[v];
  if (o.object !== "mono") return small ? ART.small : ART.big;
  return `<defs>${stops("mono", o.mono)}<filter id="mono-drop" x="-30%" y="-30%" width="160%" height="170%"><feGaussianBlur in="SourceAlpha" stdDeviation="20"/><feOffset dy="20" result="o"/><feFlood flood-color="#07122b" flood-opacity=".34"/><feComposite in2="o" operator="in"/><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs>` +
    `<g ${small ? "" : 'filter="url(#mono-drop)" '}fill="url(#mono)" transform="translate(512 512) scale(${small ? 1 : 0.86}) translate(-512 -512)">${ART.mono}</g>`;
}
/** The framed icon: shadow, rounded square, object, edge light. */
function framed(v, px, small = px <= 32) {
  return svgOpen(small ? "72 72 880 880" : "0 0 1024 1024", px, px) +
    `<defs>${backdrop(v)}<linearGradient id="edge" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".8"/><stop offset=".35" stop-color="#fff" stop-opacity=".05"/><stop offset=".8" stop-opacity="0"/><stop offset="1" stop-opacity=".22"/></linearGradient><filter id="soft" x="-15%" y="-15%" width="130%" height="135%"><feGaussianBlur stdDeviation="14"/></filter><clipPath id="body"><path d="${BODY}"/></clipPath></defs>` +
    (small ? "" : `<g id="shadow"><path d="${BODY}" transform="translate(0 14)" opacity=".32" filter="url(#soft)"/></g>`) +
    `<g clip-path="url(#body)"><g id="background"><path d="${BODY}" fill="url(#bg)"/><rect x="100" y="100" width="824" height="620" fill="url(#glow)"/></g><g id="object">${object(v, small)}</g></g>` +
    `<g id="edge-light" clip-path="url(#body)"><path d="${BODY}" fill="none" stroke="url(#edge)" stroke-width="${small ? 20 : 12}"/></g></svg>`;
}
/** Edge to edge, for platforms that cut their own shape. span: how much of the canvas shows (824 = the body). */
function bleed(v, w, h = w, span = 824, small = false) {
  const wide = (span * w) / h, x = 512 - wide / 2, y = 512 - span / 2;
  return svgOpen(`${x} ${y} ${wide} ${span}`, w, h) + `<defs>${backdrop(v)}</defs><rect x="${x}" y="${y}" width="${wide}" height="${span}" fill="url(#bg)"/><rect x="${x}" y="${y}" width="${wide}" height="${span * 0.75}" fill="url(#glow)"/>${object(v, small)}</svg>`;
}
/** Only the object, on nothing. */
const bare = (v, px, span = 824) => svgOpen(`${512 - span / 2} ${512 - span / 2} ${span} ${span}`, px, px) + object(v, false) + "</svg>";
const mono = (px, color, span, bg = "") => svgOpen(`${512 - span / 2} ${512 - span / 2} ${span} ${span}`, px, px) + (bg ? `<rect width="1024" height="1024" fill="${bg}"/>` : "") + `<defs>${stops("m", Array.isArray(color) ? color : [color, color])}</defs><g fill="url(#m)">${ART.mono}</g></svg>`;
/** Round legacy launcher icon. */
const round = (v, px) => svgOpen("0 0 1024 1024", px, px) + `<clipPath id="c"><circle cx="512" cy="512" r="470"/></clipPath><g clip-path="url(#c)">${bleed(v, 1024, 1024, 940).replace("<svg ", '<svg x="0" y="0" ')}</g></svg>`;
/** A banner with the name beside the wallet: TV, store and social pictures. */
function banner(w, h, name, line = "") {
  const s = h / 500, box = 400 * s, x = (line ? 70 : 30) * s, tx = x + box + 20 * s, size = (line ? 66 : 80) * s;
  const text = name.map((t, i) => `<text x="${tx}" y="${h / 2 + (i - (name.length - 1) / 2) * size * 1.12 + size * 0.34 - (line ? 26 * s : 0)}" font-size="${size}" font-weight="700" letter-spacing="${-size * 0.02}">${t}</text>`).join("");
  return svgOpen(`0 0 ${w} ${h}`, w, h) + `<defs>${backdrop("default")}</defs><rect width="${w}" height="${h}" fill="url(#bg)"/>${framed("default", 1024).replace(/^<svg [^>]*>/, `<svg x="${x}" y="${(h - box) / 2}" width="${box}" height="${box}" viewBox="0 0 1024 1024">`).replaceAll(/id="(bg|glow)"/g, 'id="i-$1"').replaceAll(/url\(#(bg|glow)\)/g, "url(#i-$1)")}` +
    `<g fill="#12213c" font-family="Inter, 'Segoe UI', Roboto, sans-serif">${text}${line ? `<text x="${tx}" y="${h / 2 + 62 * s}" font-size="${32 * s}" fill="#4a5a75">${line}</text>` : ""}</g></svg>`;
}

// ---- drawing ----
const { chromium } = createRequire(join(ROOT, "web/package.json"))("playwright-core");
const browser = await chromium.launch({ channel: process.env.FB_CHROME_CHANNEL ?? "chrome" }).catch(() => chromium.launch());
const page = await browser.newPage();
/** Draws an SVG at its own width and height: { png, rgba }. */
async function draw(svg, opaque = false) {
  const r = await page.evaluate(async ([svg, opaque]) => {
    const img = new Image();
    img.src = "data:image/svg+xml," + encodeURIComponent(svg);
    await img.decode();
    const c = document.createElement("canvas");
    c.width = img.width; c.height = img.height;
    const x = c.getContext("2d", { alpha: !opaque });
    x.drawImage(img, 0, 0);
    const d = c.width <= 256 ? x.getImageData(0, 0, c.width, c.height).data : [];
    let s = "";
    for (const b of d) s += String.fromCharCode(b);
    return { png: c.toDataURL("image/png").split(",")[1], rgba: btoa(s), w: c.width };
  }, [svg, opaque]);
  return { png: Buffer.from(r.png, "base64"), rgba: Buffer.from(r.rgba, "base64"), w: r.w };
}
const written = [];
function put(path, data) {
  mkdirSync(dirname(join(ROOT, path)), { recursive: true });
  writeFileSync(join(ROOT, path), data);
  written.push(path);
}
const png = async (path, svg, opaque) => put(path, (await draw(svg, opaque)).png);
const json = (path, v) => put(path, JSON.stringify(v, null, 2) + "\n");

// ---- container formats ----
/** .ico: 32-bit bitmaps below 256 px (older Windows parts can't read small PNGs), PNG at 256. */
async function ico(sizes) {
  const pics = [];
  for (const s of sizes) {
    const d = await draw(framed("default", s));
    if (s >= 256) { pics.push(d.png); continue; }
    const h = Buffer.alloc(40), mask = Buffer.alloc(Math.ceil(s / 32) * 4 * s), px = Buffer.alloc(s * s * 4);
    h.writeUInt32LE(40, 0); h.writeInt32LE(s, 4); h.writeInt32LE(s * 2, 8); h.writeUInt16LE(1, 12); h.writeUInt16LE(32, 14); h.writeUInt32LE(px.length + mask.length, 20);
    for (let y = 0; y < s; y++) for (let x = 0; x < s; x++) {
      const a = ((s - 1 - y) * s + x) * 4, b = (y * s + x) * 4;
      px[b] = d.rgba[a + 2]; px[b + 1] = d.rgba[a + 1]; px[b + 2] = d.rgba[a]; px[b + 3] = d.rgba[a + 3];
    }
    pics.push(Buffer.concat([h, px, mask]));
  }
  const head = Buffer.alloc(6 + 16 * pics.length);
  head.writeUInt16LE(1, 2); head.writeUInt16LE(pics.length, 4);
  let at = head.length;
  pics.forEach((p, i) => {
    const o = 6 + i * 16;
    head[o] = head[o + 1] = sizes[i] % 256;
    head.writeUInt16LE(1, o + 4); head.writeUInt16LE(32, o + 6); head.writeUInt32LE(p.length, o + 8); head.writeUInt32LE(at, o + 12);
    at += p.length;
  });
  return Buffer.concat([head, ...pics]);
}
/** Run-length packing used inside .icns. */
function pack(b) {
  const out = [];
  for (let i = 0; i < b.length; ) {
    let n = 1;
    while (n < 130 && b[i + n] === b[i]) n++;
    if (n >= 3) { out.push(n + 125, b[i]); i += n; continue; }
    const from = i;
    while (i < b.length && i - from < 128 && !(b[i] === b[i + 1] && b[i] === b[i + 2])) i++;
    out.push(i - from - 1, ...b.subarray(from, i));
  }
  return Buffer.from(out);
}
/** .icns with 16 to 512 px, each at 1x and 2x (so up to 1024 px). */
async function icns() {
  const parts = [];
  const chunk = (type, data) => { const h = Buffer.alloc(8); h.write(type, 0, "latin1"); h.writeUInt32BE(data.length + 8, 4); parts.push(h, data); };
  for (const [type, s] of [["ic04", 16], ["ic05", 32]]) {
    const { rgba } = await draw(framed("default", s));
    const ch = (k) => pack(Buffer.from(Array.from({ length: s * s }, (_, i) => rgba[i * 4 + k])));
    chunk(type, Buffer.concat([Buffer.from("ARGB"), ch(3), ch(0), ch(1), ch(2)]));
  }
  // ic11 and ic12 are 16 and 32 px at 2x; the 32 px one keeps the simple drawing.
  for (const [type, s] of [["ic07", 128], ["ic08", 256], ["ic09", 512], ["ic10", 1024], ["ic11", 32], ["ic12", 64], ["ic13", 256], ["ic14", 512]]) chunk(type, (await draw(framed("default", s))).png);
  const data = Buffer.concat(parts), head = Buffer.alloc(8);
  head.write("icns", 0, "latin1"); head.writeUInt32BE(data.length + 8, 4);
  return Buffer.concat([head, data]);
}

const names = Object.keys(variants);
// Start clean, so a renamed variant leaves nothing behind.
if (existsSync(STAMP)) for (const f of JSON.parse(readFileSync(STAMP, "utf8")).files) rmSync(join(ROOT, f), { force: true });

// ---- web and PWA ----
const WEB = "web/public";
put(`${WEB}/icons/icon.svg`, framed("default", 512, false));
put(`${WEB}/icons/favicon.svg`, framed("default", 32));
put(`${WEB}/favicon.ico`, await ico([16, 32, 48]));
for (const s of [32, 192, 512, 1024]) await png(`${WEB}/icons/icon-${s}.png`, framed("default", s));
await png(`${WEB}/icons/icon-180.png`, bleed("default", 180), true); // Apple touch icon: iOS rounds it
for (const s of [192, 512]) await png(`${WEB}/icons/maskable-${s}.png`, bleed("default", s, s, 950), true);
for (const v of names) {
  await png(`${WEB}/icons/app/${v}.png`, framed(v, 192));
  await png(`${WEB}/icons/app/${v}-32.png`, framed(v, 32));
}
for (const d of ["avatars", "empty"]) for (const f of list(d)) put(`${WEB}/art/${d}/${f}`, read(`${d}/${f}`));

// Flat toolbar glyphs: Material Symbols on Android, Fluent on Windows. The app's own set covers the rest.
const glyphs = (set) => Object.fromEntries(list(`glyphs/${set}`).map((f) => [f.slice(0, -4), [...read(`glyphs/${set}/${f}`).matchAll(/<path[^>]* d="([^"]+)"/g)].map((m) => m[1]).join("")]));
put("web/src/lib/glyphs.ts", `// Written by scripts/icons.sh from design/icons/glyphs. Do not edit.
// Material Symbols: Apache-2.0, Google. Fluent System Icons: MIT, Microsoft.
export const MATERIAL: Record<string, string> = ${JSON.stringify(glyphs("material"), null, 2)};
export const FLUENT: Record<string, string> = ${JSON.stringify(glyphs("fluent"), null, 2)};
`);

// ---- desktop (Tauri): Windows, macOS, Linux ----
const DESK = "apps/desktop/src-tauri/icons";
for (const s of [32, 64, 128]) await png(`${DESK}/${s}x${s}.png`, framed("default", s));
await png(`${DESK}/128x128@2x.png`, framed("default", 256));
await png(`${DESK}/icon.png`, framed("default", 512));
put(`${DESK}/icon.ico`, await ico([16, 20, 24, 32, 40, 48, 64, 96, 128, 256]));
put(`${DESK}/icon.icns`, await icns());
for (const s of [30, 44, 71, 89, 107, 142, 150, 284, 310]) await png(`${DESK}/Square${s}x${s}Logo.png`, framed("default", s));
await png(`${DESK}/Wide310x150Logo.png`, bleed("default", 310, 150, 1100), true);
await png(`${DESK}/StoreLogo.png`, framed("default", 50));
for (const v of names) await png(`${DESK}/app/${v}.png`, framed(v, 256));

// ---- Linux icon theme ----
const HICOLOR = "packaging/linux/icons/hicolor";
for (const s of [16, 22, 24, 32, 48, 64, 128, 256, 512]) await png(`${HICOLOR}/${s}x${s}/apps/${ID}.png`, framed("default", s));
put(`${HICOLOR}/scalable/apps/${ID}.svg`, framed("default", 128, false));
put(`${HICOLOR}/symbolic/apps/${ID}-symbolic.svg`, svgOpen("150 155 724 724", 16, 16) + ART.mono.replace(/<!--[\s\S]*?-->\s*/, "") + "</svg>\n");

// ---- Android ----
// Adaptive layers are 108 dp and launchers show the middle 72 dp, so 824 units of our grid = 72 dp.
const AND = `${DESK}/android`, LAYER = (824 * 108) / 72;
for (const [d, k] of [["mdpi", 1], ["hdpi", 1.5], ["xhdpi", 2], ["xxhdpi", 3], ["xxxhdpi", 4]]) {
  const m = `${AND}/mipmap-${d}`;
  await png(`${m}/ic_launcher.png`, framed("default", 48 * k, false));
  await png(`${m}/ic_launcher_round.png`, round("default", 48 * k));
  await png(`${m}/ic_launcher_foreground.png`, bare("default", 108 * k, LAYER));
  await png(`${m}/ic_launcher_foreground_mono.png`, bare("minimal", 108 * k, LAYER));
  await png(`${m}/ic_launcher_monochrome.png`, mono(108 * k, "#000000", LAYER * 1.16));
}
for (const v of names) {
  const name = v === "default" ? "ic_launcher" : `ic_launcher_${v}`, [a, b] = variants[v].background;
  put(`${AND}/drawable/ic_app_background_${v}.xml`, `<?xml version="1.0" encoding="utf-8"?>
<layer-list xmlns:android="http://schemas.android.com/apk/res/android">
  <item><shape android:shape="rectangle"><gradient android:angle="270" android:startColor="${a}" android:endColor="${b}"/></shape></item>
  <item><shape android:shape="rectangle"><gradient android:type="radial" android:centerX="0.5" android:centerY="0.1" android:gradientRadius="60%p" android:startColor="#${Math.round(glow(v) * 255).toString(16)}FFFFFF" android:endColor="#00FFFFFF"/></shape></item>
</layer-list>
`);
  const adaptive = `<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
  <background android:drawable="@drawable/ic_app_background_${v}"/>
  <foreground android:drawable="@mipmap/ic_launcher_foreground${variants[v].object === "mono" ? "_mono" : ""}"/>
  <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>
</adaptive-icon>
`;
  put(`${AND}/mipmap-anydpi-v26/${name}.xml`, adaptive);
  put(`${AND}/mipmap-anydpi-v26/${name}_round.xml`, adaptive);
}
await png(`${AND}/drawable-xhdpi/tv_banner.png`, banner(320, 180, ["Fluid", "Budgeting"]), true);

// ---- iPhone and iPad ----
const IOS = "apps/ios/FluidBudgeting/Resources/Assets.xcassets", info = { author: "xcode", version: 1 };
const cap = (s) => s[0].toUpperCase() + s.slice(1);
for (const v of names) {
  const set = `${IOS}/${v === "default" ? "AppIcon" : "AppIcon-" + cap(v)}.appiconset`, one = { idiom: "universal", platform: "ios", size: "1024x1024" };
  await png(`${set}/light.png`, bleed(v, 1024), true);
  const images = [{ filename: "light.png", ...one }];
  if (v === "default") {
    // iOS draws its own dark background behind a clear one, and colors a gray picture on black.
    await png(`${set}/dark.png`, bare(v, 1024));
    await png(`${set}/tinted.png`, mono(1024, ["#ffffff", "#b9bec8"], 940, "#000000"), true);
    for (const value of ["dark", "tinted"]) images.push({ appearances: [{ appearance: "luminosity", value }], filename: `${value}.png`, ...one });
  }
  json(`${set}/Contents.json`, { images, info });
}
async function imageset(name, svg, pt) {
  const images = [];
  for (const k of [2, 3]) {
    await png(`${IOS}/${name}.imageset/${name}@${k}x.png`, svg(pt * k));
    images.push({ filename: `${name}@${k}x.png`, idiom: "universal", scale: `${k}x` });
  }
  json(`${IOS}/${name}.imageset/Contents.json`, { images, info });
}
const at = (src) => (px) => src.replace("<svg ", `<svg width="${px}" height="${px}" `);
await imageset("Logo", (px) => bleed("default", px), 84);
for (const v of names) await imageset(`IconPreview-${v}`, (px) => bleed(v, px), 64);
for (const f of list("avatars")) await imageset(`Avatar-${f.slice(0, -4)}`, at(read(`avatars/${f}`)), 64);
for (const f of list("empty")) await imageset(`Empty-${f.slice(0, -4)}`, at(read(`empty/${f}`)), 120);

// ---- stores, README, social ----
const LINE = "Private, automatic budgeting";
await png("fastlane/metadata/android/en-US/images/icon.png", bleed("default", 512), true);
await png("fastlane/metadata/android/en-US/images/featureGraphic.png", banner(1024, 500, ["FluidBudgeting"], LINE), true);
await png("fastlane/metadata/android/en-US/images/tvBanner.png", banner(1280, 720, ["Fluid", "Budgeting"]), true);
put("docs/images/logo.svg", framed("default", 512, false));
await png("docs/images/logo.png", framed("default", 512));
await png("docs/images/social-preview.png", banner(1280, 640, ["FluidBudgeting"], LINE), true);

await browser.close();
writeFileSync(STAMP, JSON.stringify({ _comment: "Written by scripts/icons.sh. Do not edit.", source: sourceHash, files: written.sort() }, null, 2) + "\n");
console.log(`Exported ${written.length} files`);
