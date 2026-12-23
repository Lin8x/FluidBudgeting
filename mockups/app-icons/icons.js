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

  // Family signature: glassy liquid. Drawn over whatever stands in it.
  const wave = (y, a, bottom = 940) => `M80 ${y}C190 ${y - a} 270 ${y - a} 390 ${y}S620 ${y + a} 720 ${y}S880 ${y - a} 960 ${y - a * 0.4}V${bottom}H80Z`;
  const crest = (y, a) => `M80 ${y}C190 ${y - a} 270 ${y - a} 390 ${y}S620 ${y + a} 720 ${y}S880 ${y - a} 960 ${y - a * 0.4}`;
  const water = (y, a, hi, lo) => ({
    defs: grad("wf", [[0, hi, 0.86], [0.45, lo, 0.93], [1, lo, 1]]) + grad("wb", [[0, "#fff", 0.45], [1, hi, 0.25]]),
    back: `<path d="${wave(y - 34, -a * 0.8)}" fill="url(#wb)"/>`,
    front: `<path d="${wave(y, a)}" fill="url(#wf)"/><path d="${crest(y + 7, a)}" fill="none" stroke="#fff" stroke-opacity=".75" stroke-width="13"/><path d="${crest(y + 34, a)}" fill="none" stroke="#fff" stroke-opacity=".16" stroke-width="34"/>`,
  });
  // Coin with an embossed wave instead of a currency sign.
  const coinDefs = grad("cr", [[0, "#ffe9a3"], [0.5, "#f3b32c"], [1, "#b86f0c"]]) + grad("cf", [[0, "#ffd968"], [1, "#eda31c"]]) + grad("ci", [[0, "#b9720f"], [1, "#fff0b8"]]);
  const coin = (x, y, r, small) => `<g transform="translate(${x} ${y}) scale(${f(r / 100)})"><circle r="100" fill="url(#cr)"/><circle r="80" fill="url(#cf)" stroke="url(#ci)" stroke-width="5"/>` +
    `<path d="M-46 8C-28-18-14-18 2 2S32 22 48-6" fill="none" stroke="#a9650a" stroke-opacity=".55" stroke-width="${small ? 24 : 18}" stroke-linecap="round" transform="translate(0 5)"/><path d="M-46 8C-28-18-14-18 2 2S32 22 48-6" fill="none" stroke="#fff3c4" stroke-width="${small ? 22 : 16}" stroke-linecap="round"/>` +
    (small ? "" : `<path d="M-66-62A91 91 0 0 1 40-82" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="7" stroke-linecap="round"/>`) + `</g>`;

  const C = [];
  const add = (id, name, idea, bg, make, mono, glow) => C.push({ id, name, idea, bg, make, mono, glow });

  add("tide", "Tide", "Three pillars rising out of water. Closest to today's icon.", ["#4aa3ff", "#0b4fc4"], (s, light) => {
    const w = water(s ? 640 : 626, s ? 44 : 50, "#6ff5d6", "#04a98a");
    const bar = (x, y, bw) => `<rect x="${x}" y="${y}" width="${bw}" height="${880 - y}" rx="${s ? 40 : 46}" fill="url(#p)"/>` + (s ? "" : `<rect x="${x + 5}" y="${y + 5}" width="${bw - 10}" height="${880 - y}" rx="42" fill="none" stroke="url(#pe)" stroke-width="9"/><rect x="${x + 25}" y="${y + 34}" width="17" height="${Math.max(60, 560 - y)}" rx="8.5" fill="#fff" opacity=".85"/>`);
    return { defs: w.defs + grad("p", light ? [[0, "#8cc6ff"], [0.45, "#4a9bff"], [1, "#0b4fc4"]] : [[0, "#fff"], [0.45, "#eef4ff"], [1, "#a9c2ee"]], "0 0 1 .12") + grad("pe", [[0, "#fff"], [0.4, "#fff", 0]]),
      art: w.back + `<g filter="url(#sh)">${s ? bar(236, 470, 152) + bar(436, 350, 152) + bar(636, 215, 152) : bar(262, 470, 138) + bar(443, 350, 138) + bar(624, 222, 138)}</g>` + w.front };
  }, `<rect x="236" y="450" width="150" height="230" rx="42" fill="#fff"/><rect x="437" y="330" width="150" height="350" rx="42" fill="#fff"/><rect x="638" y="210" width="150" height="470" rx="42" fill="#fff"/><path d="M190 640C290 560 380 590 480 640S720 700 834 590V760Q834 824 770 824H254Q190 824 190 760Z" fill="#fff" stroke="#000" stroke-width="40"/>`);

  add("coin", "Coin afloat", "A gold coin half dipped in water: cash flow, literally.", ["#2fd3d9", "#0a6f96"], (s) => {
    const w = water(s ? 640 : 632, 46, "#8df3ff", "#0a86b8");
    return { defs: w.defs + coinDefs, art: w.back + `<g filter="url(#sh)">${coin(512, 470, s ? 285 : 254, s)}</g>` + w.front };
  }, `<circle cx="512" cy="430" r="250" fill="#fff"/><circle cx="512" cy="430" r="196" fill="none" stroke="#000" stroke-width="22"/><path d="M402 436C446 384 474 384 512 420S588 466 632 406" fill="none" stroke="#000" stroke-width="44" stroke-linecap="round"/><path d="M150 590C270 510 380 540 480 590S760 660 874 540V900H150Z" fill="#000"/><path d="M196 668C290 600 390 610 490 660S740 710 828 620M196 784C290 716 390 726 490 776S740 826 828 736" fill="none" stroke="#fff" stroke-width="66" stroke-linecap="round"/>`);

  add("jar", "Savings jar", "A glass jar filling up with liquid savings.", ["#ffd46b", "#f58a1f"], (s) => {
    const body = "M340 356H684C704 390 762 402 762 474V734Q762 812 684 812H340Q262 812 262 734V474C262 402 320 390 340 356Z";
    return { defs: coinDefs + grad("gl", [[0, "#fff", 0.62], [1, "#fff", 0.3]]) + grad("li", [[0, "#5ff0c4"], [1, "#068c74"]]) + grad("lid", [[0, "#ffffff"], [0.5, "#dbe3ee"], [1, "#93a2b8"]]) + grad("gh", [[0, "#fff", 0.95], [1, "#fff", 0.15]]) + `<clipPath id="jc"><path d="${body}"/></clipPath>`,
      art: `<g filter="url(#sh)"><path d="${body}" fill="url(#gl)"/></g><g clip-path="url(#jc)"><path d="M250 545C330 500 400 500 500 545S690 590 780 535V830H250Z" fill="#c9fff0" opacity=".7"/>${s ? "" : `<g transform="rotate(-14 470 540)">${coin(470, 540, 84)}</g>`}<path d="M250 580C330 625 420 620 512 580S700 540 780 580V830H250Z" fill="url(#li)" opacity=".94"/><path d="M250 586C330 631 420 626 512 586S700 546 780 586" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="12"/></g><path d="${body}" fill="none" stroke="#fff" stroke-opacity=".85" stroke-width="${s ? 26 : 14}"/>` +
        (s ? "" : `<rect x="298" y="470" width="30" height="270" rx="15" fill="url(#gh)"/><rect x="704" y="500" width="14" height="190" rx="7" fill="#fff" opacity=".5"/>`) +
        `<g filter="url(#sh2)"><rect x="306" y="216" width="412" height="${s ? 140 : 128}" rx="38" fill="url(#lid)"/></g>` + (s ? "" : `<path d="M340 292H684M340 318H684" stroke="#5f6f88" stroke-opacity=".28" stroke-width="7" stroke-linecap="round"/><rect x="330" y="230" width="364" height="16" rx="8" fill="#fff"/>`) };
  }, `<rect x="306" y="190" width="412" height="124" rx="38" fill="#fff"/><path d="M340 352H684C704 386 772 398 772 470V744Q772 834 684 834H340Q252 834 252 744V470C252 398 320 386 340 352Z" fill="#fff"/><path d="M306 480Q312 440 352 412H672Q712 440 718 480V540C640 500 590 500 512 545S380 590 306 545Z" fill="#000"/>`);

  add("wallet", "Wallet", "A leather wallet with two cards showing.", ["#fff1d6", "#f0be7c"], (s) => ({
    defs: grad("le", [[0, "#c8643a"], [1, "#7c2d17"]]) + grad("lb", [[0, "#8d3a1f"], [1, "#5b1e0f"]]) + grad("c1", [[0, "#5fd8ff"], [1, "#1a7be0"]]) + grad("c2", [[0, "#8bf0c5"], [1, "#12a37d"]]) + grad("st", [[0, "#dc7a4c"], [1, "#96401f"]]) + grad("br", [[0, "#fff1bd"], [1, "#d8922a"]]),
    art: `<g filter="url(#sh)"><rect x="222" y="330" width="580" height="450" rx="78" fill="url(#lb)"/></g><g filter="url(#sh2)"><rect x="284" y="232" width="456" height="300" rx="44" fill="url(#c1)"/></g>${s ? "" : `<path d="M322 240H702" stroke="#fff" stroke-opacity=".7" stroke-width="7" stroke-linecap="round"/>`}<g filter="url(#sh2)"><rect x="264" y="306" width="496" height="300" rx="44" fill="url(#c2)"/></g>${s ? "" : `<path d="M302 314H722" stroke="#fff" stroke-opacity=".7" stroke-width="7" stroke-linecap="round"/>`}` +
      `<g filter="url(#sh2)"><path d="M222 440Q222 392 270 392H398C430 392 436 442 512 442S594 392 626 392H754Q802 392 802 440V706Q802 790 718 790H306Q222 790 222 706Z" fill="url(#le)"/></g>` +
      (s ? "" : `<path d="M250 438Q252 414 276 414H392C424 416 436 464 512 464S600 416 632 414H748Q772 414 774 438V700Q774 762 712 762H312Q250 762 250 700Z" fill="none" stroke="#ffc79b" stroke-opacity=".75" stroke-width="7" stroke-dasharray="20 14" stroke-linecap="round"/><path d="M234 430Q238 401 272 400H396C426 401 436 450 512 450S598 401 628 400H752Q786 401 790 430" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width="7"/>`) +
      `<g filter="url(#sh2)"><path d="M836 536H672Q612 536 612 596T672 656H836Q${s ? "850 656 850 640V552Q850 536 836 536" : "846 656 846 644V548Q846 536 836 536"}Z" fill="url(#st)"/><circle cx="678" cy="596" r="${s ? 40 : 32}" fill="url(#br)"/></g>`,
  }), `<path d="M300 356V270Q300 216 354 216H670Q724 216 724 270V356Z" fill="#fff"/><path d="M190 460Q190 396 254 396H770Q834 396 834 460V528H690Q612 528 612 606T690 684H834V740Q834 818 756 818H268Q190 818 190 740Z" fill="#fff"/><rect x="654" y="570" width="196" height="72" rx="36" fill="#fff"/>`);

  add("pig", "Piggy", "A friendly piggy bank, face on, with a coin going in.", ["#c9ecff", "#58aef2"], (s) => ({
    defs: coinDefs + rad("pk", [[0, "#ffd3e0"], [0.55, "#ff9dbd"], [1, "#e2588b"]], 0.42, 0.28, 0.78) + grad("ear", [[0, "#ffb3cb"], [1, "#d64c80"]]) + grad("sn", [[0, "#ffc4d6"], [1, "#f0759f"]]),
    art: `<g filter="url(#sh2)">${coin(512, 268, s ? 112 : 100, s)}</g><g filter="url(#sh)"><path d="M262 420C216 330 230 270 262 262C312 252 372 300 400 352Z" fill="url(#ear)"/><path d="M762 420C808 330 794 270 762 262C712 252 652 300 624 352Z" fill="url(#ear)"/><rect x="222" y="300" width="580" height="500" rx="245" fill="url(#pk)"/></g>` +
      `<rect x="412" y="318" width="200" height="30" rx="15" fill="#a72c5c"/>` + (s ? "" : `<ellipse cx="356" cy="404" rx="66" ry="30" fill="#fff" opacity=".5" transform="rotate(-32 356 404)"/><ellipse cx="300" cy="610" rx="42" ry="26" fill="#ff6d9c" opacity=".45"/><ellipse cx="724" cy="610" rx="42" ry="26" fill="#ff6d9c" opacity=".45"/>`) +
      `<circle cx="372" cy="508" r="${s ? 40 : 31}" fill="#48162b"/><circle cx="652" cy="508" r="${s ? 40 : 31}" fill="#48162b"/>` + (s ? "" : `<circle cx="382" cy="497" r="10" fill="#fff"/><circle cx="662" cy="497" r="10" fill="#fff"/>`) +
      `<g filter="url(#sh2)"><rect x="396" y="540" width="232" height="166" rx="82" fill="url(#sn)"/></g>${s ? "" : `<path d="M440 562Q512 544 584 562" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="10" stroke-linecap="round"/>`}<ellipse cx="468" cy="624" rx="${s ? 26 : 20}" ry="34" fill="#a72c5c"/><ellipse cx="556" cy="624" rx="${s ? 26 : 20}" ry="34" fill="#a72c5c"/>`,
  }), `<circle cx="512" cy="236" r="84" fill="#fff"/><path d="M250 470C190 340 210 262 252 254C312 246 376 300 410 352ZM774 470C834 340 814 262 772 254C712 246 648 300 614 352Z" fill="#fff"/><rect x="212" y="312" width="600" height="510" rx="250" fill="#fff" stroke="#000" stroke-width="28"/><circle cx="372" cy="508" r="36" fill="#000"/><circle cx="652" cy="508" r="36" fill="#000"/><rect x="386" y="560" width="252" height="176" rx="86" fill="#000"/><ellipse cx="462" cy="648" rx="25" ry="36" fill="#fff"/><ellipse cx="562" cy="648" rx="25" ry="36" fill="#fff"/>`);

  add("ring", "Spending ring", "Where the money goes, as a chunky ring around a drop.", ["#ffffff", "#dbe3ee"], (s) => {
    const segs = [["#5cb6ff", "#1666e0", 6, 142], ["#5ff0c4", "#04a184", 156, 226], ["#ffd45e", "#f29a12", 240, 296], ["#ff9b7d", "#ec4d3c", 310, 352]];
    const W = s ? 150 : 124, R = 226;
    const drop = "M512 402C560 462 588 500 588 546A76 76 0 0 1 436 546C436 500 464 462 512 402Z";
    return { defs: segs.map((g, i) => `<linearGradient id="g${i}" gradientUnits="userSpaceOnUse" x1="0" y1="220" x2="0" y2="800"><stop offset="0" stop-color="${g[0]}"/><stop offset="1" stop-color="${g[1]}"/></linearGradient>`).join("") + grad("dr", [[0, "#8fd6ff"], [1, "#1666e0"]]),
      art: `<g filter="url(#sh)">${segs.map((g, i) => `<path d="${arc(512, 512, R, g[2], g[3])}" fill="none" stroke="url(#g${i})" stroke-width="${W}"/>`).join("")}</g>` + (s ? "" : segs.map((g) => `<path d="${arc(512, 512, R + 50, g[2] + 2, g[3] - 2)}" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="9" stroke-linecap="round"/><path d="${arc(512, 512, R - 54, g[2] + 3, g[3] - 3)}" fill="none" stroke="#000" stroke-opacity=".1" stroke-width="14"/>`).join("") + `<g filter="url(#sh2)"><path d="${drop}" fill="url(#dr)"/></g><path d="M466 540Q468 508 490 478" fill="none" stroke="#fff" stroke-opacity=".85" stroke-width="13" stroke-linecap="round"/>`) };
  }, [[6, 142], [156, 226], [240, 296], [310, 352]].map(([a, b]) => `<path d="${arc(512, 512, 244, a, b)}" fill="none" stroke="#fff" stroke-width="130"/>`).join("") + `<path d="M512 392C562 456 592 496 592 546A80 80 0 0 1 432 546C432 496 462 456 512 392Z" fill="#fff"/>`);

  add("envelope", "Envelope", "The classic envelope budget, with cash tucked inside.", ["#4fd89a", "#08744f"], (s) => ({
    defs: grad("pb", [[0, "#d9c49a"], [1, "#b79a63"]]) + grad("pf", [[0, "#fffaf0"], [1, "#efdcb4"]]) + grad("pl", [[0, "#f7e8c8"], [1, "#e3caa0"]]) + grad("n1", [[0, "#b9f7d2"], [1, "#4bbf86"]]) + grad("n2", [[0, "#8fe8b6"], [1, "#2f9e6b"]]) + grad("wx", [[0, "#6cc4ff"], [1, "#1360d6"]]),
    art: `<g filter="url(#sh)"><rect x="210" y="400" width="604" height="390" rx="56" fill="url(#pb)"/></g><g filter="url(#sh2)" transform="rotate(-5 512 420)"><rect x="284" y="232" width="456" height="330" rx="32" fill="url(#n2)"/></g><g filter="url(#sh2)" transform="rotate(3 512 440)"><rect x="284" y="282" width="456" height="330" rx="32" fill="url(#n1)"/>${s ? "" : `<rect x="312" y="310" width="400" height="280" rx="18" fill="none" stroke="#1f8a5a" stroke-opacity=".55" stroke-width="8"/><circle cx="512" cy="420" r="62" fill="none" stroke="#1f8a5a" stroke-opacity=".55" stroke-width="8"/>`}</g>` +
      `<path d="M210 446Q210 424 236 436L512 610V790H266Q210 790 210 734Z" fill="url(#pl)"/><path d="M814 446Q814 424 788 436L512 610V790H758Q814 790 814 734Z" fill="url(#pl)"/><g filter="url(#sh2)"><path d="M222 770L470 600Q512 572 554 600L802 770Q786 792 758 792H266Q238 792 222 770Z" fill="url(#pf)"/></g>` +
      (s ? "" : `<path d="M218 444L470 606M806 444L554 606" stroke="#fff" stroke-opacity=".8" stroke-width="7" stroke-linecap="round"/>`) +
      `<g filter="url(#sh2)"><circle cx="512" cy="640" r="${s ? 84 : 66}" fill="url(#wx)"/></g>` + (s ? "" : `<path d="M478 646C490 624 502 624 514 638S536 652 548 630" fill="none" stroke="#fff" stroke-width="13" stroke-linecap="round"/>`),
  }), `<path d="M296 392V274Q296 228 342 228H682Q728 228 728 274V392L512 540Z" fill="#fff"/><path d="M190 444L460 632Q512 666 564 632L834 444V734Q834 812 756 812H268Q190 812 190 734Z" fill="#fff"/>`);

  add("vault", "Vault", "A bank-vault door. Leans on the app being private and locked.", ["#697586", "#1f252f"], (s) => {
    const spokes = [0, 120, 240];
    return { defs: grad("s1", [[0, "#f5f8fc"], [0.5, "#b4bfcd"], [1, "#6a7789"]]) + grad("s2", [[0, "#8492a5"], [1, "#dfe6ee"]]) + rad("s3", [[0, "#f7fafd"], [1, "#a9b5c5"]], 0.5, 0.2, 0.9) + grad("hd", [[0, "#ffffff"], [1, "#8d9aad"]]) + rad("tl", [[0, "#c5fff0"], [0.5, "#3fe3bd"], [1, "#03967c"]], 0.4, 0.3, 0.8),
      art: `<g filter="url(#sh)"><circle cx="512" cy="512" r="300" fill="url(#s1)"/></g><circle cx="512" cy="512" r="${s ? 236 : 246}" fill="url(#s2)"/><circle cx="512" cy="512" r="${s ? 220 : 232}" fill="url(#s3)"/>` +
        (s ? "" : Array.from({ length: 12 }, (_, i) => { const [x, y] = polar(512, 512, 273, i * 30 + 15); return `<circle cx="${x}" cy="${y}" r="13" fill="#5f6c7e"/><circle cx="${x}" cy="${y + 2}" r="10" fill="#eef3f8"/>`; }).join("") + `<circle cx="512" cy="512" r="196" fill="none" stroke="#8391a4" stroke-opacity=".6" stroke-width="16" stroke-dasharray="4 16.52"/>`) +
        `<g filter="url(#sh2)">${spokes.map((a) => { const [x, y] = polar(512, 512, s ? 176 : 158, a); return `<path d="M512 512L${x} ${y}" stroke="url(#hd0)" stroke-width="${s ? 60 : 42}" stroke-linecap="round"/><circle cx="${x}" cy="${y}" r="${s ? 46 : 36}" fill="url(#hd)"/>`; }).join("")}<circle cx="512" cy="512" r="${s ? 96 : 82}" fill="url(#hd)"/></g><circle cx="512" cy="512" r="${s ? 68 : 54}" fill="url(#tl)"/>`.replace(/url\(#hd0\)/g, "#c3ccd8") + (s ? "" : `<path d="${arc(512, 512, 287, -52, 40)}" fill="none" stroke="#fff" stroke-width="8" stroke-linecap="round"/>`) };
  }, `<circle cx="512" cy="512" r="322" fill="#fff"/><circle cx="512" cy="512" r="236" fill="#000"/>${[0, 120, 240].map((a) => { const [x, y] = polar(512, 512, 176, a); return `<path d="M512 512L${x} ${y}" stroke="#fff" stroke-width="60" stroke-linecap="round"/>`; }).join("")}<circle cx="512" cy="512" r="100" fill="#fff"/><circle cx="512" cy="512" r="46" fill="#000"/>`);

  add("drop", "Drop", "One glass drop with your balance rising inside it.", ["#f4fbff", "#b5dcf8"], (s) => {
    const d = "M512 196C626 330 742 440 742 580A230 230 0 0 1 282 580C282 440 398 330 512 196Z";
    return { defs: grad("d1", [[0, "#9be4ff"], [0.55, "#2f93f5"], [1, "#0b49bd"]]) + grad("d2", [[0, "#7dffe0"], [1, "#05a58a"]]) + rad("d3", [[0, "#8ffff0", 0.85], [1, "#8ffff0", 0]]) + `<clipPath id="dc"><path d="${d}"/></clipPath>`,
      art: `<g filter="url(#sh)"><path d="${d}" fill="url(#d1)"/></g><g clip-path="url(#dc)"><path d="M250 690C350 690 380 610 470 600S620 560 780 420V840H250Z" fill="url(#d2)"/><path d="M250 690C350 690 380 610 470 600S620 560 780 420" fill="none" stroke="#fff" stroke-width="${s ? 34 : 18}"/>${s ? "" : `<ellipse cx="560" cy="770" rx="190" ry="80" fill="url(#d3)"/>`}</g>` + (s ? "" : `<path d="${d}" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width="10" clip-path="url(#dc)"/><path d="M334 560C340 480 392 410 446 344" fill="none" stroke="#fff" stroke-opacity=".9" stroke-width="28" stroke-linecap="round"/><circle cx="330" cy="618" r="14" fill="#fff" opacity=".9"/>`) };
  }, `<path d="M512 166C642 320 772 440 772 590A260 260 0 0 1 252 590C252 440 382 320 512 166Z" fill="#fff"/><path d="M322 690C400 680 420 610 500 598S640 560 706 480" fill="none" stroke="#000" stroke-width="56" stroke-linecap="round"/>`);

  add("gauge", "Gauge", "How much of the budget is left, at a glance.", ["#9b7bff", "#4a27c4"], (s) => {
    const seg = [["#2fd6a8", -122, -46], ["#ffc93d", -36, 36], ["#ff6a55", 46, 122]];
    const [nx, ny] = polar(512, 530, s ? 190 : 186, -28), rot = -28;
    return { defs: rad("fa", [[0, "#ffffff"], [1, "#d8dcee"]], 0.5, 0.15, 1) + grad("fr", [[0, "#ffffff"], [0.5, "#c5cbe2"], [1, "#7f86ad"]]) + grad("nd", [[0, "#474c74"], [1, "#1c1f3d"]]),
      art: `<g filter="url(#sh)"><circle cx="512" cy="512" r="300" fill="url(#fr)"/></g><circle cx="512" cy="512" r="272" fill="url(#fa)"/>${seg.map(([c, a, b]) => `<path d="${arc(512, 530, 200, a, b)}" fill="none" stroke="${c}" stroke-width="${s ? 84 : 58}" stroke-linecap="${s ? "butt" : "round"}"/>`).join("")}` +
        (s ? "" : seg.map(([, a, b]) => `<path d="${arc(512, 530, 214, a, b)}" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="9" stroke-linecap="round"/>`).join("") + `<path d="${arc(512, 512, 286, -55, 40)}" fill="none" stroke="#fff" stroke-width="9" stroke-linecap="round"/>`) +
        `<g filter="url(#sh2)"><g transform="rotate(${rot} 512 530)"><path d="M512 ${s ? 330 : 322}L${s ? 552 : 542} 530H${s ? 472 : 482}Z" fill="url(#nd)" stroke="#1c1f3d" stroke-width="12" stroke-linejoin="round"/></g><circle cx="512" cy="530" r="${s ? 66 : 54}" fill="url(#nd)"/></g>` + (s ? "" : `<circle cx="512" cy="530" r="20" fill="#cfd4ee"/>`) };
  }, `<path d="${arc(512, 560, 264, -118, -44)}" fill="none" stroke="#fff" stroke-width="104" stroke-linecap="butt"/><path d="${arc(512, 560, 264, -34, 34)}" fill="none" stroke="#fff" stroke-width="104"/><path d="${arc(512, 560, 264, 44, 118)}" fill="none" stroke="#fff" stroke-width="104"/><g transform="rotate(-28 512 560)"><path d="M512 366L556 560H468Z" fill="#fff" stroke="#fff" stroke-width="16" stroke-linejoin="round"/></g><circle cx="512" cy="560" r="76" fill="#fff"/>`);

  add("abacus", "Abacus", "The original budgeting tool, with bright glass beads.", ["#5fe0dc", "#0d7f95"], (s) => {
    const rows = s ? [[395, [[330, 0], [430, 0], [690, 1]]], [605, [[330, 2], [590, 3], [690, 3]]]] : [[364, [[316, 0], [398, 0], [480, 0], [704, 1]]], [512, [[316, 2], [622, 3], [704, 3]]], [660, [[316, 4], [398, 4], [622, 1], [704, 1]]]];
    const col = [["#ffb09b", "#e8412f"], ["#ffe08a", "#f0a014"], ["#a8d4ff", "#1c6fe6"], ["#c9b5ff", "#6a43e0"], ["#a9f7d6", "#0ba57f"]];
    const bw = s ? 92 : 72, bh = s ? 160 : 116;
    return { defs: grad("wd", [[0, "#ffe3b8"], [0.5, "#e2a35c"], [1, "#a8662a"]]) + grad("rd", [[0, "#ffffff"], [1, "#7f8ea0"]]) + grad("in", [[0, "#07506a", 0.55], [1, "#07506a", 0.2]]) + col.map((c, i) => rad("b" + i, [[0, c[0]], [1, c[1]]], 0.4, 0.22, 0.85)).join(""),
      art: `<rect x="250" y="270" width="524" height="484" fill="url(#in)"/>${rows.map(([y]) => `<rect x="250" y="${y - 8}" width="524" height="16" fill="url(#rd)"/>`).join("")}<g filter="url(#sh2)">${rows.map(([y, b]) => b.map(([x, c]) => `<rect x="${x - bw / 2}" y="${y - bh / 2}" width="${bw}" height="${bh}" rx="${bw / 2 - 2}" fill="url(#b${c})"/>` + (s ? "" : `<ellipse cx="${x - 10}" cy="${y - 32}" rx="13" ry="9" fill="#fff" opacity=".75"/>`)).join("")).join("")}</g>` +
        `<g filter="url(#sh)"><path fill-rule="evenodd" d="M284 206H740Q818 206 818 284V740Q818 818 740 818H284Q206 818 206 740V284Q206 206 284 206ZM300 266Q266 266 266 300V724Q266 758 300 758H724Q758 758 758 724V300Q758 266 724 266Z" fill="url(#wd)"/></g>` + (s ? "" : `<path d="M284 216H740Q806 218 808 284" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="8" stroke-linecap="round"/>`) };
  }, `<rect x="196" y="196" width="632" height="632" rx="90" fill="#fff"/><rect x="266" y="266" width="492" height="492" rx="40" fill="#000"/><path d="M266 400H758M266 624H758" stroke="#fff" stroke-width="22"/>${[[350, 400], [454, 400], [676, 400], [350, 624], [572, 624], [676, 624]].map(([x, y]) => `<rect x="${x - 45}" y="${y - 84}" width="90" height="168" rx="42" fill="#fff"/>`).join("")}`);

  add("receipt", "Receipt", "A fresh receipt sliding out: every purchase, sorted.", ["#ff9a76", "#d93a45"], (s) => {
    const p = "M318 330H706V752L674 784L641.700 752L609.300 784L577 752L544.700 784L512 752L479.300 784L447 752L414.700 784L382.300 752L350 784L318 752Z";
    const rows = [["#2f93f5", 398, 230], ["#ffb524", 398, 150], ["#12b48f", 398, 200]];
    return { defs: grad("pa", [[0, "#cfd3dd"], [0.12, "#ffffff"], [0.75, "#ffffff"], [1, "#e3e6ee"]]) + grad("sl", [[0, "#ffffff"], [0.5, "#dde2ec"], [1, "#9aa5ba"]]) + rows.map((r, i) => grad("r" + i, [[0, r[0], 0.75], [1, r[0]]])).join(""),
      art: `<g filter="url(#sh)"><rect x="216" y="222" width="592" height="150" rx="75" fill="url(#sl)"/></g>${s ? "" : `<rect x="256" y="234" width="512" height="12" rx="6" fill="#fff"/>`}<rect x="284" y="${s ? 284 : 292}" width="456" height="${s ? 46 : 34}" rx="17" fill="#3d4358"/><g filter="url(#sh)"><path d="${s ? "M318 314H706V790L641 730L577 790L512 730L447 790L383 730L318 790Z" : p.replace("330", "312")}" fill="url(#pa)"/></g>` +
        rows.map(([, , w], i) => s ? (i < 2 ? `<rect x="376" y="${430 + i * 120}" width="${i ? 170 : 272}" height="66" rx="33" fill="url(#r${i})"/>` : "") : `<circle cx="384" cy="${440 + i * 96}" r="26" fill="url(#r${i})"/><rect x="430" y="${424 + i * 96}" width="${w}" height="32" rx="16" fill="#c9cfdb"/>`).join("") };
  }, `<rect x="190" y="196" width="644" height="150" rx="75" fill="#fff"/><path d="M300 300H724V840L653 776L583 840L512 776L441 840L371 776L300 840Z" fill="#fff" stroke="#000" stroke-width="30"/><path d="M404 470H620M404 600H540" stroke="#000" stroke-width="60" stroke-linecap="round"/>`);

  // Not app icons for this app: a sketch for the family row, and extra art for empty states.
  const X = {
    messages: { bg: ["#7be06a", "#0f8f4a"], make: () => { const w = water(560, 40, "#8df3ff", "#1583d8"); const b = "M330 246H694Q806 246 806 358V566Q806 678 694 678H520L388 790Q366 806 366 776V678H330Q218 678 218 566V358Q218 246 330 246Z"; return { defs: w.defs + grad("mb", [[0, "#ffffff"], [1, "#d5e6f7"]]) + `<clipPath id="mc"><path d="${b}"/></clipPath>`, art: `<g filter="url(#sh)"><path d="${b}" fill="url(#mb)"/></g><g clip-path="url(#mc)">${w.front}<path d="${b}" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="16"/></g>` }; } },
    target: { make: () => ({ defs: grad("t1", [[0, "#ff9b86"], [1, "#d92f3b"]]) + grad("t2", [[0, "#ffffff"], [1, "#d5dbe8"]]) + grad("t3", [[0, "#8fd0ff"], [1, "#1360d6"]]), art: `<g filter="url(#sh)"><circle cx="512" cy="512" r="290" fill="url(#t1)"/></g><circle cx="512" cy="512" r="212" fill="url(#t2)"/><circle cx="512" cy="512" r="136" fill="url(#t1)"/><circle cx="512" cy="512" r="62" fill="url(#t2)"/><path d="${arc(512, 512, 272, -60, 30)}" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="12" stroke-linecap="round"/><g filter="url(#sh2)"><path d="M512 512L716 308" stroke="#2b3553" stroke-width="26" stroke-linecap="round"/><path d="M700 324L708 226L798 170L806 252L858 290L800 340Z" fill="url(#t3)"/></g>` }) },
  };
  // Avatars: one head, different ears and faces, same light.
  const AV = [["Bear", "#e9b27a", "#9a5a2a", "#cfeaff", "#5aa9ee"], ["Cat", "#ffc36b", "#e07a17", "#d9f7e8", "#3fbf93"], ["Bunny", "#ffffff", "#c3cbdc", "#ffd9e6", "#f07fa8"], ["Frog", "#a4ec7c", "#3a9b3e", "#fff0c4", "#f3b83c"], ["Panda", "#ffffff", "#ccd3df", "#e2dcff", "#8a6cf0"], ["Drop", "#8fdcff", "#1463d8", "#eafcff", "#8fd3e6"]];
  const avatar = (i, size = 72) => {
    const [n, a, b, c, d] = AV[i], dark = n === "Panda" ? "#39404f" : "url(#ah)";
    const ears = { Bear: `<circle cx="29" cy="33" r="12" fill="${dark}"/><circle cx="71" cy="33" r="12" fill="${dark}"/><circle cx="29" cy="34" r="6" fill="#ffd9b0"/><circle cx="71" cy="34" r="6" fill="#ffd9b0"/>`, Panda: `<circle cx="28" cy="33" r="12" fill="${dark}"/><circle cx="72" cy="33" r="12" fill="${dark}"/>`, Cat: `<path d="M21 52L23 20Q24 16 28 19L48 34ZM79 52L77 20Q76 16 72 19L52 34Z" fill="${dark}"/><path d="M27 40L28 26L38 34ZM73 40L72 26L62 34Z" fill="#ffd3da"/>`, Bunny: `<ellipse cx="37" cy="22" rx="8.500" ry="21" fill="${dark}" transform="rotate(-8 37 22)"/><ellipse cx="63" cy="22" rx="8.500" ry="21" fill="${dark}" transform="rotate(8 63 22)"/><ellipse cx="37" cy="24" rx="4" ry="14" fill="#ffb8cf" transform="rotate(-8 37 24)"/><ellipse cx="63" cy="24" rx="4" ry="14" fill="#ffb8cf" transform="rotate(8 63 24)"/>`, Frog: `<circle cx="34" cy="34" r="13" fill="${dark}"/><circle cx="66" cy="34" r="13" fill="${dark}"/>`, Drop: "" }[n];
    const head = n === "Drop" ? `<path d="M50 14C64 32 79 45 79 62A29 27 0 0 1 21 62C21 45 36 32 50 14Z" fill="url(#ah)"/>` : `<ellipse cx="50" cy="57" rx="32" ry="28" fill="url(#ah)"/>`;
    const eyY = n === "Frog" ? 34 : n === "Drop" ? 58 : 54, ex = n === "Frog" ? 16 : 12;
    const face = (n === "Panda" ? `<ellipse cx="37" cy="55" rx="9" ry="10" fill="#39404f" transform="rotate(24 37 55)"/><ellipse cx="63" cy="55" rx="9" ry="10" fill="#39404f" transform="rotate(-24 63 55)"/>` : "") + (n === "Frog" ? `<circle cx="34" cy="34" r="8" fill="#fff"/><circle cx="66" cy="34" r="8" fill="#fff"/>` : "") +
      [50 - ex, 50 + ex].map((x) => `<circle cx="${x}" cy="${eyY}" r="4.200" fill="${n === "Panda" ? "#fff" : "#2a2130"}"/>${n === "Panda" ? `<circle cx="${x}" cy="${eyY + 0.5}" r="2.400" fill="#111"/>` : `<circle cx="${x + 1.3}" cy="${eyY - 1.5}" r="1.400" fill="#fff"/>`}`).join("") +
      ({ Bear: `<ellipse cx="50" cy="68" rx="12" ry="9" fill="#ffe3c2"/>`, Panda: "" }[n] || "") + (["Frog", "Drop"].includes(n) ? `<path d="M38 ${n === "Drop" ? 68 : 62}Q50 ${n === "Drop" ? 76 : 74} 62 ${n === "Drop" ? 68 : 62}" fill="none" stroke="#2a2130" stroke-width="2.600" stroke-linecap="round"/>` : `<ellipse cx="50" cy="64" rx="4.200" ry="3" fill="${n === "Bunny" || n === "Cat" ? "#e0567f" : "#2a2130"}"/><path d="M44 70Q47 73 50 70Q53 73 56 70" fill="none" stroke="#2a2130" stroke-width="2" stroke-linecap="round"/>`);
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

  const api = { list: C.map(({ id, name, idea, bg }) => ({ id, name, idea, bg })), svg, mono, object, avatar, avatars: AV.map((a) => a[0]), tile, squircle, coin, coinDefs, grad, rad, FILTERS, BG };
  if (typeof module !== "undefined" && module.exports) module.exports = api; else root.FluidIcons = api;
})(this);
