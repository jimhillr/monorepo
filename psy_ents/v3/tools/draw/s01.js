// Book 1, version 3 final cut: The Psy-Ents Go Climbing!
// Redrawn after Jim's nit-pick review of 2026-12-22 (see nits.md): a forest of giant trees, a real fallen log,
// ents riding inside the pack, a chalk bag on the harness, a lens close-up, a three-bolt anchor, nothing floating.
const K = require('./sc.js');
const { skyS, sunS, cloudC, ridge, forestBand, meadow, sunbeams, crag, tree, boulder, fernF, mushroomM, canopy, shadow, leafP, E, P, rope, qd, arrow, lines, win, zoom, card, link, glow, waves, figure, front, sp, f, rng, lin, shade, mix } = K;
const KATE = { id: 'kate', skin: '#B9774A', hair: '#2E1C14', style: 'pony', shirt: '#8E5BD9', stripe: '#C9A6F5', pants: '#1FA7A0', shoe: '#F2C230', hat: 'helmet', hatC: '#FF6B4A', harness: true, chalk: true };
const BEN = { id: 'ben', adult: true, skin: '#F0C29E', hair: '#8A5A2B', shirt: '#3FA65B', pants: '#3B5FB6', hat: 'helmet', hatC: '#FFC531', harness: true, beard: '#8A5A2B' };
const LAYERED = require('./layers.js').ON;
const flipX = (g) => `<g transform="translate(1325 0) scale(-1 1)">${g}</g>`;
const kite = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})" filter="url(#ink)"><path d="M0 -24 L17 0 L0 30 L-17 0Z" fill="#E0362C"/><path d="M0 -24 L0 30 M-17 0 L17 0" stroke="#A8261F" stroke-width="1.4"/><path d="M0 30 q-10 12 0 22 q8 8 -2 18" stroke="#FFD23F" stroke-width="2.4" fill="none"/></g>`;
const QD = (pts) => pts.map(q => qd(q[0], q[1])).join('');
const WOW = { eyes: 'wide', mouth: 'o' };

// ---------- the forest of giant trees ----------
const BARK = '#A9562E';
// one giant trunk: it runs off the top of the page, flares into roots at its base, and has deep bark furrows
function giant(x, w, base, seed = 1, o = {}) {
  const r = rng(seed), c = o.c || BARK, top = -30, wt = w * 0.8, fl = w * 0.5, [gf, gd] = lin([[0, mix(c, '#FFE9C8', 0.3)], [0.35, c], [1, shade(c, 0.55)]]);
  let g = (o.soft ? '' : shadow(x + w * 0.2, base + 4, w * 1.05, 12, 0.28)) + gd;
  g += `<path d="M${f(x - wt / 2)} ${top} L${f(x - w / 2)} ${f(base - 120)} Q${f(x - w / 2 - 4)} ${f(base - 30)} ${f(x - w / 2 - fl)} ${f(base + 6)} Q${f(x - w * 0.3)} ${f(base - 6)} ${f(x - w * 0.12)} ${f(base + 8)} Q${f(x)} ${f(base - 4)} ${f(x + w * 0.16)} ${f(base + 8)} Q${f(x + w * 0.34)} ${f(base - 6)} ${f(x + w / 2 + fl)} ${f(base + 6)} Q${f(x + w / 2 + 4)} ${f(base - 30)} ${f(x + w / 2)} ${f(base - 120)} L${f(x + wt / 2)} ${top}Z" fill="${gf}"${o.soft ? '' : ' filter="url(#ink)"'}/>`;
  if (o.soft) return g;
  const n = Math.round(w / 16);
  for (let i = 1; i < n; i++) { const t = i / n, x0 = x - wt / 2 + wt * t, x1 = x - w / 2 + w * t + (t - 0.5) * fl * 0.9; let d = `M${f(x0)} ${top}`; for (let y = 60; y <= base - 10; y += 70) { const k = Math.min(1, y / (base - 40)); d += ` L${f(x0 + (x1 - x0) * k * k + (r() - 0.5) * 7)} ${f(y)}`; } g += `<path d="${d}" fill="none" stroke="${shade(c, 0.5)}" stroke-width="${f(1.6 + r() * 2)}" stroke-linecap="round" stroke-linejoin="round" opacity="${f(0.35 + r() * 0.3)}"/>`; }
  for (let i = 0; i < 5; i++) { const px = x - w * 0.32 + r() * w * 0.4, py = 40 + r() * (base - 160); g += `<path d="M${f(px)} ${f(py)} q${f(5 + r() * 5)} ${f(30 + r() * 40)} 0 ${f(70 + r() * 60)}" stroke="${mix(c, '#FFE9C8', 0.45)}" stroke-width="${f(3 + r() * 3)}" fill="none" stroke-linecap="round" opacity=".35"/>`; }
  g += `<ellipse cx="${f(x - w * 0.42)}" cy="${f(base - 2)}" rx="${f(w * 0.22)}" ry="7" fill="#6FAE4E" opacity=".85"/><ellipse cx="${f(x + w * 0.5)}" cy="${f(base)}" rx="${f(w * 0.2)}" ry="6" fill="#7DB85A" opacity=".8"/>`;
  return g;
}
// the forest backdrop. near = [[x, width, base, seed]] giant trunks; gap = [x0, x1] stretch of open sky kept clear of leaves
function grove(seed = 5, o = {}) {
  const r = rng(seed * 7 + 1), gy = o.y || 572;
  let g = skyS([[0, '#86C8EC'], [0.5, '#CDEBDB'], [1, '#F4F2C6']]) + (o.sun === false ? '' : sunbeams(o.sun || 520, -40, 6, 820, 55, '#FFF6C8'));
  let far = ''; for (let i = 0; i < 13; i++) { const x = 30 + i * 104 + (r() - 0.5) * 60, w = 20 + r() * 18; far += `<path d="M${f(x - w * 0.4)} -30 L${f(x - w / 2)} ${gy - 20} L${f(x + w / 2)} ${gy - 20} L${f(x + w * 0.4)} -30Z" fill="${mix('#B48A6A', '#CFE3D0', 0.62)}"/>`; }
  g += `<g filter="url(#b2)" opacity=".85">${far}</g>` + forestBand(gy - 46, '#8DBB96', seed + 3, 30, 1.3) + ridge(gy - 28, 22, '#84BC72', seed + 12, { step: 120 });
  let mid = ''; for (let i = 0; i < 7; i++) { const x = 90 + i * 190 + (r() - 0.5) * 110, w = 44 + r() * 30; if ((o.near || []).some(n => Math.abs(n[0] - x) < n[1] * 0.8)) continue; mid += giant(x, w, gy - 4 + r() * 8, seed + i, { soft: true, c: mix(BARK, '#CFE3D0', 0.38) }); }
  g += `<g filter="url(#b1)">${mid}</g>` + meadow(gy, { seed });
  for (let i = 0; i < 9; i++) g += fernF(40 + i * 150 + (r() - 0.5) * 80, gy + 14 + r() * 30, 0.7 + r() * 0.4, seed + i, i % 2 ? '#3F9A5A' : '#4FA860');
  for (const [x, w, base, sd] of (o.near || [])) g += giant(x, w, base || gy + 26, sd || Math.round(x));
  // leaves overhead, with a gap of open sky where asked
  const [g0, g1] = o.gap || [-1, -1], pal = ['#1F5A33', '#2F7A3C', '#4EA052'];
  for (let i = 0; i < 14; i++) { const x = -20 + i * 104 + (r() - 0.5) * 40; if (x > g0 - 60 && x < g1 + 60) continue; g += canopy(x, -6 + r() * 26, 78 + r() * 26, 30 + r() * 16, pal, seed + i * 3, { leaves: 5 }); }
  return g;
}
// a fallen log that reads as a log: ringed cut end, bark lines, a branch stub, moss and a shadow
function log2(x0, x1, y, rr = 30) {
  const c = '#8A5A36', [gf, gd] = lin([[0, mix(c, '#FFE2B8', 0.35)], [0.45, c], [1, shade(c, 0.55)]], 0, 0, 0, 1), e = rr * 0.42, r = rng(Math.round(x0 + x1));
  let g = shadow((x0 + x1) / 2 + 10, y + rr + 3, (x1 - x0) / 2 + 26, 10, 0.3) + gd;
  g += `<g filter="url(#ink)"><path d="M${x0 + 60} ${y - rr + 2} L${x0 + 48} ${y - rr - 30} L${x0 + 64} ${y - rr - 34} L${x0 + 84} ${y - rr + 2}Z" fill="${c}"/><ellipse cx="${x0 + 56}" cy="${y - rr - 32}" rx="8.5" ry="3.6" fill="#E3B77A" transform="rotate(-14 ${x0 + 56} ${y - rr - 32})"/><path d="M${x0} ${y - rr} L${x1} ${y - rr} A${e} ${rr} 0 0 1 ${x1} ${y + rr} L${x0} ${y + rr} A${e} ${rr} 0 0 1 ${x0} ${y - rr}Z" fill="${gf}"/><ellipse cx="${x1}" cy="${y}" rx="${e}" ry="${rr}" fill="#E3B77A"/></g>`;
  g += [0.72, 0.46, 0.2].map(k => `<ellipse cx="${x1}" cy="${y}" rx="${f(e * k)}" ry="${f(rr * k)}" fill="none" stroke="#B5804A" stroke-width="1.6"/>`).join('') + `<path d="M${x1} ${y} l${f(e * 0.8)} ${f(-rr * 0.5)}" stroke="#B5804A" stroke-width="1.4"/>`;
  for (let i = 0; i < 9; i++) { const lx = x0 + 10 + r() * (x1 - x0 - 90), ly = y - rr + 12 + r() * (2 * rr - 20), L = 40 + r() * 70; g += `<path d="M${f(lx)} ${f(ly)} q${f(L / 2)} ${f((r() - 0.5) * 8)} ${f(L)} 0" stroke="${shade(c, 0.5)}" stroke-width="${f(1.4 + r() * 1.6)}" fill="none" stroke-linecap="round" opacity=".6"/>`; }
  g += `<ellipse cx="${f(x0 + (x1 - x0) * 0.58)}" cy="${y + 6}" rx="9" ry="6" fill="${shade(c, 0.5)}" opacity=".7"/><ellipse cx="${f(x0 + (x1 - x0) * 0.58)}" cy="${y + 6}" rx="4" ry="2.6" fill="${shade(c, 0.35)}"/>`;
  g += `<path d="M${x0 + 110} ${y - rr + 1} q40 -9 90 0 q-40 12 -90 0Z" fill="#6FAE4E" opacity=".9"/><path d="M${x1 - 150} ${y - rr + 1} q30 -7 70 0 q-30 10 -70 0Z" fill="#7DB85A" opacity=".9"/>`;
  return g + mushroomM(x0 + 30, y + rr + 2, 0.55) + mushroomM(x0 + 50, y + rr + 4, 0.4, '#E9B44C') + fernF(x1 + 26, y + rr + 4, 0.7, 5);
}
// a ledge on the wall, wide enough to stand on
const ledge = (x0, x1, y) => `<g filter="url(#ink)"><path d="M${x0} ${y} Q${(x0 + x1) / 2} ${y - 9} ${x1} ${y} L${x1 - 10} ${y + 16} Q${(x0 + x1) / 2} ${y + 24} ${x0 + 8} ${y + 14}Z" fill="#D9C7AC"/></g><path d="M${x0 + 8} ${y + 15} Q${(x0 + x1) / 2} ${y + 25} ${x1 - 10} ${y + 17}" stroke="#8C7A66" stroke-width="2.4" fill="none" opacity=".7"/>`;
// the pack, drawn in two layers so riders sit inside it: back and dark inside first, then the riders, then the front
const packBack = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})">${shadow(4, 2, 70, 10, 0.26)}<g filter="url(#ink)"><path d="M-50 -112 Q-54 -168 0 -170 Q54 -168 50 -112Z" fill="#A83218"/><rect x="-7" y="-180" width="14" height="12" rx="5" fill="none" stroke="#5A3A2A" stroke-width="4"/><path d="M-56 -108 Q-60 -124 0 -126 Q60 -124 56 -108 L58 -40 L-58 -40Z" fill="#B8381C"/></g><ellipse cx="0" cy="-108" rx="53" ry="14" fill="#5E1E10"/></g>`;
const packFront = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><g filter="url(#ink)"><rect x="-72" y="-62" width="20" height="50" rx="8" fill="#C7401F"/><rect x="52" y="-62" width="20" height="50" rx="8" fill="#C7401F"/><path d="M-57 -108 Q0 -88 57 -108 Q62 -50 58 -8 Q0 8 -58 -8 Q-62 -50 -57 -108Z" fill="#E4572E"/></g><path d="M-57 -108 Q0 -88 57 -108" stroke="#FFB08A" stroke-width="3.4" fill="none" stroke-linecap="round"/><path d="M-34 -96 L-36 -6 M34 -96 L36 -6" stroke="#8C3F2A" stroke-width="5" fill="none" stroke-linecap="round"/><rect x="-41" y="-66" width="10" height="8" rx="2" fill="#3C3C4A"/><rect x="29" y="-66" width="10" height="8" rx="2" fill="#3C3C4A"/></g>`;
const pocketFront = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><g filter="url(#ink)"><path d="M-26 -44 Q0 -36 26 -44 L28 -8 Q0 0 -28 -8Z" fill="#C7401F"/></g><path d="M-26 -44 Q0 -36 26 -44" stroke="#FFB08A" stroke-width="2.6" fill="none" stroke-linecap="round"/><circle cx="0" cy="-24" r="3.2" fill="#FFD23F"/></g>`;
// the pack's front with someone in its pocket. In the layered drawing the front stacks over every figure, so it gets a
// hole where the pocket rider shows, with the same pack behind it.
// the chalk bag big and open in front of the hand that dips in it, so a painter can't miss it (version 4 only)
const chalkBag = (x, y, s) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-3.6 1 Q-5.6 7 -3 10 Q0 12 3 10 Q5.6 7 3.6 1Z" fill="#2F8FD8"/><path d="M-4 1 Q0 3.2 4 1" fill="none" stroke="#1B5E96" stroke-width="1.5" stroke-linecap="round"/><path d="M-4.2 6 Q0 7.6 4.2 6" fill="none" stroke="#9AD0F5" stroke-width="0.9"/></g>`;
const packOver = (x, y, s = 1) => { const art = packFront(x, y, s); return LAYERED ? art + `<defs><clipPath id="pocket"><path clip-rule="evenodd" d="M-20 -20 H1345 V695 H-20Z M${x - 34 * s} ${y - 84 * s} H${x + 34 * s} V${y - 14 * s} H${x - 34 * s}Z"/></clipPath></defs>` + front(`<g clip-path="url(#pocket)">${art}</g>`) : art; };
const pack = (x, y, s = 1) => packBack(x, y, s) + packFront(x, y, s) + `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-56 -108 Q-58 -150 0 -152 Q58 -150 56 -108 Q0 -84 -56 -108Z" fill="#C7401F"/><rect x="-5" y="-112" width="10" height="22" rx="2" fill="#8C3F2A"/><rect x="-7" y="-96" width="14" height="9" rx="2" fill="#3C3C4A"/></g>` + pocketFront(x, y - 4 * s, s);
// the anchor climbers really build: three bolts in the rock, a sling from each to one master point, a locking carabiner
// there, and the rope running through it. The carabiner is the pulley. (Jim, 2026-12-22)
function anchor(x, y, s = 1) {
  const B = [[-62, -92], [0, -108], [62, -88]], cols = ['#FFD23F', '#3BA7F0', '#FF8A1F'];
  let g = `<g transform="translate(${x} ${y}) scale(${s})"><g filter="url(#ink)">`;
  B.forEach(([bx, by], i) => { g += `<path d="M${bx} ${by + 8} L0 0" stroke="${cols[i]}" stroke-width="6" stroke-linecap="round"/>`; });
  B.forEach(([bx, by]) => { g += `<path d="M${bx - 9} ${by - 9} L${bx + 9} ${by - 9} L${bx + 6} ${by + 12} Q${bx} ${by + 17} ${bx - 6} ${by + 12}Z" fill="#C9CCD6"/><circle cx="${bx}" cy="${by - 3}" r="4.6" fill="#7B7B86"/><circle cx="${bx}" cy="${by + 8}" r="3" fill="#5A5A66"/>`; });
  g += `<circle cx="0" cy="0" r="7.5" fill="#F4F1E8"/></g>`;
  // the locking carabiner at the master point
  g += `<g filter="url(#ink)"><path d="M-9 6 Q-12 34 0 38 Q14 36 11 10 Q10 2 0 2 Q-8 2 -9 6Z" fill="none" stroke="#9AA0AE" stroke-width="5.5" stroke-linejoin="round"/><rect x="7.5" y="10" width="7" height="17" rx="2.5" fill="#FF8A1F"/></g></g>`;
  return g;
}
// where the rope runs through the carabiner of anchor(x, y, s)
const thru = (x, y, s = 1) => [x, y + 33 * s];
// real bacteria shapes: rods, chains and bunches of round ones, spirals, some with tail threads. No faces.
function germs(seed = 3) {
  const r = rng(seed), rod = (x, y, a, L, c) => `<g transform="translate(${x} ${y}) rotate(${a})"><path d="M${-L / 2} 12 q-14 18 -30 6 q-12 -8 -24 4" stroke="${shade(c, 0.6)}" stroke-width="1.6" fill="none" opacity=".7"/><rect x="${-L / 2}" y="-9" width="${L}" height="18" rx="9" fill="${c}" opacity=".82" stroke="${shade(c, 0.62)}" stroke-width="2.4"/><ellipse cx="${-L * 0.18}" cy="-1" rx="5" ry="3" fill="${shade(c, 0.7)}" opacity=".6"/><circle cx="${L * 0.2}" cy="2" r="2.2" fill="${shade(c, 0.7)}" opacity=".6"/><path d="M${-L / 2 + 8} -5 l${L - 20} 0" stroke="#fff" stroke-width="2" stroke-linecap="round" opacity=".5"/></g>`;
  const cocci = (x, y, n, a, c, bunch) => { let g = ''; for (let i = 0; i < n; i++) { const cx = bunch ? x + ((i % 3) - 1) * 13 + (Math.floor(i / 3) % 2) * 6 : x + Math.cos(a) * i * 15 + Math.sin(i * 1.7) * 3, cy = bunch ? y + Math.floor(i / 3) * 12 : y + Math.sin(a) * i * 15 + Math.cos(i * 1.3) * 3; g += `<circle cx="${f(cx)}" cy="${f(cy)}" r="8" fill="${c}" opacity=".85" stroke="${shade(c, 0.62)}" stroke-width="2.2"/><circle cx="${f(cx - 2.5)}" cy="${f(cy - 2.5)}" r="2.2" fill="#fff" opacity=".55"/>`; } return g; };
  const spiral = (x, y, a, c) => `<g transform="translate(${x} ${y}) rotate(${a})"><path d="M-34 0 q8 -14 17 0 t17 0 t17 0 t17 0" stroke="${shade(c, 0.62)}" stroke-width="9" fill="none" stroke-linecap="round"/><path d="M-34 0 q8 -14 17 0 t17 0 t17 0 t17 0" stroke="${c}" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M34 0 q10 -8 18 2" stroke="${shade(c, 0.6)}" stroke-width="1.4" fill="none"/></g>`;
  return rod(-92, -40, -24, 46, '#7CC8A0') + rod(-58, 70, 32, 40, '#8FD06A') + rod(-118, 34, 70, 36, '#7CC8F0') + cocci(-30, -86, 5, 0.3, '#B78CFF') + cocci(-104, -92, 6, 0, '#FFD23F', true) + spiral(-50, 14, -12, '#FF9F6A') + spiral(-96, 104, 20, '#F58FB0') + cocci(-6, 108, 4, -0.5, '#9FD8E8');
}

exports.bg = [[420, 572], [520, 570], [300, 574]];
exports.fg = [[560, 648], [430, 652], [300, 646]];
exports.fgAt = { 5: [[560, 640], [420, 650], [250, 640]], 9: [[520, 650], [600, 655], [450, 640]], 11: [[560, 650], [450, 655], [300, 648]] };
exports.eggs = {
  // callbacks to other books: far off on the forest floor, small and hazy
  nod: { 2: [130, 588, 0.75], 5: [380, 572, 0.7], 6: [560, 588, 0.75], 7: [700, 574, 0.7], 11: [470, 584, 0.8] },
  on: { easy: 2, hard: 8, hat: 7, door: 1, snail: 4, mitten: 5, moon: 8, acorn: 9 }, noNumber: true,
  // 'true' = drawn bare, on a surface the scene itself draws
  at: { easy: [1226, 634], door: [770, 596, true], hat: [1196, 656], snail: [1236, 468, true], mitten: [170, 604], acorn: [392, 652] },
  moon: [150, 92],
  // the ladybug, hand-placed on something real: [x, y, turn]
  bug: { 1: [330, 612, 12], 2: [786, 296, -8], 3: [846, 566, -38], 4: [150, 371, 6], 6: [748, 566, -30], 7: [140, 417, 8], 8: [1100, 551, -6], 10: [236, 549, 10], 12: [1040, 612, -10] },
  hardArt: () => `<g transform="translate(450 250) scale(1.3)" opacity=".95" filter="url(#b1)"><ellipse cx="0" cy="0" rx="46" ry="15" fill="#fff"/><circle cx="44" cy="-10" r="15" fill="#fff"/><circle cx="52" cy="-22" r="4.5" fill="#fff"/><circle cx="38" cy="-23" r="4.5" fill="#fff"/><path d="M-44 2 q-30 4 -44 -12 q20 2 44 -2Z" fill="#fff"/><ellipse cx="-16" cy="13" rx="8" ry="5" fill="#fff"/><ellipse cx="18" cy="13" rx="8" ry="5" fill="#fff"/></g>`,
};
// Version 4 moves the psy-ents in from the page's edge, off each other and out from under the number badge. The rope
// goes in front so the scaffold does not mirror it past the page.
exports.paintEggs = false; // accepted with its hidden things laid on top
exports.cover = () => { const low = LAYERED ? 28 : 0; /* clear of version 4's two-line title */ const line = QD([[470, 470], [480, 380 + low]]) + rope(`${LAYERED ? 'M310 518' : 'M300 560'} L470 482 L480 ${392 + low} L500 ${330 + low}`); return grove(5, { near: [[40, 150, 600, 3]], gap: [380, 700] }) + crag(360, { seed: 7 }) + (LAYERED ? '' : line) + P(BEN, 290, 560, 'belay', { s: 1.9, look: [2, -2] }) + P(KATE, 500, 330 + low, 'climb', { s: 2.1, noShadow: true })
  + E('twig', LAYERED ? 72 : 62, 652, 1.35, { look: [3, -3] }) + E('fern', LAYERED ? 187 : 176, 656, 1.35, { look: [3, -3] }) + E('pip', LAYERED ? 452 : 590, 656, 1.3, { flip: true, look: [3, -3] }) + front(ledge(530, 600, 262) + kite(566, 238 + low, 1.1, 20) + (LAYERED ? line : '')); };
exports.back = () => grove(9, { near: [[600, 150, 596, 4]], gap: [200, 480] }) + log2(90, 470, 622, 28) + E('willow', 150, 598, 1.35, { eyes: 'happy' }) + E('twig', 262, 598, 1.4, {}) + E('fern', 372, 598, 1.4, { mouth: 'grin' }) + E('pip', 540, 650, 1.35, { armL: [-36, -50], mouth: 'grin' });
exports.spreads = [
  // 1 opening: a forest of giant trees, the rock wall rising among them; the ents sit on a fallen log in front
  () => grove(5, { near: [[70, 200, 604, 1], [770, 160, 592, 2]], gap: [380, 660], sun: 520 }) + crag(1010, { seed: 7 }) + kite(560, 300, 1.3, -28) + lines(520, 270, 3, 26, 200, 34) + `<path d="M572 350 q80 110 262 210" stroke="#fff" stroke-width="1.6" fill="none" opacity=".8"/>`
    + P(BEN, 960, 590, 'stand', { s: 1.25, look: [-2, -2] }) + P(KATE, 880, 600, 'pointUp', { s: 1.35, flip: true, mouth: 'o', hat: null })
    + log2(110, 520, 632, 30) + E('willow', 175, 606, 1.5, { look: [4, -4] }) + E('twig', 300, 606, 1.55, { look: [4, -4], armR: [40, -56] }) + E('fern', 428, 606, 1.55, { look: [4, -4], mouth: 'o' }) + E('pip', 592, 654, 1.35, { look: [3, -4], rot: 6, mouth: 'grin' }),
  // 2 granite: at the foot of the wall; Miss Willow peeks through time; Twig and Fern ride in Ben's pack
  () => grove(5, { near: [[60, 180, 600, 1]], gap: [300, 700] }) + crag(700, { seed: 7, holds: [[900, 150, 34], [786, 304, 22]] }) + kite(900, 116, 1.0, 25)
    + win(245, 425, 330, 220, `<rect x="-210" y="-140" width="420" height="280" fill="#5A2E22"/><path d="M-210 -60 q100 -30 210 0 t210 0 l0 200 l-420 0Z" fill="#8C3A1F"/><path d="M-210 10 q110 -40 210 0 t210 -10 l0 150 l-420 0Z" fill="#E4572E"/><path d="M-210 60 q100 -30 210 0 t210 0 l0 80 l-420 0Z" fill="#FFB52E"/><path d="M-130 84 q60 -20 120 0 t140 0" stroke="#FFF0A0" stroke-width="10" fill="none" stroke-linecap="round"/>` + [[-120, -84], [20, -92], [120, -76]].map(([x, y]) => `<path d="M${x} ${y} l14 -8 l12 10 l-6 12 l-16 0Z" fill="#B8AFA4" opacity=".8"/>`).join(''))
    + E('willow', 580, 646, 1.6, { look: [-3, -3], armL: [-46, -58] }) + link(512, 530, 418, 452, { lift: 46 })
    + packBack(850, 668, 1.3) + E('twig', 850, 548, 1.0, { noShadow: true, look: [3, -4], armR: [30, -40] }) + packOver(850, 668, 1.3) + E('fern', 850, 640, 0.6, { noShadow: true, look: [3, -4] }) + front(pocketFront(850, 664, 1.3))
    + rope('M960 664 q-18 12 -34 0 q-12 -10 -26 2') + P(BEN, 1010, 560, 'belay', { s: 2.25, look: [2, -2] }) + P(KATE, 1140, 588, 'hold', { s: 2.3, look: [1, -4], mouth: 'grin' })
    + boulder(1226, 660, 56, 26, 4, '#B8AFA4')
    + zoom(1222, 330, 74, `<rect x="-90" y="-90" width="180" height="180" fill="#D9CFC6"/>` + Array.from({ length: 46 }, (_, i) => { const r = rng(i + 3), x = (r() - 0.5) * 170, y = (r() - 0.5) * 170; return `<circle cx="${f(x)}" cy="${f(y)}" r="${f(4 + r() * 7)}" fill="${['#3A3A40', '#F2A0A8', '#FFFFFF', '#8C8C96'][i % 4]}"/>`; }).join(''), { from: [1250, 500] }),
  // 3 gravity: wall on the left with Kate; on the right an acorn drops from an oak onto Pip
  () => grove(8, { near: [[1010, 170, 590, 6]], gap: [520, 700], sun: 700 }) + flipX(crag(900, { seed: 7 })) + QD([[330, 520], [322, 400]]) + rope('M300 660 L330 532 L322 412 L300 300')
    + P(KATE, 290, 300, 'climb', { s: 3.0, noShadow: true, look: [2, 3] }) + arrow(480, 200, 480, 420, '#3BA7F0', 18)
    + tree(1240, 610, 1.25, undefined, 3)
    + boulder(900, 606, 92, 48, 4, '#B8AFA4') + E('willow', 900, 566, 1.6, { look: [3, 0], armR: [44, -40] }) + E('twig', 745, 646, 1.5, { look: [3, -2] }) + E('fern', 572, 650, 1.5, { look: [3, -2] })
    + E('pip', 1120, 652, 1.7, { eyes: 'closed', mouth: 'o' }) + front(K.acorn(1120, 492, 1.6, 20) + lines(1120, 462, 3, 16, -90, 60, '#fff')),
  // 4 friction: close on Kate climbing, Twig on her shoelace; the snail and the ladybug each on a hold
  () => crag(-60, { seed: 11, bot: 720, holds: [[1236, 476, 44], [150, 378, 26]] }) + P(KATE, 620, 250, 'climb', { s: 5.2, noShadow: true, look: [-2, 2] })
    + E('twig', 706, 458, 1.5, { noShadow: true, eyes: 'happy', armL: [-36, -30], rot: -12 }) + waves(640, 60, 700, 380, 6)
    + zoom(1090, 230, 118, `<rect x="-130" y="-130" width="260" height="260" fill="#CDB79C"/><path d="M-120 40 l28 -20 l24 18 l28 -22 l26 20 l28 -18 l28 20 l28 -16" fill="none" stroke="#8C7A66" stroke-width="9"/><path d="M-60 24 Q-68 -44 -8 -44 Q32 -44 68 -8 Q92 4 88 24Z" fill="#F2C230"/><path d="M-60 26 L88 26" stroke="#fff" stroke-width="12"/>` + arrow(-90, 80, -20, 80, '#FF8A1F', 10) + arrow(90, 80, 20, 80, '#FF8A1F', 10), { from: [770, 478], spot: 16 }),
  // 5 perspiration: Kate dips a damp hand in the chalk bag on her harness; Fern on a ledge, dusted white
  () => grove(5, { near: [[110, 170, 600, 2]], gap: [330, 600], sun: 420 }) + crag(640, { seed: 9 })
    + P(LAYERED ? { ...KATE, chalk: false } : KATE, 1010, 410, 'climb', { s: 4.4, noShadow: true, hands: [LAYERED ? [-15, -1] : [-11, 3], [22, -52]], look: [-2, 2] }) + (LAYERED ? front(chalkBag(938, 412, 6)) : '')
    + front(K.drop(958, 238, 0.42) + K.drop(1052, 226, 0.36) + K.drop(1030, 262, 0.3))
    + front(`<g fill="#fff" opacity=".8" filter="url(#b2)"><circle cx="952" cy="402" r="15"/><circle cx="934" cy="388" r="10"/><circle cx="968" cy="386" r="8"/>${LAYERED ? '<circle cx="918" cy="404" r="8"/><circle cx="910" cy="384" r="6"/><circle cx="926" cy="368" r="5"/>' : '<circle cx="940" cy="420" r="7"/>'}</g>`)
    + ledge(736, 862, 520) + E('fern', 800, 520, 1.35, { noShadow: true, eyes: 'happy', look: [3, -2] }) + front(`<g fill="#fff" opacity=".85" filter="url(#b1)"><circle cx="780" cy="398" r="7"/><circle cx="812" cy="388" r="9"/><circle cx="832" cy="412" r="6"/><circle cx="764" cy="424" r="5"/><circle cx="800" cy="470" r="5"/></g>`),
  // 6 bacteria: Kate, normal size, holds up her bandaged thumb; a lens shows the skin and the bacteria up close
  () => grove(5, { near: [[640, 150, 590, 4]], gap: [700, 900], sun: 760 }) + crag(1000, { seed: 7 })
    + boulder(800, 628, 120, 62, 6, '#B8AFA4') + figure('kate', P(KATE, 800, 560, 'sit', { s: 2.5, hat: null, hands: [[-30, -34], [10, 4]], look: [-3, -2], mouth: 'smile' })
    + `<g transform="translate(724 472) rotate(-18)" filter="url(#ink)"><rect x="-9" y="-7" width="18" height="12" rx="3" fill="#FF8FC0"/><rect x="-3" y="-7" width="6" height="12" fill="#FFD6E6"/></g>`)
    + E('pip', 936, 650, 1.3, { look: [-3, -3], armL: [-40, -30] })
    + zoom(340, 452, 150, `<rect x="-160" y="-160" width="320" height="320" fill="#C98A5E"/>` + Array.from({ length: 9 }, (_, i) => `<path d="M-170 ${-140 + i * 38} q90 ${-34 + i * 5} 180 -4 t170 6" fill="none" stroke="#A86B42" stroke-width="5" stroke-linecap="round" opacity=".55"/>`).join('')
      + `<g filter="url(#ink)"><path d="M52 -170 L170 -170 L170 170 L40 170 Q58 0 52 -170Z" fill="#FF8FC0"/></g><path d="M92 -170 L170 -170 L170 170 L86 170 Q98 0 92 -170Z" fill="#FFD6E6"/>` + Array.from({ length: 18 }, (_, i) => `<circle cx="${112 + (i % 3) * 20}" cy="${-140 + Math.floor(i / 3) * 52}" r="3" fill="#F5A8C8"/>`).join('') + germs(3), { from: [724, 470], spot: 14 }),
  // 7 anchor: three bolts, three slings, one master point; Kate clips her rope through its carabiner
  () => grove(8, { near: [[930, 170, 592, 3]], gap: [560, 760], sun: 640 }) + flipX(crag(820, { seed: 7, holds: [[1325 - 214, 150, 40], [1325 - 140, 424, 22]] })) + qd(452, 430)
    + rope(`M610 572 L452 444 L${thru(392, 150, 1.1)[0]} ${thru(392, 150, 1.1)[1]} L318 352`) + anchor(392, 150, 1.1)
    + P(KATE, 290, 372, 'climb', { s: 3.0, noShadow: true, hands: [[-24, -44], [33, -60]], look: [3, -3] })
    + E('twig', 214, 146, 1.05, { noShadow: true, look: [3, 2], mouth: 'grin' })
    + P(BEN, 620, 606, 'belay', { s: 1.3, flip: true, look: [-2, -3] }) + E('fern', 780, 652, 1.4, { look: [-4, -4] }) + E('pip', 920, 656, 1.3, { look: [-4, -4] }) + E('willow', 1060, 652, 1.45, { look: [-4, -4], eyes: 'happy' }),
  // 8 energy: high above the treetops; Pip rides her shoe; the moon is in the sky
  () => skyS() + sunS(640, 84, 26) + cloudC(560, 470, 1.1, 4) + ridge(600, 60, '#A9C6DE', 4, { step: 140, blur: 'b2' })
    + [[60, 500, 1.5], [200, 560, 1.3], [330, 520, 1.6], [470, 590, 1.2], [590, 540, 1.4], [700, 600, 1.3]].map(([x, y, s], i) => `<g filter="url(#inkg)"><path d="M${x} ${y} l${-46 * s} ${90 * s} l${22 * s} ${-6 * s} l${-34 * s} ${80 * s} l${26 * s} ${-6 * s} l${-30 * s} ${90 * s} l${124 * s} 0 l${-30 * s} ${-90 * s} l${26 * s} ${6 * s} l${-34 * s} ${-80 * s} l${22 * s} ${6 * s}Z" fill="${['#2F7A3C', '#3A8A48', '#276B36'][i % 3]}"/></g>`).join('')
    + crag(760, { seed: 7, bot: 720, holds: [[1100, 558, 24]] }) + QD([[900, 560], [905, 440]]) + rope('M880 700 L900 572 L905 452 L930 300')
    + P(KATE, 950, 290, 'climb2', { s: 2.9, noShadow: true }) + E('pip', 1012, 370, 0.7, { noShadow: true, mouth: 'grin', armR: [30, -44] })
    + card(1226, 310, 96, 372, `<g filter="url(#ink)"><rect x="-26" y="-160" width="52" height="320" rx="12" fill="#fff" stroke="#3A2A22" stroke-width="4"/><rect x="-10" y="-174" width="20" height="16" rx="4" fill="#3A2A22"/>${[0, 1, 2, 3].map(i => `<rect x="-18" y="${86 - i * 76}" width="36" height="66" rx="7" fill="${['#FFD23F', '#FFB52E', '#FF8A1F', '#E4572E'][i]}"/>`).join('')}</g>`) + arrow(1160, 470, 1160, 170, '#FF8A1F', 12),
  // 9 momentum: Kate comes off; Twig and Fern gasp from a ledge, the others from the ground
  () => grove(5, { near: [[260, 190, 604, 2]], gap: [440, 620], sun: false }) + crag(620, { seed: 7 }) + QD([[820, 520], [828, 420], [818, 320]]) + rope('M736 556 L820 532 L828 432 L818 332 Q830 400 900 330')
    + P(BEN, 716, 592, 'belay', { s: 1.9, look: [2, -3] })
    + P(KATE, 930, 320, 'cheer', { s: 3.0, noShadow: true, mouth: 'o', eyes: 'wide', rot: -14 }) + front(lines(930, 150, 4, 34, -90, 60, '#fff', 5))
    + ledge(1070, 1290, 336) + E('twig', 1126, 336, 1.15, { ...WOW, noShadow: true }) + E('fern', 1234, 336, 1.15, { ...WOW, noShadow: true, armL: [-36, -56], armR: [36, -56] })
    + E('pip', 1040, 656, 1.4, WOW) + E('willow', 1196, 656, 1.4, { eyes: 'wide', mouth: 'o' }),
  // 10 tension: the rope holds Kate; Fern, on a ledge, catches her with a thought she does not need
  () => grove(8, { near: [[1040, 170, 592, 5]], gap: [560, 760], sun: 660 }) + flipX(crag(780, { seed: 7 })) + QD([[420, 250]]) + ledge(70, 262, 556)
    + glow(330, 396, 140, 176) + (LAYERED ? P(KATE, 330, 400, 'stand', { s: 3.0, noShadow: true, hands: [[9, -14], [17, -27]], mouth: 'smile' }) + front(rope('M562 560 L420 262 L334 402')) : rope('M562 560 L420 262 L330 370') + P(KATE, 330, 400, 'stand', { s: 3.0, noShadow: true, hands: [[-6, -40], [6, -44]], mouth: 'smile' }))
    + E('fern', 150, 556, 1.6, { noShadow: true, armL: [-42, -56], armR: [42, -56], eyes: 'closed' }) + link(204, 452, 252, 330, { lift: 0, bend: -30 })
    + P(BEN, 572, 590, 'belay', { s: 1.9, flip: true, look: [-2, -3] }) + E('willow', 840, 656, 1.25, { eyes: 'happy', flip: true }) + arrow(484, 336, 446, 276, '#FF8A1F', 9) + arrow(480, 384, 530, 478, '#FF8A1F', 9),
  // 11 pulley: Ben feeds the rope up through the anchor's carabiner and Kate rides down with the kite
  () => grove(5, { near: [[170, 190, 604, 3]], gap: [470, 680], sun: 560 }) + crag(690, { seed: 7 })
    + rope(`M812 520 L${thru(1000, 150, 1.1)[0] - 4} ${thru(1000, 150, 1.1)[1]} ${LAYERED ? '' : `L${thru(1000, 150, 1.1)[0] + 5} 330`}`) + anchor(1000, 150, 1.1)
    + E('pip', 916, 372, 0.62, { noShadow: true, mouth: 'grin', armR: [20, -44], rot: 20 })
    + (LAYERED ? P(KATE, 1090, 392, 'stand', { s: 2.8, noShadow: true, hands: [[-18, -20], [22, -18]], mouth: 'grin' }) + front(rope(`M${thru(1000, 150, 1.1)[0]} ${thru(1000, 150, 1.1)[1]} L1088 394`) + kite(1190, 350, 1.5, 20)) : P(KATE, 1006, 372, 'stand', { s: 2.8, noShadow: true, hands: [[-6, -42], [22, -18]], mouth: 'grin' }) + front(kite(1106, 330, 1.5, 20)))
    + P(BEN, 790, 566, 'belay', { s: 2.1, look: [2, -3] }) + arrow(LAYERED ? 1276 : 1190, 250, LAYERED ? 1276 : 1190, 400, '#3BA7F0', 12) + E('twig', 1190, 655, 1.5, { flip: true, look: [-2, -4] }),
  // 12 ending: packing up; the ents walk home along the log
  () => grove(9, { near: [[700, 140, 588, 4], [1300, 180, 600, 7]], gap: [640, 1000], sun: 820 }) + flipX(crag(1130, { seed: 7 }))
    + kite(742, 330, 1.2, 15) + `<path d="M734 368 Q660 470 566 546" stroke="#fff" stroke-width="1.6" fill="none"/>` + P(BEN, 290, 616, 'crouch', { s: 1.6, hat: null, eyes: 'happy' }) + front(pack(410, 662, 0.75)) + P(KATE, 552, 602, 'wave', { s: 1.7, hat: null, hands: [[-12, 4], [14, -34]], mouth: 'grin' })
    + log2(830, 1250, 632, 30) + E('willow', 880, 606, 1.25, { flip: true }) + E('twig', 990, 606, 1.3, { flip: true, eyes: 'happy' }) + E('fern', 1100, 606, 1.3, { flip: true }) + E('pip', 1206, 606, 1.2, { armL: [-36, -50], mouth: 'grin' }),
];
