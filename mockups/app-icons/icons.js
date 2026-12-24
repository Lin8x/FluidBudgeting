// The icon concepts, drawn as layered SVG on one shared frame (1024 canvas, 824 body, Big Sur
// grid). Original art. Plain script: works in the page (window.FluidIcons) and in Node (require).
// Every concept gives: art(small) = coloured object, mono = one-colour glyph (white keeps, black cuts).
(function (root) {
  const f = (n) => +n.toFixed(2);

  // Rounded square with continuous corners.
  function squircle(x, y, w, r) {
    const R = x + w, B = y + w, k = (n) => f(n * r);
    const c = [[1.52866483, 0], [1.08849323, 0], [0.86840689, 0], [0.631494, 0.074911], [0.372824, 0.169059], [0.169059, 0.372824], [0.074911, 0.631494], [0, 0.868407], [0, 1.088493], [0, 1.52866483]];
    const corner = (m) => { const p = m.map(([a, b]) => `${f(a)} ${f(b)}`); return `L${p[0]} C${p[1]} ${p[2]} ${p[3]} C${p[4]} ${p[5]} ${p[6]} C${p[7]} ${p[8]} ${p[9]}`; };
    const rev = [...c].reverse();
    return `M${f(x + k(1.52866483))} ${y} ` +
      corner(c.map(([a, b]) => [R - k(a), y + k(b)])) + corner(rev.map(([a, b]) => [R - k(a), B - k(b)])) +
      corner(c.map(([a, b]) => [x + k(a), B - k(b)])) + corner(rev.map(([a, b]) => [x + k(a), y + k(b)])) + "Z";
  }
  const BODY = squircle(100, 100, 824, 185.4);

  const grad = (id, stops, dir = "0 0 0 1") => {
    const [x1, y1, x2, y2] = dir.split(" ");
    return `<linearGradient id="${id}" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">${stops.map(([o, c, a = 1]) => `<stop offset="${o}" stop-color="${c}"${a < 1 ? ` stop-opacity="${a}"` : ""}/>`).join("")}</linearGradient>`;
  };
  const rad = (id, stops, cx = 0.5, cy = 0.5, r = 0.5) => `<radialGradient id="${id}" cx="${cx}" cy="${cy}" r="${r}">${stops.map(([o, c, a = 1]) => `<stop offset="${o}" stop-color="${c}"${a < 1 ? ` stop-opacity="${a}"` : ""}/>`).join("")}</radialGradient>`;
  const polar = (cx, cy, r, deg) => { const a = ((deg - 90) * Math.PI) / 180; return [f(cx + r * Math.cos(a)), f(cy + r * Math.sin(a))]; };
  const arc = (cx, cy, r, a0, a1) => { const [x0, y0] = polar(cx, cy, r, a0), [x1, y1] = polar(cx, cy, r, a1); return `M${x0} ${y0}A${r} ${r} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${x1} ${y1}`; };

  // Coin with an embossed chevron instead of a currency sign.
  const coinDefs = grad("cr", [[0, "#ffe9a3"], [0.5, "#f3b32c"], [1, "#b86f0c"]]) + grad("cf", [[0, "#ffd968"], [1, "#eda31c"]]) + grad("ci", [[0, "#b9720f"], [1, "#fff0b8"]]);
  const coin = (x, y, r, small) => `<g transform="translate(${x} ${y}) scale(${f(r / 100)})"><circle r="100" fill="url(#cr)"/><circle r="80" fill="url(#cf)" stroke="url(#ci)" stroke-width="5"/>` +
    `<path d="M-34 20L0-16L34 20" fill="none" stroke="#a9650a" stroke-opacity=".55" stroke-width="${small ? 26 : 20}" stroke-linecap="round" stroke-linejoin="round" transform="translate(0 5)"/><path d="M-34 20L0-16L34 20" fill="none" stroke="#fff3c4" stroke-width="${small ? 24 : 18}" stroke-linecap="round" stroke-linejoin="round"/>` +
    (small ? "" : `<path d="M-66-62A91 91 0 0 1 40-82" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="7" stroke-linecap="round"/>`) + `</g>`;

  const C = [];
  // group: bars | wallet | ring are the candidates; "art" is only used inside the app.
  const add = (group, id, name, idea, bg, make, mono) => C.push({ group, id, name, idea, bg, make, mono });

  // ---- bars ----
  const bar = (x, y, w, h, fill, s, rx = 44) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${rx}" fill="${fill}"/>` + (s ? "" : `<rect x="${x + 5}" y="${y + 5}" width="${w - 10}" height="${h - 10}" rx="${rx - 5}" fill="none" stroke="url(#pe)" stroke-width="9"/><rect x="${x + 25}" y="${y + 36}" width="17" height="${h - 90}" rx="8.500" fill="url(#ps)"/>`);
  const barDefs = grad("pe", [[0, "#fff", 0.95], [0.4, "#fff", 0]]) + grad("ps", [[0, "#fff", 0.9], [1, "#fff", 0.15]]);
  const white = (light) => grad("p", light ? [[0, "#8cc6ff"], [0.45, "#4a9bff"], [1, "#0b4fc4"]] : [[0, "#fff"], [0.45, "#eef4ff"], [1, "#a9c2ee"]], "0 0 1 .12");
  const m3 = (hs, w = 164, gap = 54) => hs.map((h, i) => `<rect x="${512 - (3 * w + 2 * gap) / 2 + i * (w + gap)}" y="${806 - h}" width="${w}" height="${h}" rx="46" fill="#fff"/>`).join("");
  const three = (s) => (s ? { w: 160, xs: [234, 432, 630] } : { w: 142, xs: [259, 441, 623] });

  add("bars", "pillars", "Pillars", "Three white pillars, rising. Tide without the water.", ["#4aa3ff", "#0b4fc4"], (s, light) => {
    const { w, xs } = three(s);
    return { defs: barDefs + white(light), art: `<g filter="url(#sh)">${[230, 370, 520].map((h, i) => bar(xs[i], 776 - h, w, h, "url(#p)", s)).join("")}</g>` };
  }, m3([260, 420, 590]));

  add("bars", "glass", "Glass bars", "Three colored glass bars on white.", ["#ffffff", "#dbe3ee"], (s) => {
    const { w, xs } = three(s), c = [["#ffc65c", "#f08a12"], ["#5ff0c4", "#04a184"], ["#6cbcff", "#1666e0"]];
    return { defs: barDefs + c.map((g, i) => grad("q" + i, [[0, g[0]], [1, g[1]]])).join("") + rad("qh", [[0, "#fff", 0.55], [1, "#fff", 0]]),
      art: `<g filter="url(#sh)">${[230, 370, 520].map((h, i) => bar(xs[i], 776 - h, w, h, `url(#q${i})`, s)).join("")}</g>` + (s ? "" : xs.map((x) => `<ellipse cx="${x + w / 2}" cy="726" rx="58" ry="40" fill="url(#qh)"/>`).join("")) };
  }, m3([260, 420, 590]));

  add("bars", "stacks", "Coin stacks", "The same rising bars, built from gold coins.", ["#5a6cf0", "#20247f"], (s) => {
    const { w, xs } = three(s), t = s ? 86 : 56, n = s ? [2, 4, 6] : [3, 6, 9];
    const one = (x, y) => `<rect x="${x}" y="${y}" width="${w}" height="${t - 5}" rx="${s ? 26 : 20}" fill="url(#ce)"/>` + (s ? "" : `<rect x="${x + 12}" y="${y + 7}" width="${w - 24}" height="8" rx="4" fill="#fff6d0" opacity=".9"/>${[0, 1, 2, 3, 4, 5].map((k) => `<rect x="${x + 22 + k * 19}" y="${y + 22}" width="5" height="20" rx="2.500" fill="#a5640a" opacity=".4"/>`).join("")}`);
    return { defs: grad("ce", [[0, "#ffe08a"], [0.5, "#f5b52f"], [1, "#c47a10"]]), art: `<g filter="url(#sh)">${n.map((k, i) => Array.from({ length: k }, (_, j) => one(xs[i], 776 - (j + 1) * t)).join("")).join("")}</g>` };
  }, [1, 2, 3].map((k, i) => Array.from({ length: k * 2 }, (_, j) => `<rect x="${212 + i * 210}" y="${720 - j * 100}" width="180" height="78" rx="30" fill="#fff"/>`).join("")).join(""));

  add("bars", "climb", "Climb", "White bars with a gold arrow heading up.", ["#4fd89a", "#08744f"], (s, light) => {
    const { w, xs } = three(s), a = s ? "M250 500L430 380L560 440L740 262" : "M262 500L436 372L566 440L738 262", h = s ? "M600 236H766V402" : "M622 246H754V378", sw = s ? 74 : 50;
    return { defs: barDefs + white(light) + `<linearGradient id="ar" gradientUnits="userSpaceOnUse" x1="0" y1="230" x2="0" y2="520"><stop offset="0" stop-color="#ffe489"/><stop offset="1" stop-color="#f09a17"/></linearGradient>`,
      art: `<g filter="url(#sh)">${[180, 270, 370].map((k, i) => bar(xs[i], 786 - k, w, k, "url(#p)", s)).join("")}</g><g filter="url(#sh2)" fill="none" stroke="url(#ar)" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round"><path d="${a}"/><path d="${h}"/></g>` + (s ? "" : `<path d="M264 490L436 362L566 430L728 260" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/>`) };
  }, m3([200, 290, 400]) + `<path d="M230 500L430 366L570 436L770 230M628 212H790V374" fill="none" stroke="#000" stroke-width="124" stroke-linecap="round" stroke-linejoin="round"/><path d="M230 500L430 366L570 436L770 230M628 212H790V374" fill="none" stroke="#fff" stroke-width="68" stroke-linecap="round" stroke-linejoin="round"/>`);

  add("bars", "meters", "Budget meters", "Three budgets, each filled as far as it's spent.", ["#4a5263", "#151921"], (s) => {
    const { w, xs } = three(s), c = [["#5ff0c4", "#04a184"], ["#ffd45e", "#f29a12"], ["#ff9b7d", "#ec4d3c"]], T = 246, H = 532, k = s ? 0 : 14;
    return { defs: barDefs + grad("tr", [[0, "#0a0c11"], [1, "#2b313d"]]) + grad("te", [[0, "#000", 0.6], [1, "#fff", 0.35]]) + c.map((g, i) => grad("q" + i, [[0, g[0]], [1, g[1]]])).join(""),
      art: xs.map((x, i) => `<rect x="${x}" y="${T}" width="${w}" height="${H}" rx="${w / 2}" fill="url(#tr)" stroke="url(#te)" stroke-width="6"/>`).join("") + `<g filter="url(#sh2)">${[250, 400, 330].map((h, i) => bar(xs[i] + k, T + H - k - h, w - 2 * k, h, `url(#q${i})`, s, (w - 2 * k) / 2)).join("")}</g>` };
  }, [250, 420, 330].map((h, i) => `<rect x="${212 + i * 210}" y="210" width="180" height="604" rx="90" fill="#fff"/><rect x="${242 + i * 210}" y="240" width="120" height="${544 - h}" rx="60" fill="#000"/>`).join(""));

  add("bars", "blocks", "Blocks", "Toy blocks stacked into a rising chart.", ["#ffe08a", "#f7a51f"], (s) => {
    const w = s ? 176 : 168, g = 10, xs = [0, 1, 2].map((i) => 512 - 1.5 * w - g + i * (w + g)), c = [["#ff9b86", "#dd3a3c"], ["#7cc6ff", "#1a68df"], ["#6ff0c4", "#07997c"], ["#c9b0ff", "#6b43df"]], col = [[0], [1, 2], [3, 0, 1]];
    const one = (x, y, k) => `<rect x="${x}" y="${y}" width="${w}" height="${w}" rx="30" fill="url(#q${k})"/>` + (s ? "" : `<rect x="${x + 5}" y="${y + 5}" width="${w - 10}" height="${w - 10}" rx="25" fill="none" stroke="url(#pe)" stroke-width="9"/><rect x="${x + 34}" y="${y + 34}" width="${w - 68}" height="${w - 68}" rx="18" fill="#fff" opacity=".16"/><path d="M${x + 44} ${y + w - 33}H${x + w - 44}" stroke="#fff" stroke-opacity=".45" stroke-width="6" stroke-linecap="round"/>`);
    const top = 512 + 1.5 * w + g;
    return { defs: barDefs + c.map((q, i) => grad("q" + i, [[0, q[0]], [1, q[1]]])).join(""), art: `<g filter="url(#sh)">${col.map((l, i) => l.map((k, j) => one(xs[i], top - (j + 1) * w - j * g, k)).join("")).join("")}</g>` };
  }, [1, 2, 3].map((k, i) => Array.from({ length: k }, (_, j) => `<rect x="${212 + i * 210}" y="${626 - j * 208}" width="180" height="180" rx="40" fill="#fff"/>`).join("")).join(""));

  // ---- wallets ----
  const card = (id, x, y, w, h, s, rot = 0) => `<g filter="url(#sh2)"${rot ? ` transform="rotate(${rot} 512 ${y + 150})"` : ""}><rect x="${x}" y="${y}" width="${w}" height="${h}" rx="42" fill="url(#${id})"/>${s ? "" : `<path d="M${x + 38} ${y + 8}H${x + w - 38}" stroke="#fff" stroke-opacity=".75" stroke-width="7" stroke-linecap="round"/>`}</g>`;
  const wallet = (o) => (s) => ({
    defs: grad("le", [[0, o.body[0]], [1, o.body[1]]]) + grad("lb", [[0, o.back[0]], [1, o.back[1]]]) + grad("st", [[0, o.strap[0]], [1, o.strap[1]]]) + grad("br", [[0, "#fff3c6"], [0.5, "#f2bd48"], [1, "#b87414"]]) + o.in.map((c, i) => grad("c" + i, [[0, c[0]], [1, c[1]]])).join(""),
    art: `<g filter="url(#sh)"><rect x="212" y="330" width="600" height="460" rx="80" fill="url(#lb)"/></g>` +
      (o.cash ? `${card("c0", 288, 226, 448, 300, s, -5)}${card("c1", 288, 276, 448, 300, s, 3)}${s ? "" : `<g transform="rotate(3 512 426)" fill="none" stroke="#12724a" stroke-opacity=".5" stroke-width="8"><rect x="314" y="304" width="396" height="260" rx="22"/><circle cx="512" cy="392" r="42"/></g>`}` : o.in.map((_, i) => card("c" + i, 284 - i * 14, 226 + i * (o.in.length > 2 ? 56 : 76), 456 + i * 28, 300, s)).join("")) +
      `<g filter="url(#sh2)"><path d="M212 444Q212 394 262 394H394C428 394 434 446 512 446S596 394 630 394H762Q812 394 812 444V708Q812 794 726 794H298Q212 794 212 708Z" fill="url(#le)"/></g>` +
      (s ? "" : (o.stitch ? `<path d="M241 442Q243 418 268 418H389C420 420 433 470 512 470S604 420 635 418H756Q781 418 783 442V702Q783 766 720 766H304Q241 766 241 702Z" fill="none" stroke="${o.stitch}" stroke-opacity=".75" stroke-width="7" stroke-dasharray="20 14" stroke-linecap="round"/>` : "") + `<path d="M222 434Q226 403 262 402H392C424 403 434 454 512 454S600 403 632 402H762Q798 403 802 434" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="7" stroke-linecap="round"/>`) +
      `<g filter="url(#sh2)"><path d="M822 532H672Q606 532 606 598T672 664H822Q842 664 842 644V552Q842 532 822 532Z" fill="url(#st)"/>${s ? "" : `<path d="M640 549Q655 541 672 541H820" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="7" stroke-linecap="round"/>`}</g><g filter="url(#sh2)"><circle cx="678" cy="598" r="${s ? 42 : 34}" fill="url(#br)"/></g>${s ? "" : `<ellipse cx="671" cy="585" rx="14" ry="8" fill="#fff" opacity=".8"/>`}`,
  });
  const walletMono = `<path d="M300 356V270Q300 216 354 216H670Q724 216 724 270V356Z" fill="#fff"/><path d="M190 460Q190 396 254 396H770Q834 396 834 460V528H690Q612 528 612 606T690 684H834V740Q834 818 756 818H268Q190 818 190 740Z" fill="#fff"/><rect x="654" y="570" width="180" height="72" rx="36" fill="#fff"/>`;
  const cashMono = walletMono.replace('<path d="M300 356V270Q300 216 354 216H670Q724 216 724 270V356Z" fill="#fff"/>', '<path d="M300 356V250Q300 206 344 206H680Q724 206 724 250V356ZM584 300A72 60 0 0 0 440 300A72 60 0 0 0 584 300Z" fill-rule="evenodd" fill="#fff"/>');
  const sky = ["#8fdcff", "#1a7be0"], mint = ["#8bf0c5", "#12a37d"], gold = ["#ffe08a", "#f0a014"], coral = ["#ffac94", "#e8483a"], note1 = ["#8fe8b6", "#2f9e6b"], note2 = ["#c4f9da", "#4bbf86"];

  add("wallet", "leather", "Leather", "The tan wallet from round one, cleaned up.", ["#fff1d6", "#f0be7c"], wallet({ body: ["#c8643a", "#7c2d17"], back: ["#8d3a1f", "#5b1e0f"], strap: ["#dc7a4c", "#96401f"], stitch: "#ffc79b", in: [sky, mint] }), walletMono);
  add("wallet", "midnight", "Midnight", "Navy leather, gold clasp and three bright cards.", ["#6cb8ff", "#1455cc"], wallet({ body: ["#3a4a78", "#141b38"], back: ["#26305a", "#0d1228"], strap: ["#4c5f96", "#1f2a52"], stitch: "#a9bcf5", in: [coral, gold, mint] }), walletMono);
  add("wallet", "cash", "Cash wallet", "Banknotes instead of cards, on warm orange.", ["#ffce6b", "#f2811d"], wallet({ body: ["#8a4a2e", "#47200f"], back: ["#5f2f1b", "#331509"], strap: ["#a55d3b", "#5d2c17"], stitch: "#ffc79b", in: [note1, note2], cash: true }), cashMono);
  add("wallet", "modern", "Modern", "Smooth and glossy blue, with no stitching.", ["#ffffff", "#d8e1ee"], wallet({ body: ["#58aefc", "#0f56cf"], back: ["#2b75d6", "#093a94"], strap: ["#83c6ff", "#2268dc"], in: [coral, gold] }), walletMono);

  add("wallet", "holder", "Card holder", "A slim holder with a fan of cards.", ["#5eeac0", "#04806c"], (s) => ({
    defs: grad("le", [[0, "#4b5364"], [1, "#1a1e28"]]) + [sky, gold, coral].map((c, i) => grad("c" + i, [[0, c[0]], [1, c[1]]])).join("") + grad("ch", [[0, "#fff3c6"], [1, "#d9982a"]]),
    art: card("c0", 254, 214, 516, 330, s) + card("c1", 254, 298, 516, 330, s) + card("c2", 254, 382, 516, 330, s) +
      `<g filter="url(#sh)"><path d="M214 530Q214 486 258 486H398Q424 486 432 508Q450 556 512 556T592 508Q600 486 626 486H766Q810 486 810 530V732Q810 806 736 806H288Q214 806 214 732Z" fill="url(#le)"/></g>` +
      (s ? "" : `<rect x="300" y="248" width="66" height="34" rx="9" fill="url(#ch)"/><path d="M224 522Q228 495 260 494H396Q418 495 425 512Q445 564 512 564T599 512Q606 495 628 494H764Q796 495 800 522" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="7" stroke-linecap="round"/><path d="M243 640V728Q243 777 292 777H732Q781 777 781 728V640" fill="none" stroke="#c4cde0" stroke-opacity=".55" stroke-width="7" stroke-dasharray="20 14" stroke-linecap="round"/>`),
  }), `<path d="M260 300V262Q260 214 308 214H716Q764 214 764 262V300ZM230 440V402Q230 346 286 346H738Q794 346 794 402V440Z" fill="#fff"/><path d="M190 540Q190 486 244 486H392Q424 486 434 512Q452 560 512 560T590 512Q600 486 632 486H780Q834 486 834 540V734Q834 816 752 816H272Q190 816 190 734Z" fill="#fff"/>`);

  add("wallet", "purse", "Coin purse", "A little red clasp purse with gold hardware.", ["#ffe3ea", "#f59ab4"], (s) => ({
    defs: rad("pu", [[0, "#ff8a7d"], [0.6, "#e23f4d"], [1, "#a01733"]], 0.42, 0.22, 0.85) + grad("go", [[0, "#fff3c6"], [0.5, "#f2bd48"], [1, "#b87414"]]) + rad("ba", [[0, "#fff6d6"], [0.5, "#f5bd45"], [1, "#a9650a"]], 0.38, 0.3, 0.75),
    art: `<g filter="url(#sh)"><path d="M300 392C220 470 190 560 202 640C216 748 330 800 512 800S808 748 822 640C834 560 804 470 724 392Z" fill="url(#pu)"/></g>` +
      (s ? "" : `<path d="M382 440C356 520 352 590 366 660M512 440V680M642 440C668 520 672 590 658 660" fill="none" stroke="#7d0f28" stroke-opacity=".28" stroke-width="14" stroke-linecap="round"/><path d="M262 540C246 590 246 640 262 676" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="22" stroke-linecap="round"/>`) +
      `<g filter="url(#sh2)"><path d="M284 420C284 330 380 290 512 290S740 330 740 420" fill="none" stroke="url(#go)" stroke-width="${s ? 72 : 54}" stroke-linecap="round"/></g>` +
      (s ? "" : `<path d="M280 398C296 330 388 280 512 278S728 330 744 398" fill="none" stroke="#fff" stroke-opacity=".75" stroke-width="8" stroke-linecap="round"/>`) +
      `<g filter="url(#sh2)"><circle cx="${s ? 460 : 470}" cy="248" r="${s ? 62 : 48}" fill="url(#ba)"/><circle cx="${s ? 566 : 554}" cy="248" r="${s ? 62 : 48}" fill="url(#ba)"/></g>`,
  }), `<circle cx="450" cy="240" r="62" fill="#fff"/><circle cx="574" cy="240" r="62" fill="#fff"/><path d="M262 430C262 330 370 290 512 290S762 330 762 430Z" fill="#fff"/><path d="M286 474H738C812 540 842 610 832 676C816 784 690 822 512 822S208 784 192 676C182 610 212 540 286 474Z" fill="#fff"/>`);

  // ---- rings ----
  const SEG = [["#5cb6ff", "#1666e0", 5, 138], ["#5ff0c4", "#04a184", 148, 226], ["#ffd45e", "#f29a12", 236, 300], ["#ff9b7d", "#ec4d3c", 310, 355]];
  const segDefs = SEG.map((g, i) => `<linearGradient id="g${i}" gradientUnits="userSpaceOnUse" x1="0" y1="210" x2="0" y2="814"><stop offset="0" stop-color="${g[0]}"/><stop offset="1" stop-color="${g[1]}"/></linearGradient>`).join("");
  const ring = (R, W, s) => `<g filter="url(#sh)">${SEG.map((g, i) => `<path d="${arc(512, 512, R, g[2], g[3])}" fill="none" stroke="url(#g${i})" stroke-width="${W}"/>`).join("")}</g>` + (s ? "" : SEG.map((g) => `<path d="${arc(512, 512, R + W / 2 - 13, g[2] + 3, g[3] - 3)}" fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="9" stroke-linecap="round"/><path d="${arc(512, 512, R - W / 2 + 8, g[2] + 1, g[3] - 1)}" fill="none" stroke="#000" stroke-opacity=".12" stroke-width="16"/>`).join(""));
  const ringMono = (R, W) => SEG.map((g) => `<path d="${arc(512, 512, R, g[2], g[3])}" fill="none" stroke="#fff" stroke-width="${W}"/>`).join("");

  add("ring", "ring", "Ring", "Just the chunky ring, with a clean open middle.", ["#ffffff", "#dbe3ee"], (s) => ({ defs: segDefs, art: ring(s ? 212 : 218, s ? 176 : 152, s) }), ringMono(232, 168));

  add("ring", "ringdark", "Night ring", "Rounded, glowing segments on near black.", ["#454a57", "#12141a"], (s) => {
    const W = s ? 130 : 104, R = 226, pad = 17 + (s ? 5 : 0);
    const d = SEG.map((g) => [g[2] - 3 + pad - 5, g[3] + 3 - pad + 5]);
    return { defs: segDefs + `<filter id="gw" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="26"/></filter>`,
      art: (s ? "" : `<g opacity=".5" filter="url(#gw)">${d.map(([a, b], i) => `<path d="${arc(512, 512, R, a, b)}" fill="none" stroke="url(#g${i})" stroke-width="${W}"/>`).join("")}</g>`) + `<g filter="url(#sh2)">${d.map(([a, b], i) => `<path d="${arc(512, 512, R, a, b)}" fill="none" stroke="url(#g${i})" stroke-width="${W}" stroke-linecap="round"/>`).join("")}</g>` + (s ? "" : d.map(([a, b]) => `<path d="${arc(512, 512, R + 30, a, b)}" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="10" stroke-linecap="round"/>`).join("")) };
  }, SEG.map((g) => `<path d="${arc(512, 512, 244, g[2] + 13, g[3] - 13)}" fill="none" stroke="#fff" stroke-width="116" stroke-linecap="round"/>`).join(""));

  add("ring", "slice", "Slice", "A solid pie with one slice pulled out.", ["#6cb8ff", "#1455cc"], (s, light) => {
    const wedge = (r, a, b, dx = 0, dy = 0) => { const [x0, y0] = polar(512 + dx, 512 + dy, r, a), [x1, y1] = polar(512 + dx, 512 + dy, r, b); return `M${512 + dx} ${512 + dy}L${x0} ${y0}A${r} ${r} 0 ${b - a > 180 ? 1 : 0} 1 ${x1} ${y1}Z`; };
    const R = s ? 300 : 278, big = wedge(R, 80, 370, -22, 26), cut = wedge(R, 10, 80, 34, -30);
    return { defs: grad("w1", light ? [[0, "#8cc6ff"], [1, "#0b4fc4"]] : [[0, "#ffffff"], [1, "#c3d3ee"]]) + grad("w2", [[0, "#ffd766"], [1, "#f0861a"]]) + `<clipPath id="k1"><path d="${big}"/></clipPath><clipPath id="k2"><path d="${cut}"/></clipPath>`,
      art: `<g filter="url(#sh)"><path d="${big}" fill="url(#w1)" stroke="url(#w1)" stroke-width="24" stroke-linejoin="round"/></g><g filter="url(#sh)"><path d="${cut}" fill="url(#w2)" stroke="url(#w2)" stroke-width="24" stroke-linejoin="round"/></g>` +
        (s ? "" : `<path d="${arc(490, 538, R - 4, 84, 366)}" fill="none" stroke="#fff" stroke-opacity=".9" stroke-width="10" stroke-linecap="round"/><path d="${arc(546, 482, R - 4, 14, 76)}" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="10" stroke-linecap="round"/><path d="M490 538L${polar(490, 538, R - 10, 190).join(" ")}M490 538L${polar(490, 538, R - 10, 270).join(" ")}" stroke="#3a62a8" stroke-opacity=".28" stroke-width="9" stroke-linecap="round"/>`) };
  }, `<path d="M486 540L${polar(486, 540, 290, 80).join(" ")}A290 290 0 1 1 ${polar(486, 540, 290, 370).join(" ")}Z" fill="#fff"/><path d="M540 480L${polar(540, 480, 290, 10).join(" ")}A290 290 0 0 1 ${polar(540, 480, 290, 80).join(" ")}Z" fill="#fff"/>`);

  add("ring", "ringcoin", "Ring and coin", "The ring wrapped around a gold coin.", ["#5a6cf0", "#20247f"], (s) => ({ defs: segDefs + coinDefs, art: ring(s ? 244 : 240, s ? 116 : 104, s) + `<g filter="url(#sh2)">${coin(512, 512, s ? 146 : 134, s)}</g>` }), ringMono(260, 112) + `<circle cx="512" cy="512" r="148" fill="#fff"/><path d="M452 546L512 484L572 546" fill="none" stroke="#000" stroke-width="44" stroke-linecap="round" stroke-linejoin="round"/>`);

  add("ring", "left", "What's left", "One ring: spent so far in white, the rest still open.", ["#ff9a76", "#d93a45"], (s, light) => {
    const W = s ? 158 : 128, R = 222;
    return { defs: grad("tk", [[0, "#7a1220", 0.55], [1, "#7a1220", 0.3]]) + `<linearGradient id="wh" gradientUnits="userSpaceOnUse" x1="0" y1="220" x2="0" y2="810"><stop offset="0" stop-color="${light ? "#ff9a76" : "#ffffff"}"/><stop offset="1" stop-color="${light ? "#d93a45" : "#ffd9cf"}"/></linearGradient>`,
      art: `<circle cx="512" cy="512" r="${R}" fill="none" stroke="url(#tk)" stroke-width="${W}"/>` + (s ? "" : `<circle cx="512" cy="512" r="${R - W / 2 + 3}" fill="none" stroke="#fff" stroke-opacity=".3" stroke-width="6"/><circle cx="512" cy="515" r="${R + W / 2 - 3}" fill="none" stroke="#fff" stroke-opacity=".3" stroke-width="6"/>`) +
        `<g filter="url(#sh)"><path d="${arc(512, 512, R, 0, 250)}" fill="none" stroke="url(#wh)" stroke-width="${s ? W : W - 20}" stroke-linecap="round"/></g>` + (s ? "" : `<path d="${arc(512, 512, R + 36, 2, 120)}" fill="none" stroke="#fff" stroke-width="10" stroke-linecap="round"/>`) };
  }, `<circle cx="512" cy="512" r="236" fill="none" stroke="#fff" stroke-width="44"/><path d="${arc(512, 512, 236, 0, 250)}" fill="none" stroke="#fff" stroke-width="150" stroke-linecap="round"/>`);

  add("ring", "ringbars", "Ring and bars", "Both ideas together: the ring around three rising bars.", ["#4a5263", "#151921"], (s, light) => ({
    defs: segDefs + barDefs + white(light),
    art: ring(s ? 252 : 246, s ? 100 : 92, s) + `<g filter="url(#sh2)">${(s ? [[404, 90], [482, 150], [560, 216]] : [[416, 84], [485, 140], [554, 202]]).map(([x, h]) => `<rect x="${x}" y="${(s ? 616 : 610) - h}" width="${s ? 62 : 54}" height="${h}" rx="18" fill="url(#p)"/>`).join("")}</g>`,
  }), ringMono(268, 96) + `<rect x="398" y="528" width="62" height="96" rx="20" fill="#fff"/><rect x="481" y="466" width="62" height="158" rx="20" fill="#fff"/><rect x="564" y="400" width="62" height="224" rx="20" fill="#fff"/>`);

  // ---- only used as art inside the app ----
  add("art", "envelope", "Envelope", "The classic envelope budget, with cash tucked inside.", ["#4fd89a", "#08744f"], (s) => ({
    defs: grad("pb", [[0, "#d9c49a"], [1, "#b79a63"]]) + grad("pf", [[0, "#fffaf0"], [1, "#efdcb4"]]) + grad("pl", [[0, "#f7e8c8"], [1, "#e3caa0"]]) + grad("n1", [[0, "#b9f7d2"], [1, "#4bbf86"]]) + grad("n2", [[0, "#8fe8b6"], [1, "#2f9e6b"]]) + grad("wx", [[0, "#6cc4ff"], [1, "#1360d6"]]),
    art: `<g filter="url(#sh)"><rect x="210" y="400" width="604" height="390" rx="56" fill="url(#pb)"/></g><g filter="url(#sh2)" transform="rotate(-5 512 420)"><rect x="284" y="232" width="456" height="330" rx="32" fill="url(#n2)"/></g><g filter="url(#sh2)" transform="rotate(3 512 440)"><rect x="284" y="282" width="456" height="330" rx="32" fill="url(#n1)"/>${s ? "" : `<rect x="312" y="310" width="400" height="280" rx="18" fill="none" stroke="#1f8a5a" stroke-opacity=".55" stroke-width="8"/><circle cx="512" cy="420" r="62" fill="none" stroke="#1f8a5a" stroke-opacity=".55" stroke-width="8"/>`}</g>` +
      `<path d="M210 446Q210 424 236 436L512 610V790H266Q210 790 210 734Z" fill="url(#pl)"/><path d="M814 446Q814 424 788 436L512 610V790H758Q814 790 814 734Z" fill="url(#pl)"/><g filter="url(#sh2)"><path d="M222 770L470 600Q512 572 554 600L802 770Q786 792 758 792H266Q238 792 222 770Z" fill="url(#pf)"/></g>` +
      (s ? "" : `<path d="M218 444L470 606M806 444L554 606" stroke="#fff" stroke-opacity=".8" stroke-width="7" stroke-linecap="round"/>`) +
      `<g filter="url(#sh2)"><circle cx="512" cy="640" r="${s ? 84 : 66}" fill="url(#wx)"/></g>` + (s ? "" : `<circle cx="512" cy="640" r="40" fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="8"/>`),
  }), `<path d="M296 392V274Q296 228 342 228H682Q728 228 728 274V392L512 540Z" fill="#fff"/><path d="M190 444L460 632Q512 666 564 632L834 444V734Q834 812 756 812H268Q190 812 190 734Z" fill="#fff"/>`);

  add("art", "gauge", "Gauge", "How much of the budget is left, at a glance.", ["#9b7bff", "#4a27c4"], (s) => {
    const seg = [["#2fd6a8", -122, -46], ["#ffc93d", -36, 36], ["#ff6a55", 46, 122]];
    const [nx, ny] = polar(512, 530, s ? 190 : 186, -28), rot = -28;
    return { defs: rad("fa", [[0, "#ffffff"], [1, "#d8dcee"]], 0.5, 0.15, 1) + grad("fr", [[0, "#ffffff"], [0.5, "#c5cbe2"], [1, "#7f86ad"]]) + grad("nd", [[0, "#474c74"], [1, "#1c1f3d"]]),
      art: `<g filter="url(#sh)"><circle cx="512" cy="512" r="300" fill="url(#fr)"/></g><circle cx="512" cy="512" r="272" fill="url(#fa)"/>${seg.map(([c, a, b]) => `<path d="${arc(512, 530, 200, a, b)}" fill="none" stroke="${c}" stroke-width="${s ? 84 : 58}" stroke-linecap="${s ? "butt" : "round"}"/>`).join("")}` +
        (s ? "" : seg.map(([, a, b]) => `<path d="${arc(512, 530, 214, a, b)}" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="9" stroke-linecap="round"/>`).join("") + `<path d="${arc(512, 512, 286, -55, 40)}" fill="none" stroke="#fff" stroke-width="9" stroke-linecap="round"/>`) +
        `<g filter="url(#sh2)"><g transform="rotate(${rot} 512 530)"><path d="M512 ${s ? 330 : 322}L${s ? 552 : 542} 530H${s ? 472 : 482}Z" fill="url(#nd)" stroke="#1c1f3d" stroke-width="12" stroke-linejoin="round"/></g><circle cx="512" cy="530" r="${s ? 66 : 54}" fill="url(#nd)"/></g>` + (s ? "" : `<circle cx="512" cy="530" r="20" fill="#cfd4ee"/>`) };
  }, `<path d="${arc(512, 560, 264, -118, -44)}" fill="none" stroke="#fff" stroke-width="104" stroke-linecap="butt"/><path d="${arc(512, 560, 264, -34, 34)}" fill="none" stroke="#fff" stroke-width="104"/><path d="${arc(512, 560, 264, 44, 118)}" fill="none" stroke="#fff" stroke-width="104"/><g transform="rotate(-28 512 560)"><path d="M512 366L556 560H468Z" fill="#fff" stroke="#fff" stroke-width="16" stroke-linejoin="round"/></g><circle cx="512" cy="560" r="76" fill="#fff"/>`);

  add("art", "receipt", "Receipt", "A fresh receipt sliding out: every purchase, sorted.", ["#ff9a76", "#d93a45"], (s) => {
    const p = "M318 330H706V752L674 784L641.700 752L609.300 784L577 752L544.700 784L512 752L479.300 784L447 752L414.700 784L382.300 752L350 784L318 752Z";
    const rows = [["#2f93f5", 398, 230], ["#ffb524", 398, 150], ["#12b48f", 398, 200]];
    return { defs: grad("pa", [[0, "#cfd3dd"], [0.12, "#ffffff"], [0.75, "#ffffff"], [1, "#e3e6ee"]]) + grad("sl", [[0, "#ffffff"], [0.5, "#dde2ec"], [1, "#9aa5ba"]]) + rows.map((r, i) => grad("r" + i, [[0, r[0], 0.75], [1, r[0]]])).join(""),
      art: `<g filter="url(#sh)"><rect x="216" y="222" width="592" height="150" rx="75" fill="url(#sl)"/></g>${s ? "" : `<rect x="256" y="234" width="512" height="12" rx="6" fill="#fff"/>`}<rect x="284" y="${s ? 284 : 292}" width="456" height="${s ? 46 : 34}" rx="17" fill="#3d4358"/><g filter="url(#sh)"><path d="${s ? "M318 314H706V790L641 730L577 790L512 730L447 790L383 730L318 790Z" : p.replace("330", "312")}" fill="url(#pa)"/></g>` +
        rows.map(([, , w], i) => s ? (i < 2 ? `<rect x="376" y="${430 + i * 120}" width="${i ? 170 : 272}" height="66" rx="33" fill="url(#r${i})"/>` : "") : `<circle cx="384" cy="${440 + i * 96}" r="26" fill="url(#r${i})"/><rect x="430" y="${424 + i * 96}" width="${w}" height="32" rx="16" fill="#c9cfdb"/>`).join("") };
  }, `<rect x="190" y="196" width="644" height="150" rx="75" fill="#fff"/><path d="M300 300H724V840L653 776L583 840L512 776L441 840L371 776L300 840Z" fill="#fff" stroke="#000" stroke-width="30"/><path d="M404 470H620M404 600H540" stroke="#000" stroke-width="60" stroke-linecap="round"/>`);

  // Not app icons for this app: a sketch for the family row, and extra art for empty states.
  const X = {
    messages: { bg: ["#7be06a", "#0f8f4a"], make: () => { const b = "M330 246H694Q806 246 806 358V566Q806 678 694 678H520L388 790Q366 806 366 776V678H330Q218 678 218 566V358Q218 246 330 246Z"; return { defs: grad("mb", [[0, "#ffffff"], [1, "#cfe0f3"]]) + `<clipPath id="mc"><path d="${b}"/></clipPath>` + grad("md", [[0, "#7cc6ff"], [1, "#1a68df"]]), art: `<g filter="url(#sh)"><path d="${b}" fill="url(#mb)"/></g><path d="${b}" clip-path="url(#mc)" fill="none" stroke="#fff" stroke-width="16"/><g fill="url(#md)"><circle cx="376" cy="462" r="42"/><circle cx="512" cy="462" r="42"/><circle cx="648" cy="462" r="42"/></g>` }; } },
    target: { make: () => ({ defs: grad("t1", [[0, "#ff9b86"], [1, "#d92f3b"]]) + grad("t2", [[0, "#ffffff"], [1, "#d5dbe8"]]) + grad("t3", [[0, "#8fd0ff"], [1, "#1360d6"]]), art: `<g filter="url(#sh)"><circle cx="512" cy="512" r="290" fill="url(#t1)"/></g><circle cx="512" cy="512" r="212" fill="url(#t2)"/><circle cx="512" cy="512" r="136" fill="url(#t1)"/><circle cx="512" cy="512" r="62" fill="url(#t2)"/><path d="${arc(512, 512, 272, -60, 30)}" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="12" stroke-linecap="round"/><g filter="url(#sh2)"><path d="M512 512L716 308" stroke="#2b3553" stroke-width="26" stroke-linecap="round"/><path d="M700 324L708 226L798 170L806 252L858 290L800 340Z" fill="url(#t3)"/></g>` }) },
  };
  // Avatars: one head, different ears and faces, same light.
  const AV = [["Bear", "#e9b27a", "#9a5a2a", "#cfeaff", "#5aa9ee"], ["Cat", "#ffc36b", "#e07a17", "#d9f7e8", "#3fbf93"], ["Bunny", "#ffffff", "#c3cbdc", "#ffd9e6", "#f07fa8"], ["Frog", "#a4ec7c", "#3a9b3e", "#fff0c4", "#f3b83c"], ["Panda", "#ffffff", "#ccd3df", "#e2dcff", "#8a6cf0"], ["Mouse", "#dfe4ee", "#8b95a9", "#d5f3ff", "#58b4dc"]];
  const avatar = (i, size = 72) => {
    const [n, a, b, c, d] = AV[i], dark = n === "Panda" ? "#39404f" : "url(#ah)";
    const ears = { Bear: `<circle cx="29" cy="33" r="12" fill="${dark}"/><circle cx="71" cy="33" r="12" fill="${dark}"/><circle cx="29" cy="34" r="6" fill="#ffd9b0"/><circle cx="71" cy="34" r="6" fill="#ffd9b0"/>`, Panda: `<circle cx="28" cy="33" r="12" fill="${dark}"/><circle cx="72" cy="33" r="12" fill="${dark}"/>`, Cat: `<path d="M21 52L23 20Q24 16 28 19L48 34ZM79 52L77 20Q76 16 72 19L52 34Z" fill="${dark}"/><path d="M27 40L28 26L38 34ZM73 40L72 26L62 34Z" fill="#ffd3da"/>`, Bunny: `<ellipse cx="37" cy="22" rx="8.500" ry="21" fill="${dark}" transform="rotate(-8 37 22)"/><ellipse cx="63" cy="22" rx="8.500" ry="21" fill="${dark}" transform="rotate(8 63 22)"/><ellipse cx="37" cy="24" rx="4" ry="14" fill="#ffb8cf" transform="rotate(-8 37 24)"/><ellipse cx="63" cy="24" rx="4" ry="14" fill="#ffb8cf" transform="rotate(8 63 24)"/>`, Frog: `<circle cx="34" cy="34" r="13" fill="${dark}"/><circle cx="66" cy="34" r="13" fill="${dark}"/>`, Mouse: `<circle cx="24" cy="33" r="17" fill="${dark}"/><circle cx="76" cy="33" r="17" fill="${dark}"/><circle cx="24" cy="34" r="10" fill="#ffb8cf"/><circle cx="76" cy="34" r="10" fill="#ffb8cf"/>` }[n];
    const head = `<ellipse cx="50" cy="57" rx="32" ry="28" fill="url(#ah)"/>`;
    const eyY = n === "Frog" ? 34 : 54, ex = n === "Frog" ? 16 : 12;
    const face = (n === "Panda" ? `<ellipse cx="37" cy="55" rx="9" ry="10" fill="#39404f" transform="rotate(24 37 55)"/><ellipse cx="63" cy="55" rx="9" ry="10" fill="#39404f" transform="rotate(-24 63 55)"/>` : "") + (n === "Frog" ? `<circle cx="34" cy="34" r="8" fill="#fff"/><circle cx="66" cy="34" r="8" fill="#fff"/>` : "") +
      [50 - ex, 50 + ex].map((x) => `<circle cx="${x}" cy="${eyY}" r="4.200" fill="${n === "Panda" ? "#fff" : "#2a2130"}"/>${n === "Panda" ? `<circle cx="${x}" cy="${eyY + 0.5}" r="2.400" fill="#111"/>` : `<circle cx="${x + 1.3}" cy="${eyY - 1.5}" r="1.400" fill="#fff"/>`}`).join("") +
      ({ Bear: `<ellipse cx="50" cy="68" rx="12" ry="9" fill="#ffe3c2"/>`, Panda: "" }[n] || "") + (n === "Frog" ? `<path d="M38 62Q50 74 62 62" fill="none" stroke="#2a2130" stroke-width="2.600" stroke-linecap="round"/>` : `<ellipse cx="50" cy="64" rx="4.200" ry="3" fill="${["Bunny", "Cat", "Mouse"].includes(n) ? "#e0567f" : "#2a2130"}"/><path d="M44 70Q47 73 50 70Q53 73 56 70" fill="none" stroke="#2a2130" stroke-width="2" stroke-linecap="round"/>`);
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="${size}" height="${size}"><defs>${grad("ab", [[0, c], [1, d]])}${rad("ah", [[0, a], [1, b]], 0.4, 0.15, 1)}<clipPath id="ac"><circle cx="50" cy="50" r="50"/></clipPath><filter id="as" x="-30%" y="-30%" width="160%" height="170%"><feDropShadow dx="0" dy="2" stdDeviation="2.500" flood-color="#07122b" flood-opacity=".3"/></filter></defs><g clip-path="url(#ac)"><rect width="100" height="100" fill="url(#ab)"/><g filter="url(#as)" transform="translate(0 4)">${ears}${head}</g><g transform="translate(0 4)">${face}<ellipse cx="38" cy="39" rx="7" ry="3" fill="#fff" opacity="${n === "Frog" ? 0 : 0.55}" transform="rotate(-24 38 39)"/></g></g></svg>`;
  };
  // Just the object, no frame: empty states and illustrations.
  const object = (id, size = 160) => { const m = (X[id] || get(id)).make(false); return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="150 150 740 740" width="${size}" height="${size}"><defs>${FILTERS}${m.defs}</defs>${m.art}</svg>`; };

  // Same frame and lighting for all. Backgrounds swap to make the alternates.
  const BG = { dark: ["#454a57", "#12141a"], light: ["#ffffff", "#d9e0ea"], ocean: ["#4aa3ff", "#0b4fc4"], mint: ["#5eeac0", "#04806c"], sunset: ["#ffb45e", "#e4473a"], grape: ["#a98bff", "#4a27c4"], rose: ["#ff9ec0", "#cf2f6c"] };
  const FILTERS = `<filter id="sh" x="-30%" y="-30%" width="160%" height="170%"><feDropShadow dx="0" dy="20" stdDeviation="20" flood-color="#07122b" flood-opacity=".34"/></filter><filter id="sh2" x="-30%" y="-30%" width="160%" height="170%"><feDropShadow dx="0" dy="8" stdDeviation="9" flood-color="#07122b" flood-opacity=".3"/></filter><filter id="fs" x="-15%" y="-15%" width="130%" height="135%"><feGaussianBlur stdDeviation="14"/></filter>`;
  const get = (id) => C.find((c) => c.id === id) || X[id];
  const monoMask = (c) => `<mask id="mm" maskUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024">${c.mono}</mask>`;

  // variant: default | dark | light | minimal | any BG key. full: square with no frame (iOS, maskable).
  function svg(id, { variant = "default", small = false, full = false, size = 1024 } = {}) {
    const c = get(id), bg = BG[variant] || c.bg, pale = parseInt(bg[0].slice(1, 3), 16) + parseInt(bg[0].slice(3, 5), 16) + parseInt(bg[0].slice(5, 7), 16) > 700;
    let defs = FILTERS + grad("bg", [[0, bg[0]], [1, bg[1]]]) + rad("gl0", [[0, "#fff", variant === "dark" ? 0.16 : 0.38], [1, "#fff", 0]], 0.5, 0, 0.75) + grad("ed", [[0, "#fff", 0.8], [0.35, "#fff", 0.05], [0.8, "#000", 0], [1, "#000", 0.22]]), art;
    if (variant === "minimal") { defs += monoMask(c) + grad("mg", pale ? [[0, "#5a6b86"], [1, "#26324a"]] : [[0, "#ffffff"], [1, "#dfe9f7"]]); art = `<g filter="url(#sh)"><g transform="translate(512 512) scale(${small ? 0.98 : 0.84}) translate(-512 -512)"><rect width="1024" height="1024" fill="url(#mg)" mask="url(#mm)"/></g></g>`; }
    else { const m = c.make(small, variant === "light"); defs += m.defs; art = small ? `<g transform="translate(512 512) scale(1.1) translate(-512 -512)">${m.art}</g>` : m.art; }
    defs += `<clipPath id="bd"><path d="${BODY}"/></clipPath>`;
    const vb = full ? "100 100 824 824" : "0 0 1024 1024";
    const back = full ? `<g id="background"><rect x="100" y="100" width="824" height="824" fill="url(#bg)"/><rect x="100" y="100" width="824" height="620" fill="url(#gl0)"/></g><g id="object">${art}</g>`
      : `${small ? "" : `<g id="shadow"><path d="${BODY}" transform="translate(0 14)" fill="#000" opacity=".32" filter="url(#fs)"/></g>`}<g clip-path="url(#bd)"><g id="background"><path d="${BODY}" fill="url(#bg)"/><rect x="100" y="100" width="824" height="620" fill="url(#gl0)"/></g><g id="object">${art}</g></g><g id="edge" clip-path="url(#bd)"><path d="${BODY}" fill="none" stroke="url(#ed)" stroke-width="${small ? 20 : 12}"/></g>`;
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${small && !full ? "72 72 880 880" : vb}" width="${size}" height="${size}"><defs>${defs}</defs>${back}</svg>`;
  }
  const mono = (id, color = "#000", size = 1024, zoom = 1) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${512 - 362 / zoom} ${512 - 362 / zoom} ${724 / zoom} ${724 / zoom}" width="${size}" height="${size}"><defs>${monoMask(get(id))}</defs><rect width="1024" height="1024" fill="${color}" mask="url(#mm)"/></svg>`;

  // In-app tiles: a white glyph on a small coloured squircle. d is a 20x20 path from the app's icon set.
  const TILE = { blue: ["#5db4ff", "#0a62e0"], green: ["#5fe08a", "#149a48"], teal: ["#4fe3d0", "#078f8a"], orange: ["#ffbd5a", "#f0760f"], red: ["#ff8b7a", "#df3230"], purple: ["#b196ff", "#6a3fe0"], pink: ["#ff9cc4", "#dc3a7c"], gray: ["#b3bac6", "#6b7482"], indigo: ["#8d9bff", "#3d46d4"], graphite: ["#6d7787", "#2b313c"] };
  const tile = (d, color, size = 28) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="${size}" height="${size}"><defs>${grad("t", [[0, TILE[color][0]], [1, TILE[color][1]]])}${grad("e", [[0, "#fff", 0.65], [0.4, "#fff", 0]])}</defs><path d="${squircle(2, 2, 96, 22)}" fill="url(#t)"/><path d="${squircle(3.5, 3.5, 93, 21)}" fill="none" stroke="url(#e)" stroke-width="3"/><g transform="translate(18 18) scale(3.2)" fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="${d}" stroke="#000" stroke-opacity=".22" stroke-width="1.8" transform="translate(0 .55)"/><path d="${d}" stroke="#fff" stroke-width="1.8"/></g></svg>`;

  const api = { list: C.filter((c) => c.group !== "art").map(({ group, id, name, idea, bg }) => ({ group, id, name, idea, bg })), svg, mono, object, avatar, avatars: AV.map((a) => a[0]), tile, squircle, coin, coinDefs, grad, rad, FILTERS, BG };
  if (typeof module !== "undefined" && module.exports) module.exports = api; else root.FluidIcons = api;
})(this);
