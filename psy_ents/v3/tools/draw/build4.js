// Builds version 3 books. Usage: node build4.js <outDir> <book numbers...>   (env ONLY=art skips the PDFs, ONLY=svg writes layered SVGs for version 4, SPREADS=2,5 limits which spreads are redrawn)
const fs = require('fs'), path = require('path'), { execFileSync } = require('child_process');
const K = require('./sc.js'), LY = require('./layers.js');
const { f, rng, E, P, otter, paint, shadow, tree, pineT, bushB, meadow, skyS, sunS, cloudC, ridge, forestBand, frame, leafP } = K;
const MS = process.env.MS || path.join(__dirname, '../../manuscripts/books.json');
const books = JSON.parse(fs.readFileSync(MS, 'utf8'));
const WT = require(process.env.WORDS || '../words/words-source.js');
const [outRoot, ...nums] = process.argv.slice(2);
const SW = 1325, H = 675, INK = '#3A2A22', SCI = K.SCI, PSY = '#7A3FE0';
const fontDir = path.join(__dirname, 'node_modules/@fontsource/fredoka/files');
const face = (w) => `@font-face{font-family:Fredoka;font-weight:${w};src:url(data:font/woff2;base64,${fs.readFileSync(path.join(fontDir, `fredoka-latin-${w}-normal.woff2`)).toString('base64')}) format('woff2');}`;
const fontCss = face(500) + face(700);
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
const rich = (s) => esc(s).replace(/\*([^*]+)\*/g, `<tspan fill="${SCI}" font-weight="700">$1</tspan>`).replace(/~([^~]+)~/g, `<tspan fill="${PSY}" font-weight="700">$1</tspan>`);
const KEY = (x, y, fz) => `<text x="${x}" y="${y}" font-family="Fredoka" font-size="${fz}" text-anchor="middle" fill="#7A6A5E"><tspan fill="${SCI}" font-weight="700">Orange words</tspan> are real science. <tspan fill="${PSY}" font-weight="700">Purple words</tspan> are just for fun.</text>`;
// the proper word for each pretend power, shown on the Meet page: "has telekinesis (can move things with a thought)"
const POWER_NAME = { 'can hear thoughts': 'telepathy', 'can move things with a thought': 'telekinesis', 'can shrink': 'size-shifting', 'can see through things': 'x-ray vision', 'can talk to animals': 'animal speech', 'can feel what others feel': 'empathy', 'can fly': 'levitation', 'can slow down time': 'chronokinesis', 'can peek through time': 'clairvoyance', 'can glow': 'luminescence', 'can make a safe bubble': 'a force field' };
const bare = (l) => l.replace(/[*~]/g, '');
const T = (x, y, s, size, o = {}) => `<text x="${x}" y="${y}" font-family="Fredoka" font-weight="${o.w || 500}" font-size="${size}" fill="${o.fill || INK}" text-anchor="${o.anchor || 'middle'}"${o.stroke ? ` stroke="#FFFDF4" stroke-width="${o.stroke}" stroke-linejoin="round" paint-order="stroke"` : ''}>${o.raw ? s : rich(s)}</text>`;
const magnifier = (x, y, s = 1, c = SCI) => `<g transform="translate(${x} ${y}) scale(${s})"><circle r="8" fill="#fff" stroke="${c}" stroke-width="3.5"/><line x1="6" y1="6" x2="13" y2="13" stroke="${c}" stroke-width="4.5" stroke-linecap="round"/></g>`;
// where the verse sits: parsed from the manuscript's "words:" note
function panelRect(place, n, word) {
  const p = (place || 'top left').toLowerCase(), lh = 33;
  const wide = /across|both pages/.test(p), center = /loop/.test(p);
  const rows = wide ? Math.ceil(n / 2) : n, h = rows * lh + 34, badge = word ? 26 : 0;
  const w = wide ? 1175 : 575, x0 = wide ? 75 : center ? 375 : /right/.test(p) ? 705 : 45;
  const top = /top/.test(p) ? 36 : /lower|bottom/.test(p) ? 675 - 34 - h - badge : (675 - h - badge) / 2;
  return { x0, top, w, h, wide, rows, badge };
}
function versePanel(lines, word, place) {
  const R = panelRect(place, lines.length, word), { x0, top, w, h, wide, rows } = R, lh = 33;
  const colW = wide ? w / 2 : w, maxc = Math.max(...lines.map(l => bare(l).length));
  const fz = Math.min(25, (colW - 40) / (maxc * 0.5));
  let t = `<rect x="${x0}" y="${top}" width="${w}" height="${h}" rx="24" fill="#FFF8E7" opacity=".93"/>`;
  lines.forEach((l, i) => { const col = wide ? Math.floor(i / rows) : 0, row = wide ? i % rows : i; t += T(x0 + colW / 2 + col * colW, top + 20 + fz * 0.82 + row * lh, l, fz); });
  const power = false, cx = x0 + w / 2, bw = word ? word.length * 12.5 + 62 : 0, pw = power ? 150 : 0, gap = word && power ? 14 : 0, start = cx - (bw + pw + gap) / 2;
  if (word) t += `<rect x="${start}" y="${top + h - 14}" width="${bw}" height="34" rx="17" fill="#fff" stroke="${SCI}" stroke-width="3"/>` + magnifier(start + 22, top + h + 1) + T(start + bw / 2 + 12, top + h + 10, word, 21, { w: 700, fill: SCI });
  if (power) { const px = start + bw + gap; t += `<rect x="${px}" y="${top + h - 14}" width="${pw}" height="34" rx="17" fill="${PSY}"/>` + T(px + pw / 2, top + h + 9, '✦ just for fun', 19, { w: 700, fill: '#fff', raw: true }); }
  return t;
}
const topicsOf = (b) => b.spreads.map(s => s.word).filter(Boolean), powersOf = (b) => [...b.cast.matchAll(/\(([^)]+)\)/g)].map(m => m[1]);
const ownerBook = (w) => WT.S[WT.owner[w]][2];
const kidsOf = (b) => b.cast.replace(', with ', ', ').split(', ').map(s => s.split(' (')[0].replace(/^(Miss|Mr) /, '').toLowerCase());
function realPretend(b) {
  const topics = topicsOf(b), powers = powersOf(b), x0 = 705, w = 575;
  let t = `<rect x="${x0}" y="36" width="${w}" height="372" rx="24" fill="#FFF8E7" opacity=".95"/>` + T(x0 + w / 2, 80, 'Real or pretend?', 32, { w: 700 });
  t += magnifier(x0 + 44, 118, 1.1) + T(x0 + 66, 126, 'Real science', 23, { w: 700, fill: SCI, anchor: 'start' });
  topics.forEach((tp, i) => { t += T(x0 + 40 + (i % 2) * 172, 158 + Math.floor(i / 2) * 29, tp, 19, { anchor: 'start' }); });
  t += `<line x1="${x0 + 368}" y1="104" x2="${x0 + 368}" y2="388" stroke="#E8DCC0" stroke-width="3"/>`;
  t += K.sparkle(x0 + 396, 118, 1, PSY) + T(x0 + 414, 126, 'Just pretend', 23, { w: 700, fill: PSY, anchor: 'start' });
  powers.forEach((p, i) => { t += T(x0 + 388, 158 + i * 29, p, 19, { anchor: 'start' }); });
  return t + T(x0 + 186, 386, 'The science is real. The powers are just for fun.', 15.5, { fill: '#7A6A5E' });
}
function coverText(b) {
  const m = b.title.match(/^(The Psy-Ents) (.*)$/), l2 = m[2], size2 = Math.min(64, 560 / (l2.length * 0.56));
  return T(337.5, 112, m[1], 78, { w: 700, fill: PSY, stroke: 12 }) + T(337.5, 112 + size2 + 14, l2, size2, { w: 700, fill: '#FF6B4A', stroke: 12 }) + T(337.5, 112 + size2 + 56, 'by Jim Hill', 25, { w: 700, stroke: 7 })
    + `<circle cx="596" cy="604" r="38" fill="${SCI}"/>` + T(596, 600, String(b.n), 34, { w: 700, fill: '#fff' }) + T(596, 620, 'of ' + books.length, 13, { w: 700, fill: '#fff' });
}
const backArt = (b) => skyS() + cloudC(180, 110, 0.9, b.n) + cloudC(470, 170, 0.7, b.n + 3) + ridge(500, 70, '#8FB9B0', b.n, { step: 110, blur: 'b1' }) + ridge(535, 26, '#7DBE6A', b.n + 4, { step: 120 }) + meadow(566, { seed: b.n + 20 }) + kidsOf(b).map((k, i, a) => E(k, 337 - (a.length - 1) * 62 + i * 124, 628 + (i % 2) * 8, 1.3, { mouth: i % 2 ? 'smile' : 'grin', ...(i === 0 ? { armL: [-40, -52] } : {}) })).join('');
function backText(b) {
  const topics = topicsOf(b);
  let t = `<rect x="50" y="56" width="575" height="338" rx="24" fill="#FFF8E7" opacity=".95"/>` + T(337.5, 100, 'A Psy-Ents science adventure', 27, { w: 700, fill: '#FF6B4A' }) + T(337.5, 136, 'Ten real science words to spot, say and wonder about:', 19);
  topics.forEach((tp, i) => { t += magnifier(96 + (i % 2) * 270, 172 + Math.floor(i / 2) * 31, 0.8) + T(114 + (i % 2) * 270, 179 + Math.floor(i / 2) * 31, tp, 20.5, { w: 700, fill: SCI, anchor: 'start' }); });
  return t + KEY(337.5, 346, 17) + T(337.5, 376, 'Look closely. Small things hide on every page.', 19, { w: 700, fill: PSY });
}
// ---------- hidden things ----------
const kid = { skin: '#E8B98A', hair: '#3A2418', shirt: '#E4572E', pants: '#3B6FD6', noShadow: true };
const NODS = {
  1: () => `<path d="M-30 0 L-22 -70 L4 -84 L26 -60 L32 0Z" fill="#BFAE98" filter="url(#ink)"/>` + P({ ...kid, hat: 'helmet' }, 2, -46, 'climb', { s: 0.42 }),
  2: () => `<ellipse cx="0" cy="-4" rx="30" ry="7" fill="#7CC8F0"/>` + P({ ...kid, shirt: '#FFD23F' }, 0, -12, 'up', { s: 0.5 }) + `<ellipse cx="0" cy="-10" rx="15" ry="6" fill="none" stroke="#FF6B4A" stroke-width="5"/>`,
  3: () => `<g filter="url(#ink)"><path d="M-34 0 L-8 -40 L18 0Z" fill="#FF8A3D"/><path d="M-8 -40 L-8 0" stroke="#C7601F" stroke-width="2"/><path d="M26 0 l8 -26 l8 26 M34 -26 l14 -12" stroke="#5A5A66" stroke-width="3" fill="none"/></g>`,
  4: () => `<g filter="url(#ink)"><path d="M-30 0 l0 -20 l22 0 l0 20Z M-8 -14 l12 -8 M-30 -12 q-10 0 -8 10" fill="#3BA7F0" stroke="#3BA7F0" stroke-width="3"/><path d="M20 0 L20 -44" stroke="#3F8A45" stroke-width="3"/>${[0, 45, 90, 135, 180, 225, 270, 315].map(a => `<ellipse cx="${f(20 + Math.cos(a / 57.3) * 9)}" cy="${f(-48 + Math.sin(a / 57.3) * 9)}" rx="5" ry="3.4" fill="#FFD23F" transform="rotate(${a} ${f(20 + Math.cos(a / 57.3) * 9)} ${f(-48 + Math.sin(a / 57.3) * 9)})"/>`).join('')}<circle cx="20" cy="-48" r="6" fill="#7A4A2A"/></g>`,
  5: () => `<g filter="url(#ink)"><path d="M0 0 L0 -50 M-16 -38 L16 -38 M0 -50 l0 -8" stroke="#5A5A66" stroke-width="3"/><path d="M-18 -58 l14 -7 l0 14Z M6 -62 l14 4 l-14 4Z" fill="#E0362C"/></g><g fill="#8A94A8"><circle cx="-4" cy="-84" r="9"/><circle cx="8" cy="-86" r="11"/><circle cx="20" cy="-82" r="8"/></g><path d="M0 -72 l-2 6 M10 -72 l-2 6 M20 -72 l-2 6" stroke="#5BB8F0" stroke-width="2"/>`,
  6: () => `<g transform="scale(0.5)" filter="url(#ink)">${K.bike(0, -30, 1, '#E4572E')}</g>`,
  7: () => `<rect x="-5" y="-46" width="10" height="46" fill="#7A5236" filter="url(#ink)"/><g filter="url(#ink)"><rect x="-22" y="-74" width="44" height="26" fill="#D9A86A"/><path d="M-27 -74 L0 -92 L27 -74Z" fill="#B5553A"/><rect x="-6" y="-66" width="12" height="12" fill="#7CC8F0"/></g>` + K.canopy(-22, -86, 18, 14, ['#2F7A3C', '#4EA052', '#8FD06A'], 4, { leaves: 3 }) + K.canopy(24, -90, 18, 14, ['#2F7A3C', '#4EA052', '#8FD06A'], 6, { leaves: 3 }),
  8: () => `<g filter="url(#ink)"><path d="M-22 -28 L22 -28 L18 -4 Q0 2 -18 -4Z" fill="#3C3C4A"/><path d="M-26 0 L-12 -30 M26 0 L12 -30" stroke="#7A4A2A" stroke-width="3"/><path d="M30 -8 L52 -44" stroke="#7A4A2A" stroke-width="3"/><ellipse cx="52" cy="-46" rx="9" ry="6" fill="#E9C58A" transform="rotate(-35 52 -46)"/></g><path d="M-6 -36 q-6 -10 2 -18 M8 -36 q-6 -10 2 -18" stroke="#fff" stroke-width="2.4" fill="none" opacity=".8"/>`,
  9: () => `<g filter="url(#ink)"><rect x="-20" y="-22" width="40" height="22" rx="3" fill="#4E8A5A"/><path d="M-22 -22 L-16 -40 L24 -40 L20 -22Z" fill="#3D6F48"/><rect x="-12" y="-36" width="18" height="12" fill="#FFF8E7"/><path d="M-9 -32 l12 0 M-9 -28 l9 0" stroke="#7A6A5E" stroke-width="1.4"/></g>`,
  10: () => `<g transform="scale(0.55)" filter="url(#ink)">${K.sled(0, -10, 1, 0)}</g>`,
  11: () => `<g filter="url(#ink)"><rect x="-26" y="-30" width="34" height="20" rx="9" fill="#7CC8F0" stroke="#2B6FB3" stroke-width="4"/><path d="M8 -26 q10 -2 10 -22" stroke="#FF6B4A" stroke-width="4" fill="none"/><path d="M14 0 q4 -14 14 -16 l10 14Z" fill="#FFD23F"/></g>`,
  12: () => `<g filter="url(#ink)"><path d="M-34 -6 Q-36 -18 -22 -18 L24 -18 Q38 -18 34 -6 Q0 2 -34 -6Z" fill="#FFC531"/><path d="M-24 -12 L26 -12" stroke="#D99A1F" stroke-width="2"/><path d="M-2 -46 L12 -10" stroke="#7A4A2A" stroke-width="3"/><ellipse cx="-4" cy="-52" rx="5" ry="9" fill="#E4572E" transform="rotate(-20 -4 -52)"/></g>`,
  13: () => `<path d="M-40 -50 Q0 -18 40 -50" fill="none" stroke="#3A2A22" stroke-width="1.6"/>` + [-32, -18, -4, 10, 24, 36].map((x, i) => `<circle cx="${x}" cy="${f(-50 + 22 * (1 - (x / 40) * (x / 40)))}" r="4.6" fill="${['#E0362C', '#FFD23F', '#3BA7F0', '#5DB85B', '#FF8FC0', '#FF8A1F'][i]}" filter="url(#ink)"/>`).join(''),
  14: () => `<g filter="url(#ink)" fill="none" stroke="#C44D7B" stroke-width="3"><path d="M-14 0 L0 -40 L14 0"/><circle cx="0" cy="-40" r="30"/>${[0, 45, 90, 135].map(a => `<path d="M${f(Math.cos(a / 57.3) * 30)} ${f(-40 + Math.sin(a / 57.3) * 30)} L${f(-Math.cos(a / 57.3) * 30)} ${f(-40 - Math.sin(a / 57.3) * 30)}" stroke-width="1.6"/>`).join('')}</g>` + [0, 60, 120, 180, 240, 300].map((a, i) => `<rect x="${f(Math.cos(a / 57.3) * 30 - 4)}" y="${f(-40 + Math.sin(a / 57.3) * 30)}" width="8" height="7" rx="2" fill="${['#FFD23F', '#3BA7F0', '#5DB85B', '#FF8A1F', '#B78CFF', '#E0362C'][i]}"/>`).join(''),
  15: () => `<g filter="url(#ink)"><rect x="-24" y="-20" width="48" height="20" rx="3" fill="#E0362C"/><path d="M-10 -20 q0 -12 10 -12 q10 0 10 12" fill="none" stroke="#3C3C4A" stroke-width="3"/><rect x="-5" y="-13" width="10" height="6" fill="#FFD23F"/><path d="M30 -2 L46 -30" stroke="#8C8C96" stroke-width="5" stroke-linecap="round"/><path d="M41 -36 a7 7 0 1 0 10 6" fill="none" stroke="#8C8C96" stroke-width="4"/></g>`,
  16: () => P({ ...kid, shirt: '#4FB8C9' }, 0, -32, 'stand', { s: 0.5, hands: [[-3, -52], [3, -52]], feet: [[-5, 30], [1, 14]], kneeDir: 1 }),
};
NODS[17] = () => `<g filter="url(#ink)"><path d="M-30 -20 L6 -20 L24 -32 L24 -4 L6 -16 L-30 -16Z" fill="#F2C230"/><rect x="-16" y="-28" width="4" height="10" fill="#D99A1F"/><rect x="-8" y="-28" width="4" height="10" fill="#D99A1F"/><rect x="0" y="-28" width="4" height="10" fill="#D99A1F"/></g><path d="M32 -30 q6 -8 0 -14 M40 -24 q8 -12 0 -22" stroke="#3A2A22" stroke-width="2" fill="none"/>`;
NODS[18] = () => `<g filter="url(#ink)" transform="rotate(12)"><path d="M-9 0 L-9 -44 Q0 -66 9 -44 L9 0Z" fill="#BFE3F2" stroke="#3B8FC4" stroke-width="2"/><path d="M-9 -44 Q0 -66 9 -44Z" fill="#E0362C"/><path d="M-9 -14 L-22 4 L-9 0Z M9 -14 L22 4 L9 0Z" fill="#E0362C"/></g><path d="M-4 4 l-3 16 M2 4 l1 18 M8 4 l5 14" stroke="#7CC8F0" stroke-width="3" stroke-linecap="round"/>`;
NODS[19] = () => `<g filter="url(#ink)"><path d="M0 -70 L20 -44 L0 -8 L-20 -44Z" fill="#3BA7F0"/><path d="M0 -70 L0 -8 M-20 -44 L20 -44" stroke="#1F6FB3" stroke-width="1.6"/><path d="M0 -8 q-12 10 0 20 q10 8 -2 18" stroke="#FFD23F" stroke-width="3" fill="none"/></g>`;
NODS[20] = () => `<g filter="url(#ink)" stroke="#7A5236" stroke-width="5" stroke-linecap="round"><path d="M-30 0 L-4 -52 M-16 0 L0 -54 M0 0 L2 -54 M16 0 L4 -54 M30 0 L8 -52"/></g><path d="M-8 0 L-2 -22 L6 0Z" fill="#3A2A22"/>`;
const HATS = ['fox', 'crab', 'owl', 'bird', 'bird', 'hare', 'bird', 'mouse', 'hare', 'bear', 'crab', 'lizard', 'bird', 'duck', 'cat', 'mouse', 'bird', 'hare', 'sheep', 'snail'];
const blob = (c, ears, extra = '') => `<g filter="url(#ink)"><ellipse cx="0" cy="-10" rx="15" ry="10" fill="${c}"/><circle cx="12" cy="-20" r="9" fill="${c}"/>${ears}<circle cx="15" cy="-22" r="1.6" fill="#2E211B"/><circle cx="21" cy="-18" r="1.6" fill="#2E211B"/>${extra}</g>`;
const CRIT = {
  fox: () => `<g transform="scale(0.55)">${K.fox(0, -18, 1)}</g>`, frog: () => `<g transform="scale(0.8)">${K.frog(0, -14, 1)}</g>`, owl: () => `<g transform="scale(0.6)">${K.owl(0, -30, 1)}</g>`, bird: () => K.bird(0, -14, 0.8, '#3BA7F0'), beetle: () => K.beetle(0, -10, 1), hare: () => `<g transform="scale(0.55)">${K.hare(0, -4, 1)}</g>`, bear: () => `<g transform="scale(0.4)">${K.bear(0, -30, 1)}</g>`, snail: () => K.snail(0, -8, 0.8),
  mouse: () => blob('#B9B4AE', `<circle cx="7" cy="-29" r="5" fill="#D9B4B4"/><circle cx="17" cy="-30" r="5" fill="#D9B4B4"/>`, `<path d="M-14 -8 q-14 2 -16 -10" fill="none" stroke="#D9A0A0" stroke-width="2"/>`),
  cat: () => blob('#F2A03D', `<path d="M4 -26 l2 -10 l6 7Z M14 -29 l6 -8 l2 10Z" fill="#F2A03D"/>`, `<path d="M-14 -10 q-12 -4 -10 -20" fill="none" stroke="#F2A03D" stroke-width="5" stroke-linecap="round"/>`),
  duck: () => blob('#FFE066', '', `<path d="M20 -19 l9 2 l-9 3Z" fill="#FF8A1F"/><path d="M-14 -12 l-7 -6 l2 9Z" fill="#FFE066"/>`),
  crab: () => `<g filter="url(#ink)"><ellipse cx="0" cy="-9" rx="16" ry="9" fill="#E5483A"/><circle cx="-6" cy="-20" r="2.6" fill="#fff"/><circle cx="6" cy="-20" r="2.6" fill="#fff"/><circle cx="-6" cy="-20" r="1.2" fill="#2E211B"/><circle cx="6" cy="-20" r="1.2" fill="#2E211B"/><path d="M-16 -10 l-9 -8 M16 -10 l9 -8 M-12 -3 l-8 5 M12 -3 l8 5" stroke="#E5483A" stroke-width="3" stroke-linecap="round"/><circle cx="-27" cy="-20" r="5" fill="#E5483A"/><circle cx="27" cy="-20" r="5" fill="#E5483A"/></g>`,
  sheep: () => `<g filter="url(#ink)"><ellipse cx="0" cy="-12" rx="17" ry="11" fill="#FBF8F0"/><circle cx="-10" cy="-18" r="6" fill="#FBF8F0"/><circle cx="0" cy="-22" r="6" fill="#FBF8F0"/><circle cx="9" cy="-18" r="6" fill="#FBF8F0"/><ellipse cx="17" cy="-16" rx="6" ry="7" fill="#4A4038"/><circle cx="19" cy="-18" r="1.3" fill="#fff"/><path d="M-8 -2 l0 6 M8 -2 l0 6" stroke="#4A4038" stroke-width="3" stroke-linecap="round"/></g>`,
  lizard: () => `<g filter="url(#ink)"><path d="M-34 -3 Q-16 -12 0 -8 Q14 -6 22 -12 Q30 -14 30 -8 Q26 -2 14 -3 Q-6 2 -34 -3Z" fill="#6CBF5A"/><circle cx="25" cy="-10" r="1.4" fill="#2E211B"/><path d="M-6 -5 l-4 6 M8 -5 l4 6" stroke="#4E9E4A" stroke-width="2.4" stroke-linecap="round"/></g>`,
};
const hatTop = { fox: [8, -44], frog: [0, -30], owl: [0, LY.ON ? -42 : -52], bird: [10, -30], beetle: [8, -20], hare: [8, -42], bear: [22, LY.ON ? -33 : -44], snail: [14, -26], mouse: [12, -30], cat: [12, -32], duck: [12, -30], crab: [0, -22], lizard: [25, -16], sheep: [17, -25] };
const tinyHat = (x, y) => `<g transform="translate(${x} ${y})" filter="url(#ink)"><ellipse cx="0" cy="0" rx="8" ry="2.4" fill="#7A3FE0"/><rect x="-4.5" y="-8" width="9" height="8" rx="1.5" fill="#7A3FE0"/><rect x="-4.5" y="-3.4" width="9" height="2" fill="#FFD23F"/></g>`;
Object.assign(NODS, require('./nods.js')); // version 3: grounded background happenings, never floating icons
// ---------- hidden things: each one sits on or in something real (nit log 2026-12-22) ----------
// Rules: a hidden thing brings its own perch (a leaf, a stone, a twig, a stump) or is hand-placed "bare" on a surface
// the scene already draws; it never sits on a figure, under the verse, in the sky (only the moon may) or in open empty space.
const mitten = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})" filter="url(#ink)"><path d="M-7 4 L-7 -8 Q-7 -18 1 -18 Q9 -18 9 -8 L9 4Z" fill="#C8372E"/><ellipse cx="-9" cy="-4" rx="3.6" ry="6" fill="#C8372E" transform="rotate(-25 -9 -4)"/><rect x="-8" y="2" width="18" height="6" rx="2" fill="#F4EEE2"/></g>`;
const mittenOn = (x, y, s = 1) => `<g transform="translate(${f(x)} ${f(y)}) scale(${s})">${shadow(0, 1, 12, 3, 0.16)}<path d="M0 0 Q-3 -16 1 -30 M0 -13 q9 -5 13 -15 M-1 -20 q-8 -3 -12 -11 M13 -28 l5 -3" stroke="#6E4A30" stroke-width="2.4" fill="none" stroke-linecap="round"/>${leafP(-13, -31, 3.2, -30, '#5DA052', false)}${leafP(4, -22, 3, 60, '#6CB05A', false)}<g transform="translate(2 -36)">${mitten(0, 0, 0.6, 14)}</g></g>`;
const doorArt = `<g filter="url(#ink)"><path d="M-8 0 L-8 -12 Q-8 -21 0 -21 Q8 -21 8 -12 L8 0Z" fill="#A84B34"/><circle cx="4.5" cy="-9" r="1.4" fill="#FFD23F"/><path d="M0 -21 L0 0" stroke="#7C3524" stroke-width="1"/></g><path d="M-9 1.5 l18 0" stroke="#C9AD82" stroke-width="2.6" stroke-linecap="round"/>`;
const door = (x, y, s = 1, bare) => `<g transform="translate(${x} ${y}) scale(${s})">` + (bare ? '' : shadow(2, 4, 34, 6, 0.2) + `<g filter="url(#ink)"><path d="M-17 -34 Q-15 -10 -22 -2 Q-30 3 -38 5 L38 5 Q30 3 22 -2 Q15 -10 17 -34Z" fill="#8A5A36"/><ellipse cx="0" cy="-34" rx="17" ry="5" fill="#D9A86A"/></g><ellipse cx="0" cy="-34" rx="10" ry="2.8" fill="none" stroke="#B5804A" stroke-width="1.2"/><ellipse cx="0" cy="-34" rx="4.5" ry="1.2" fill="none" stroke="#B5804A" stroke-width="1"/><path d="M-13 -26 q2 12 -3 20 M12 -28 q-1 12 4 22" stroke="#6E4428" stroke-width="1.2" fill="none" opacity=".7"/><ellipse cx="-14" cy="-33" rx="6" ry="2.6" fill="#7DB85A" opacity=".9"/><ellipse cx="20" cy="-1" rx="8" ry="3" fill="#7DB85A" opacity=".85"/>${K.grassTuft(-30, 6, 0.5, 3)}${K.grassTuft(30, 6, 0.5, 8)}`) + `<g transform="translate(0 ${bare ? 0 : 3}) scale(${bare ? 1 : 0.92})">${doorArt}</g></g>`;
const snailFlag = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)">${K.snail(0, -8, 0.8)}<path d="M-2 -20 L-2 -40" stroke="#7A4A2A" stroke-width="1.6"/><path d="M-2 -40 l12 4 l-12 5Z" fill="#FFD23F"/></g>`;
const snailOn = (x, y, s = 1, bare) => `<g transform="translate(${f(x)} ${f(y)}) scale(${s})">` + (bare ? shadow(0, 1, 16, 3, 0.2) : K.boulder(0, 0, 36, 13, 7, '#A8A29A')) + `<path d="M-34 ${bare ? -1 : -12} q12 3 26 1" stroke="#fff" stroke-width="3" fill="none" stroke-linecap="round" opacity=".6"/>` + snailFlag(6, bare ? 0 : -11, 0.62) + `</g>`;
const bugOn = (x, y, s = 1, seed = 1) => { const r = rng(seed), a = 48 + r() * 22, flip = r() < 0.5 ? -1 : 1, rad = a / 57.3, lx = Math.sin(rad) * 10.5, ly = -12 - Math.cos(rad) * 10.5; return `<g transform="translate(${f(x)} ${f(y)}) scale(${flip * s} ${s})">${shadow(0, 1, 11, 2.6, 0.16)}<path d="M0 0 Q-1.5 -9 0 -17" stroke="#3F8A45" stroke-width="2" fill="none" stroke-linecap="round"/>${leafP(0, -7, 6.5, -(a + 8), '#4EA052')}${leafP(0, -12, 8, a, '#5DB85B')}${leafP(0, -16, 4.5, -12, '#6CC05A')}<g transform="translate(${f(lx)} ${f(ly - 1.5)}) rotate(${f(a - 90)})" filter="url(#ink)">${K.ladybug(0, 0, 0.4)}</g></g>`; };
const bugBare = (x, y, rot = 0, s = 0.62) => shadow(x + 1, y + 5 * s, 9 * s, 2.4 * s, 0.22) + `<g transform="translate(${f(x)} ${f(y)}) rotate(${f(rot)})" filter="url(#ink)">${K.ladybug(0, 0, s)}</g>`;
const moonE = (x, y, n) => { const ph = (n + 6) % 8, r = 26, lit = '#FFF6C9', dk = '#B9C6DA'; let g = `<circle cx="${x}" cy="${y}" r="${r}" fill="${ph === 0 ? dk : lit}" opacity="${ph === 0 ? 0.5 : 0.95}"/>`; if (ph > 0 && ph !== 4) { const wax = ph < 4, k = [0, 0.75, 0, -0.6, 0, -0.6, 0, 0.75][ph]; g += `<defs><clipPath id="mn${n}"><circle cx="${x}" cy="${y}" r="${r}"/></clipPath></defs><g clip-path="url(#mn${n})">` + (k > 0 ? `<circle cx="${x + (wax ? -1 : 1) * r * (1 - k) * 1.2}" cy="${y}" r="${r * 1.02}" fill="${dk}" opacity=".85"/>` : k < 0 ? `<path d="M${x} ${y - r} A${r * 0.55} ${r} 0 0 ${wax ? 0 : 1} ${x} ${y + r} A${r} ${r} 0 0 ${wax ? 1 : 0} ${x} ${y - r}Z" fill="${dk}" opacity=".85"/>` : `<rect x="${wax ? x - r : x}" y="${y - r}" width="${r}" height="${2 * r}" fill="${dk}" opacity=".85"/>`) + `</g>`; } return `<g opacity=".86" filter="url(#b1)">${g}</g>`; };
const birdsN = (n, x0, y0) => { let g = ''; for (let i = 0; i < n; i++) { const x = x0 + (i % 8) * 30 + Math.floor(i / 8) * 14, y = y0 + Math.floor(i / 8) * 22 + (i % 2) * 8; g += `<path d="M${x - 8} ${y} q4 -7 8 0 q4 -7 8 0" fill="none" stroke="#3A2A22" stroke-width="2" stroke-linecap="round"/>`; } return g; };
const G = (x, y, s, inner) => `<g transform="translate(${f(x)} ${f(y)}) scale(${s})">${inner}</g>`;
const WARN = [];
const inBox = (x, y, b, m = 0) => x > b[0] - m && x < b[2] + m && y > b[1] - m && y < b[3] + m;
function eggs(b, mod, i) { // i = spread number 1..12
  const cfg = mod.eggs || {}, r = rng(b.n * 100 + i), s = b.spreads[i - 1], figs = K.REG.filter(q => q.s >= 0.5);
  const PR = panelRect(s.place, s.lines.length, s.word), clear = ([x, y]) => !(x > PR.x0 - 40 && x < PR.x0 + PR.w + 40 && y > PR.top - 30 && y < PR.top + PR.h + PR.badge + 70);
  const free = ([x, y]) => !figs.some(q => inBox(x, y, q.box, 16));
  const slots = (a) => { const ok = a.filter(c => clear(c) && free(c)); if (ok.length) return ok; const c2 = a.filter(clear); return c2.length ? c2 : a; }, bg = slots((mod.bgAt && mod.bgAt[i]) || mod.bg), fg = slots((mod.fgAt && mod.fgAt[i]) || mod.fg);
  const used = []; const pick = (a, k) => { for (let j = 0; j < a.length; j++) { const c = a[(i + k + b.n + j) % a.length]; if (!used.includes(c)) { used.push(c); return c; } } return a[(i + k) % a.length]; };
  const e = { easy: 2, hard: 10, door: 1, number: 3, snail: 4, mitten: 5, moon: 6, hat: 8, acorn: 9, ...cfg.on };
  let g = '';
  const at = (key, arr, k) => (cfg.at && cfg.at[key]) || pick(arr, k);
  // a callback to another book: small, far off and a little hazy, so it reads as part of the background
  if (s.nod) { const [x, y, sc] = (cfg.nod && cfg.nod[i]) || pick(bg, 0); g += `<g opacity=".8" filter="url(#b1)">` + G(x, y, (sc || 1) * 0.78, NODS[ownerBook(s.word)]()) + `</g>`; }
  if (e.door === i) { const [x, y, bare] = at('door', bg, 1); g += door(x, y + 4, bare ? 1.5 : 1.25, bare) + (cfg.wreath ? `<g transform="translate(${x} ${y - 14})"><circle r="6" fill="none" stroke="#2F7A3C" stroke-width="4"/><circle cy="6" r="2" fill="#FFD23F"/></g>` : ''); }
  if (e.number === i && !cfg.noNumber) g += cfg.number ? cfg.number() : birdsN(b.n, ...(cfg.numberAt || [760, 250]));
  if (e.snail === i) { const [x, y, bare] = at('snail', fg, 1); g += snailOn(x, y, bare ? 1.5 : 1.35, bare); }
  if (e.mitten === i && cfg.mittenArt) g += cfg.mittenArt(mitten); else if (e.mitten === i && !cfg.noMitten) { const [x, y, bare] = at('mitten', bg, 2); g += bare ? mitten(x, y, bare === true ? 0.9 : bare, 18) : b.n > 10 ? mittenOn(x - 16, y, 1.4) + mittenOn(x + 16, y + 3, 1.3) : mittenOn(x, y, 1.5); }
  if (e.moon === i && !cfg.noMoon) { const [x, y] = cfg.moon || (clear([1215, 78]) ? [1215, 78] : [110, 78]); g += moonE(x, y, b.n); }
  if (e.hat === i) { const [x, y] = at('hat', fg, 2), a = HATS[b.n - 1]; g += shadow(x, y + 1, 22, 4, 0.2) + G(x, y, 1.35, CRIT[a]() + tinyHat(...hatTop[a])); }
  if (e.acorn === i) { const [x, y] = at('acorn', fg, 3); g += b.n === 20 ? G(x, y, 1.8, K.sprout(0, 0, 1, 2)) : shadow(x + 6, y + 1, 26, 4, 0.2) + `<g transform="translate(${x} ${y}) scale(1.1)" filter="url(#ink)">${K.squirrel(0, -4, 1)}${K.acorn(24, -6, 1, 10)}</g>`; }
  if (e.easy === i && cfg.easyArt) g += cfg.easyArt(); else if (e.easy === i) { const [x, y] = at('easy', fg, 0); g += otter(x, y, 1.0); }
  if (e.hard === i && cfg.hardArt) g += cfg.hardArt(); else if (e.hard === i) { const [x, y] = at('hard', bg, 3); g += `<g transform="translate(${x} ${y})"><defs><clipPath id="ho${b.n}"><rect x="-40" y="-90" width="80" height="${LY.ON ? 72 : 56}"/></clipPath></defs><g clip-path="url(#ho${b.n})">${otter(0, LY.ON ? -12 : 0, 0.62)}</g>${bushB(0, 0, 0.6, ['#2F7A3C', '#4EA052', '#8FD06A'], b.n)}</g>`; }
  // the ladybug: on a leaf of its own little plant, or hand-placed on a surface the scene draws ([x, y, turn, size])
  if (cfg.bug && cfg.bug[i]) { const [x, y, rot, sz] = cfg.bug[i]; return g + bugBare(x, y, rot || 0, sz || 0.62); }
  const low = fg.filter(c => c[1] >= 560 && !used.includes(c)), pool = low.length ? low : fg.filter(c => !used.includes(c)).length ? fg.filter(c => !used.includes(c)) : fg;
  const c = pool[(i * 3 + b.n) % pool.length], lb = [c[0] + (r() - 0.5) * 30 + (used.includes(c) ? 46 : 0), c[1] + 2 + r() * 4];
  if (lb[1] < 520) WARN.push(`book ${b.n} spread ${i}: the ladybug sits high on the page (y ${f(lb[1])}); check it is on something`);
  return g + bugOn(lb[0], lb[1], 1.75, b.n * 31 + i);
}
// checks the build runs on every spread (nit log 2026-12-22): figures piled on each other, on the fold, or under the verse
function checks(b, i) {
  const s = b.spreads[i - 1], PR = panelRect(s.place, s.lines.length, s.word), pb = [PR.x0, PR.top, PR.x0 + PR.w, PR.top + PR.h + PR.badge], figs = K.REG.filter(q => q.s >= 0.5);
  const area = (q) => Math.max(0, q[2] - q[0]) * Math.max(0, q[3] - q[1]), cut = (p, q) => area([Math.max(p[0], q[0]), Math.max(p[1], q[1]), Math.min(p[2], q[2]), Math.min(p[3], q[3])]);
  const nm = (q) => `${q.n} at ${f(q.x)},${f(q.y)}`;
  figs.forEach((p, a) => { const cl = [Math.max(p.box[0], 0), Math.max(p.box[1], 0), Math.min(p.box[2], 1325), Math.min(p.box[3], 675)];
    if (cut(cl, pb) / Math.max(1, area(cl)) > 0.3) WARN.push(`book ${b.n} spread ${i}: ${nm(p)} is under the verse`);
    if (Math.abs(p.x - 662.5) < 26 && p.s >= 1) WARN.push(`book ${b.n} spread ${i}: ${nm(p)} is on the fold`);
    figs.slice(a + 1).forEach(q => { const rider = (p.t !== q.t) && ((p.t === 'E' ? p.s : q.s) < 1.4 || Math.max(p.s, q.s) / Math.min(p.s, q.s) > 2.2); if (!rider && cut(p.box, q.box) / Math.min(area(p.box), area(q.box)) > 0.35) WARN.push(`book ${b.n} spread ${i}: ${nm(p)} and ${nm(q)} overlap a lot`); }); });
}
// the small picture on the Meet page that points at one hidden thing, with no words
const clueArt = (b) => ({ ladybug: () => `<g filter="url(#ink)">${K.ladybug(0, -8, 1.6)}</g>`, snail: () => snailFlag(0, 0, 1.8), mitten: () => mitten(0, -6, 2.2, 15), door: () => door(0, 0, 1.5), hat: () => `<g transform="scale(3.2)">${tinyHat(0, -3)}</g>`, moon: () => moonE(0, -30, b.n), number: () => T(0, -6, String(b.n), 54, { w: 700, fill: PSY, stroke: 8 }), acorn: () => `<g filter="url(#ink)">${K.acorn(0, -18, 2.2, 10)}</g>`, otters: () => otter(-26, 0, 0.75) + otter(30, 0, 0.5) })[b.clue]();
// ---------- rendering ----------
const tmp = process.env.TMPD || path.join(__dirname, 'tmp'); fs.mkdirSync(tmp, { recursive: true });
// version 4: the picture as an SVG with named layers. The arrows, powers and hidden things sit on top, outside the watercolor
// filter and with no filter of their own, so the pipeline can lay them over the painted picture as vector. The corner
// leaves are drawn twice: in the scene, which the scaffold mirrors past the page edges, and in front of the figures.
function saveLayers(body, hidden, file, o, w = 1325) {
  const [scene, powers] = LY.lift(body, 'powers'), [rest, arrows] = LY.lift(scene, 'arrows'), night = o && o.night, paper = night ? paint(rest, o).replace('0.55 0 0 0 -0.2', '0.16 0 0 0 -0.06') : paint(rest, o);
  const over = LY.plain(arrows) + LY.plain(powers) + (hidden ? LY.tag('eggs', LY.plain(hidden)) : '');
  fs.writeFileSync(file, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} 675" width="${w}" height="675">${paper}${over ? `<g transform="translate(-10 -5) scale(1.0151)">${over}</g>` : ''}</svg>\n`);
}
const chrome = (args) => { try { execFileSync('google-chrome', ['--headless=new', '--no-sandbox', '--disable-gpu', '--hide-scrollbars', ...args], { stdio: 'ignore' }); } catch (e) { if (!e.status) throw e; } };
function shot(body, file, o) {
  const html = path.join(tmp, 'shot.html'), png = path.join(tmp, 'shot.png');
  fs.writeFileSync(html, `<!doctype html><meta charset="utf-8"><style>${fontCss}html,body{margin:0;background:#fff}</style><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1325 675" width="1325" height="675" style="display:block">${o && o.night ? paint(body, o).replace('0.55 0 0 0 -0.2', '0.16 0 0 0 -0.06') : paint(body, o)}</svg>`);
  chrome(['--force-device-scale-factor=2', '--window-size=1325,675', '--screenshot=' + png, 'file://' + html]);
  execFileSync('convert', [png, '-quality', '86', file]);
}
const pdf = (file, html) => { const h = path.join(tmp, 'p.html'); fs.writeFileSync(h, html); chrome(['--no-pdf-header-footer', '--print-to-pdf=' + file, 'file://' + h]); };
const allTitles = books.map(x => x.title);
if (process.env.NODTEST) { let g = K.land({ y: 330, seed: 3 }); for (let i = 1; i <= 20; i++) g += G(70 + ((i - 1) % 10) * 130, i > 10 ? 600 : 400, 1.6, NODS[i]()); shot(g, '/tmp/nods.jpg', {}); process.exit(0); }
for (const n of nums.map(Number)) {
  const b = books.find(x => x.n === n), mod = require(`./s${String(n).padStart(2, '0')}.js`), out = path.join(outRoot, b.slug), art = path.join(out, 'art');
  if (!LY.ON) fs.mkdirSync(art, { recursive: true });
  const leaves = (i) => mod.noFrame === true || (mod.noFrame && mod.noFrame.includes && mod.noFrame.includes(i)) ? '' : frame(n * 7 + i), nightAt = (i) => typeof mod.night === 'function' ? mod.night(i) : mod.night;
  const only = process.env.SKIPART ? [-1] : process.env.SPREADS ? process.env.SPREADS.split(',').map(Number) : null;
  const [ci, side] = mod.coverFrom || [2, 'R'], night0 = typeof mod.night === 'function' ? mod.night(0) : mod.night;
  const coverArt = () => mod.cover ? mod.cover() : `<g transform="translate(${side === 'R' ? -650 : 0} 0)">${mod.spreads[ci - 1]()}</g>`, backCover = () => mod.back ? mod.back() : backArt(b);
  const img = (i) => path.join(art, i === 0 ? '00-front-cover.jpg' : i === 13 ? '13-back-cover.jpg' : `${String(i).padStart(2, '0')}-spread.jpg`);
  if (LY.ON) { // ONLY=svg: the layered SVGs for version 4, and nothing else
    const svg = path.join(out, 'svg'); fs.mkdirSync(svg, { recursive: true });
    for (let i = 1; i <= 12; i++) if (!only || only.includes(i)) { K.REG.length = 0; const body = mod.spreads[i - 1](); checks(b, i); const hidden = eggs(b, mod, i), inPaint = mod.paintEggs !== false; /* painted with the page, so they sit in it */ saveLayers(body + (inPaint ? hidden : '') + leaves(i) + K.front(leaves(i)), inPaint ? '' : hidden, path.join(svg, `${String(i).padStart(2, '0')}-spread.svg`), { night: nightAt(i) }); }
    // the covers: the page is the left 675 of the drawing, and the rest of it carries on past the page's right edge.
    // No dark corners: they belong to the page, and here the page is the middle of a wider picture
    if (!only || only.includes(0)) saveLayers(coverArt(), '', path.join(svg, '00-front-cover.svg'), { vig: 0, night: night0 }, 675);
    if (!only || only.includes(13)) saveLayers(backCover(), '', path.join(svg, '13-back-cover.svg'), { vig: 0, night: mod.backNight }, 675);
    console.log('svg', n); continue;
  }
  for (let i = 1; i <= 12; i++) if (!only || only.includes(i)) shot((K.REG.length = 0, mod.spreads[i - 1]()) + (checks(b, i), eggs(b, mod, i)) + leaves(i), img(i), { night: nightAt(i) });
  if (!only || only.includes(0)) { const full = path.join(tmp, 'cover.jpg'); shot(coverArt(), full, { night: night0 }); execFileSync('convert', [full, '-crop', '1350x1350+0+0', '+repage', '-quality', '86', img(0)]); }
  if (!only || only.includes(13)) { const full = path.join(tmp, 'back.jpg'); shot(backCover(), full, { vig: 0.2, night: mod.backNight }); execFileSync('convert', [full, '-crop', '1350x1350+0+0', '+repage', '-quality', '86', img(13)]); }
  execFileSync('montage', [...Array.from({ length: 14 }, (_, i) => img(i)), '-tile', '3x', '-geometry', '660x337+6+6', '-background', '#888', path.join(out, 'contact-sheet.jpg')]);
  if (process.env.ONLY === 'art') { console.log('art', n); continue; }
  // text layers
  const text = (i) => i === 0 ? coverText(b) : i === 13 ? backText(b) : versePanel(b.spreads[i - 1].lines, b.spreads[i - 1].word, b.spreads[i - 1].place);
  let PI; for (const q of [68, 62, 56, 50]) { PI = Array.from({ length: 14 }, (_, i) => { const p = path.join(tmp, `pdf-${n}-${i}.jpg`); execFileSync('convert', [img(i), '-quality', String(q), p]); return p; }); if (PI.reduce((a, p) => a + fs.statSync(p).size, 0) < 3.1e6) break; }
  const im = (i, x = 0) => i === 0 || i === 13 ? `<image href="file://${PI[i]}" x="${x}" y="0" width="675" height="675"/>` : `<image href="file://${PI[i]}" x="${x}" y="0" width="1325" height="675"/>`;
  // single pages: [inner svg content in page coordinates 0..675]
  const pages = [im(0) + text(0)];
  for (let i = 1; i <= 12; i++) { pages.push(im(i) + text(i)); pages.push(`<g transform="translate(-650 0)">${im(i) + text(i)}</g>`); }
  pages.push(im(13) + text(13));
  // the Meet and More pages (in the print file, the spreads and the booklet)
  const kids = kidsOf(b), powers = powersOf(b), names = b.cast.replace(', with ', ', ').split(', ').map(s => s.split(' (')[0]);
  const topics = topicsOf(b), rowsT = [topics.slice(0, 4), topics.slice(4, 7), topics.slice(7)];
  const meet = K.DEFS + `<rect width="675" height="675" fill="#FFF8E7"/>` + T(337.5, 74, 'Meet the Psy-Ents', 42, { w: 700, fill: PSY }) + T(337.5, 104, 'in this book', 20)
    + kids.map((k, i) => { const col = i % 2, row = Math.floor(i / 2), x = (kids.length === 3 && i === 2 ? 337.5 : 180 + col * 315), y = 208 + row * 208; return E(k, x, y, ['willow', 'maeve', 'rowan'].includes(k) ? 0.66 : (k === 'reed' ? 0.72 : 0.86), { noShadow: true }) + T(x, y + 30, names[i], 23, { w: 700 }) + T(x, y + 53, 'has ' + (POWER_NAME[powers[i]] || powers[i]), 17.5, { fill: PSY, w: 700 }) + (POWER_NAME[powers[i]] ? T(x, y + 73, '(' + powers[i] + ')', 14.5, { fill: '#7A6A5E' }) : ''); }).join('')
    + `<line x1="80" y1="506" x2="595" y2="506" stroke="#E8DCC0" stroke-width="3"/>` + magnifier(196, 529, 0.9) + T(337.5, 536, 'Real science in this book', 20, { w: 700, fill: SCI })
    + rowsT.map((rw, i) => T(337.5, 564 + i * 25, rw.join('  ·  '), 17.5)).join('')
    + KEY(337.5, 648, 14.5) + `<g transform="translate(612 612) scale(0.62)">${clueArt(b)}</g>`;
  const more = `<rect width="675" height="675" fill="#FFF8E7"/>` + T(337.5, 70, 'More Psy-Ents adventures', 34, { w: 700, fill: '#FF6B4A' }) + allTitles.map((t, i) => T(337.5, 110 + i * 26, `${i + 1}. ${t}`, 17.5, { w: i + 1 === n ? 700 : 500, fill: i + 1 === n ? SCI : INK })).join('') + T(337.5, 650, 'Small things hide in every book. Look closely!', 17, { w: 700, fill: PSY });
  const css = `<!doctype html><meta charset="utf-8"><style>${fontCss}html,body{margin:0}svg{display:block;page-break-after:always;break-after:page}`;
  pdf(path.join(out, b.slug + '.pdf'), css + `@page{size:6.75in 6.75in;margin:0}svg{width:6.75in;height:6.75in}</style>` + [...pages.slice(0, 25), meet, more, pages[25]].map(pg => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 675 675">${pg}</svg>`).join(''));
  const fold = `<line x1="662.5" y1="0" x2="662.5" y2="675" stroke="#fff" stroke-width="1.5" stroke-dasharray="6 6" opacity=".8"/>`;
  const sp = [`<g transform="translate(-12.5 0)">${im(13) + text(13)}</g><g transform="translate(662.5 0)">${im(0) + text(0)}</g>`, ...Array.from({ length: 12 }, (_, k) => im(k + 1) + text(k + 1)), `<g transform="translate(-12.5 0)">${meet}</g><g transform="translate(662.5 0)">${more}</g>`];
  pdf(path.join(out, b.slug + '-spreads.pdf'), css + `@page{size:13.25in 6.75in;margin:0}svg{width:13.25in;height:6.75in}</style>` + sp.map(pg => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1325 675">${pg}${fold}</svg>`).join(''));
  // booklet
  const what = ['front cover', ...Array.from({ length: 24 }, (_, k) => `story page ${k + 1}`), 'meet the Psy-Ents', 'more adventures', 'back cover'];
  const seq = [...pages.slice(0, 25), meet, more, pages[25]], PS = 525, Y0 = 150;
  const cell = (pg, x) => `<svg x="${x}" y="${Y0}" width="${PS}" height="${PS}" viewBox="12.5 12.5 650 650" preserveAspectRatio="none">${seq[pg - 1]}</svg>` + T(x + PS / 2, Y0 + PS + 26, `booklet page ${pg} of 28 · ${what[pg - 1]}`, 13, { fill: '#888' });
  const sides = []; for (let i = 0; i < 7; i++) { sides.push([28 - 2 * i, 2 * i + 1, `sheet ${i + 1} front`]); sides.push([2 * i + 2, 27 - 2 * i, `sheet ${i + 1} back`]); }
  pdf(path.join(out, b.slug + '-booklet.pdf'), css + `@page{size:11in 8.5in;margin:0}svg{width:11in;height:8.5in}</style>` + sides.map(([l, r, lab]) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1100 850">${cell(l, 550 - PS)}${cell(r, 550)}<line x1="550" y1="${Y0 - 30}" x2="550" y2="${Y0 - 8}" stroke="#aaa"/><line x1="550" y1="${Y0 + PS + 8}" x2="550" y2="${Y0 + PS + 40}" stroke="#aaa"/>` + T(550, 60, `${b.title}  ·  ${lab}  ·  print two-sided, flip on the short edge, fold and staple`, 14, { fill: '#888' }) + `</svg>`).join(''));
  console.log('built', n, b.slug);
}

if (WARN.length) { console.log(WARN.length + " things to check:\n" + WARN.join("\n")); if (outRoot) fs.appendFileSync(path.join(outRoot, "checks.txt"), WARN.join("\n") + "\n"); }
module.exports = { panelRect };
