// Book 10: The Psy-Ents Go Sledding!
const K = require('./sc.js');
const { tag, ON: LAYERED } = require('./layers.js');
const V = (a, b) => (LAYERED ? a : b); // the version 4 drawing, or the version 3 one
const { land, E, P, zoom, card, talk, link, arrow, lines, coverOf, label, lin, f, rng, fernF, figure, front } = K;
const HOPE = { id: 'hope', skin: '#8A5A3C', hair: '#22140E', style: 'buns', shirt: '#B78CFF', pants: '#3B6FD6', shoe: '#5A3A22', long: true, hat: 'beanie', hatC: '#FFD23F', mitt: '#FFD23F', s: 1.5 };
const DEAN = { id: 'dean', skin: '#8A5A3C', hair: '#22140E', shirt: '#3FA65B', pants: '#5A5A66', shoe: '#5A3A22', long: true, hat: 'beanie', hatC: '#E4572E', mitt: '#3B6FD6', s: 1.6 };
const slope = () => { const [gf, gd] = lin([[0, '#FFFFFF'], [1, '#D6E6F4']], 0, 0, 0, 1); return gd + `<path d="M-20 560 Q500 520 900 580 T1345 640 L1345 700 L-20 700Z" fill="${gf}"/><path d="M-20 590 Q500 548 900 606 T1345 664" fill="none" stroke="#C6D8EA" stroke-width="5" opacity=".7"/>`; };
const sledI = (x, y, rot = 0, s = 0.9) => `<g filter="url(#ink)">${K.sled(x, y, s, rot)}</g>`;
const hareW = (x, y, s = 0.8, flip) => `<g transform="translate(${x} ${y}) scale(${flip ? -s : s} ${s})" filter="url(#ink)"><ellipse cx="0" cy="-14" rx="20" ry="14" fill="#fff"/><circle cx="18" cy="-30" r="10" fill="#fff"/><ellipse cx="14" cy="-48" rx="4" ry="13" fill="#fff"/><ellipse cx="22" cy="-48" rx="4" ry="13" fill="#fff"/><circle cx="21" cy="-31" r="1.8" fill="#2E211B"/><path d="M12 -56 l4 -4 M22 -58 l2 -4" stroke="#3A2A22" stroke-width="2"/></g>`;
const base = (o = {}) => land({ mode: 'snow', ...(o.mode === 'dusk' ? { sky: K.MODES.dusk.sky, far: '#8E8AB8', mid: '#B8B4D6' } : {}), y: 520, seed: 12, meadow: { dens: 2, flowers: 0, rows: 2 }, sun: o.sun || [1100, 120, 24] }) + [[60, 548, 1.3], [330, 536, 0.9], [1250, 560, 1.2], [1060, 540, 0.8]].map(([x, y, s]) => `<g filter="url(#ink)">${K.snowPine(x, y, s)}</g>`).join('') + slope() + (o.snow ? K.snowfall(9, 90) : '') + `<g opacity=".9">${fernF(60, 668, 1.6, 3, '#EAF2F8')}${fernF(470, 672, 1.4, 5, '#EAF2F8')}</g>`;
const LK = { look: [3, -1] };
const ents = (o = {}) => E('burr', 140, 630, 1.3, { scarf: '#E0362C', ...LK, ...(o.all || {}), ...(o.burr || {}) }) + E('reed', 250, 640, 1.3, { scarf: '#3BA7F0', ...LK, ...(o.all || {}), ...(o.reed || {}) }) + E('kelp', 355, 644, 1.3, { scarf: '#FFD23F', ...LK, ...(o.all || {}), ...(o.kelp || {}) });
const tracks = (x0, y0, n) => Array.from({ length: n }, (_, i) => `<ellipse cx="${x0 + i * 36}" cy="${y0 + i * 6 + (i % 2) * 8}" rx="6" ry="4" fill="#B9CCE0"/>`).join('');
const { wob, leafP, see, win, cloudC, starsS, rad, tree, pineT, bushB, boulder, grassTuft, sand, pondW, skyS, sunS } = K;
// ---- version 3 staging ----
const SC = (x, y, s, g, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})">${g}</g>`;
const SN = (o = {}) => land({ mode: 'snow', ...(o.mode === 'dusk' ? { sky: K.MODES.dusk.sky, far: '#8E8AB8', mid: '#B8B4D6' } : {}), y: o.y || 520, seed: 12, meadow: { dens: 2, flowers: 0, rows: 2 }, sun: o.sun || [1100, 120, 24] })
  + (o.pines === false ? '' : [[60, (o.y || 520) + 28, 1.3], [330, (o.y || 520) + 16, 0.9], [1250, (o.y || 520) + 40, 1.2]].map(([x, y, s]) => `<g filter="url(#ink)">${K.snowPine(x, y, s)}</g>`).join('')) + (o.slope === false ? '' : slope());
const HP = (x, y, pose, s, o = {}) => P(HOPE, x, y, pose, { s, ...o });
const DN = (x, y, pose, s, o = {}) => P(DEAN, x, y, pose, { s, ...o });
const SCF = { burr: '#E0362C', reed: '#3BA7F0', kelp: '#FFD23F' };
const EN = (k, x, y, s, o = {}) => E(k, x, y, s, { scarf: SCF[k], ...o });
const mittenR = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})" filter="url(#ink)"><path d="M-14 8 L-14 -16 Q-14 -36 2 -36 Q18 -36 18 -16 L18 8Z" fill="#E0362C"/><ellipse cx="-18" cy="-8" rx="7" ry="12" fill="#E0362C" transform="rotate(-25 -18 -8)"/><rect x="-16" y="4" width="36" height="12" rx="4" fill="#fff"/></g>`;
const fluff = () => `<rect x="-130" y="-130" width="260" height="260" fill="#DDEBF7"/>` + Array.from({ length: 22 }, (_, i) => `<path d="M${-110 + (i * 53) % 220} ${-110 + (i * 97) % 220} q20 -30 40 0 q-20 26 -40 0" fill="#fff" stroke="#B9CCE0" stroke-width="2"/>`).join('') + [[-60, -30], [40, 50], [70, -60], [-30, 70]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="16" fill="none" stroke="#7FB9E0" stroke-width="3" stroke-dasharray="4 5"/>`).join('');
const spiky = () => `<rect x="-140" y="-140" width="280" height="280" fill="#2E4A7A"/><path d="M-140 60 L140 30" stroke="#7A5236" stroke-width="40"/>` + Array.from({ length: 16 }, (_, i) => { const x = -130 + i * 17, y = 40 - i * 1.8; return `<path d="M${x} ${y - 18} l-8 -${40 + (i % 3) * 22} l12 ${24 + (i % 2) * 10} l10 -${50 + (i % 4) * 14} l4 ${60 + (i % 4) * 10}Z" fill="#EAF6FF" stroke="#B9DCF2" stroke-width="2"/>`; }).join('');
const goose = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><ellipse cx="0" cy="0" rx="34" ry="13" fill="#8C8474"/><path d="M28 -4 Q56 -12 70 -6" stroke="#3C3C4A" stroke-width="9" fill="none" stroke-linecap="round"/><path d="M70 -6 l14 2 l-12 4Z" fill="#F2A03D"/><path d="M-6 -6 Q-30 -50 -64 -40 Q-30 -22 -2 4Z" fill="#A89C88"/><path d="M-30 0 l-22 6 l20 6Z" fill="#fff"/></g>`;
const bigFoot = (x, y) => `<g filter="url(#ink)"><ellipse cx="${x}" cy="${y}" rx="112" ry="220" fill="#fff" stroke="#C6D8EA" stroke-width="5"/>${[[-50, -150], [0, -176], [50, -150]].map(([a, b]) => `<ellipse cx="${x + a}" cy="${y + b}" rx="20" ry="26" fill="#F4C6CE"/>`).join('')}<ellipse cx="${x}" cy="${y - 50}" rx="54" ry="66" fill="#F4C6CE"/>${Array.from({ length: 14 }, (_, i) => `<path d="M${x - 112 + (i % 2) * 224} ${y - 180 + i * 26} l${(i % 2 ? 1 : -1) * 18} 8" stroke="#C6D8EA" stroke-width="4"/>`).join('')}</g>`;
const shoe = (x, y) => `<g filter="url(#ink)"><ellipse cx="${x}" cy="${y}" rx="112" ry="220" fill="#F7EBD0" stroke="#A8702E" stroke-width="16"/>${[-120, -60, 0, 60, 120].map(d => `<path d="M${x - 96} ${y + d} L${x + 96} ${y + d}" stroke="#C99A62" stroke-width="5"/>`).join('')}${[-60, 0, 60].map(d => `<path d="M${x + d} ${y - 190} L${x + d} ${y + 190}" stroke="#C99A62" stroke-width="5"/>`).join('')}<rect x="${x - 60}" y="${y - 40}" width="120" height="26" rx="8" fill="#E0362C"/></g>`;
const den = (x, y) => `<g filter="url(#ink)"><path d="M${x - 330} ${y + 120} Q${x - 300} ${y - 220} ${x} ${y - 230} Q${x + 300} ${y - 220} ${x + 330} ${y + 120}Z" fill="#fff" stroke="#C6D8EA" stroke-width="5"/><path d="M${x - 210} ${y + 120} Q${x - 200} ${y - 110} ${x} ${y - 120} Q${x + 200} ${y - 110} ${x + 210} ${y + 120}Z" fill="#3A2A22"/></g>`;
exports.night = false;
exports.bg = [[480, 556], [900, 556], [640, 556], [200, 556]];
exports.fg = [[500, 668], [640, 664], [1000, 666], [120, 668]];
exports.bgAt = { 5: [[150, 446], [640, 446]] };
exports.eggs = { nod: { 4: [1060, 556, 0.6], 5: [1180, 446, 0.6], 6: [1100, 556, 0.6], 7: [1200, 572, 0.6], 8: [1255, 560, 0.7] },
  ...V({ bug: { 6: [236, 646, 12] }, at: { snail: [960, 498] } }, {}), on: { easy: 7, hard: 3, snail: 5, mitten: 6, number: 10, acorn: 2, door: 8, hat: 9, moon: 11 }, moon: [200, 110], noMitten: true, noNumber: true,
  hardArt: () => `<g transform="translate(1180 150)" opacity=".95"><path d="M-40 10 q-14 -24 10 -30 q10 -24 36 -12 q26 -10 30 16 q16 14 -4 26Z" fill="#fff"/><circle cx="-18" cy="-18" r="7" fill="#fff"/><circle cx="-6" cy="-24" r="7" fill="#fff"/></g>` };
exports.cover = () => SN({ sun: [560, 90, 24] }) + SC(330, 600, 1.9, sledI(0, 0, -6, 1)) + HP(330, 500, 'sit', 2.3, { noShadow: true, mouth: 'grin', hands: [[-20, -30], [20, -30]] }) + lines(160, 560, 3, 30, 180, 30, '#fff', 5) + EN('burr', 90, 656, 1.1, {}) + EN('reed', 560, 660, 1.2, { flip: true }) + EN('kelp', 630, 664, 1.0, { flip: true });
exports.back = () => SN({ sun: [200, 90, 24] }) + SC(420, 620, 1.4, sledI(0, 0, 0, 1)) + hareW(590, 640, 1.4, true) + EN('burr', 130, 650, 1.5, { mouth: 'grin' }) + EN('reed', 250, 656, 1.5, {}) + EN('kelp', 520, 660, 1.3, { flip: true, armL: [-36, -50] });
exports.spreads = [
  // 1 opening
  () => SN({ sun: [300, 90, 24] }) + SC(1040, 600, 1.7, sledI(0, 0, -4, 1)) + DN(1190, 500, 'stand', 2.3, { flip: true, look: [-3, 2] }) + HP(730, 570, 'crouch', 2.5, { flip: true, look: [-3, 2], mouth: 'o' }) + hareW(540, 640, 1.7)
    + EN('burr', 190, 652, 1.2, { look: [4, 0] }) + EN('reed', 290, 656, 1.2, { look: [4, 0] }) + EN('kelp', 385, 658, 1.2, { look: [4, 0], eyes: 'wide' }) + front(`<g opacity=".95">${fernF(300, 600, 4.2, 3, '#EAF2F8')}</g>`),
  // 2 instinct
  () => SN({ sun: [1150, 80, 0.001], pines: false }) + P(HOPE, 400, 400, 'stand', { s: 2.9, look: [4, 2] }) + P(DEAN, 600, 380, 'stand', { s: 2.9, look: [4, 2] }) + SC(900, 610, 5.2, hareW(0, 0, 1)) + EN('reed', 1200, 620, 1.9, { flip: true, look: [-4, -1], mouth: 'o' }) + talk(1100, 480, 1030, 470, 5),
  // 3 camouflage
  () => SN({ sun: [1150, 80, 24], slope: false, y: 250, pines: false }) + `<rect x="-20" y="250" width="1365" height="460" fill="#fff"/>` + K.snowfall(4, 50) + `<g opacity=".28">${SC(760, 520, 4.0, hareW(0, 0, 1))}</g><g filter="url(#ink)"><path d="M800 318 l6 -22 l8 20Z M836 310 l6 -22 l8 20Z" fill="#3A2A22"/><circle cx="844" cy="396" r="9" fill="#3A2A22"/></g>`
    + EN('kelp', 1050, 560, 1.7, { look: [-4, 0], mouth: 'grin' }),
  // 4 insulation
  () => SN({ sun: [1150, 80, 24] }) + HP(330, 430, 'hold', 3.6, { look: [0, 3], mouth: 'smile', eyes: 'happy', hands: [[-14, -2], [14, -2]] }) + figure('hope', `<g transform="translate(0 110)"><g filter="url(#ink)"><ellipse cx="330" cy="330" rx="34" ry="30" fill="#fff"/><ellipse cx="316" cy="290" rx="9" ry="24" fill="#fff"/><ellipse cx="344" cy="290" rx="9" ry="24" fill="#fff"/><circle cx="318" cy="328" r="4" fill="#2E211B"/><circle cx="342" cy="328" r="4" fill="#2E211B"/><circle cx="330" cy="340" r="4" fill="#F4A6B4"/></g></g>`)
    + zoom(590, 170, 112, fluff(), { from: [350, 450] }) + (LAYERED ? K.glow(520, 580, 76, 84) + EN('kelp', 520, 652, 1.2, { eyes: 'happy', armL: [-20, -30], armR: [20, -30] }) + link(484, 560, 362, 460)
      : K.glow(430, 470, 50, 46) + EN('kelp', 430, 500, 0.7, { noShadow: true, eyes: 'happy' }) + link(420, 470, 350, 450)),
  // 5 hexagon
  () => SN({ sun: [200, 80, 0.001], y: 430, slope: false }) + K.slow(660, 250, 600, 230) + K.snowfall(9, 90) + K.snowflake(660, 250, 150, '#fff', 13) + `<path d="${[0, 1, 2, 3, 4, 5, 6].map(i => `${i ? 'L' : 'M'}${f(660 + Math.cos(i * 1.0472 + 0.5236) * 185)} ${f(250 + Math.sin(i * 1.0472 + 0.5236) * 185)}`).join(' ')}" fill="none" stroke="#FF8A1F" stroke-width="7" stroke-dasharray="14 10" stroke-linejoin="round"/>`
    + EN('burr', 660, 110, 0.95, { noShadow: true, armL: [-56, -30], armR: [56, -30], eyes: 'closed' }),
  // 6 static electricity
  () => SN({ sun: [300, 80, 24] }) + P({ ...DEAN, hat: null }, 360, 440, 'hold', { s: 3.6, mouth: 'grin', eyes: 'wide', hands: [[-10, 4], [34, -10]] }) + (LAYERED ? figure('dean', [-36, -26, -16, -6, 6, 16, 26, 36].map((a, i) => `<path d="M${360 + a} ${f(258 + a * a / 70)} l${f(a * 0.8)} ${-62 + (i % 2) * 12}" stroke="#22140E" stroke-width="9" stroke-linecap="round"/>`).join(''))
      : figure('dean', [-50, -30, -10, 10, 30, 50].map(a => `<path d="M${360 + a} 232 l${a * 0.5} -58" stroke="#22140E" stroke-width="7" stroke-linecap="round"/>`).join(''))) + front(K.sparks(360, 190, 110, 7, 3))
    + figure('dean', `<g filter="url(#ink)"><path d="M470 420 q30 -50 66 0Z" fill="#E4572E"/><rect x="466" y="414" width="76" height="14" rx="6" fill="#fff"/></g>`) + EN('reed', 726, 650, 1.6, { flip: true, eyes: 'wide', mouth: 'o' }) + figure('reed', [-30, -10, 10, 30].map(a => `<path d="M${726 + a} 500 l${a * 0.4} -44" stroke="#4EA052" stroke-width="5" stroke-linecap="round"/>`).join('')) + front(K.sparks(726, 470, 70, 5, 5))
    + `<ellipse cx="500" cy="656" rx="60" ry="14" fill="#fff"/>` + mittenR(500, 640, 1.5, 20),
  // 7 frost
  () => SN({ sun: [300, 80, 24] }) + SC(880, 566, 0.9, sledI(0, 0, 6, 1)) + HP(876, 520, 'sit', 1.1, { noShadow: true }) + lines(790, 560, 3, 22, 180, 20, '#fff', 4) + `<g filter="url(#ink)"><path d="M1345 170 Q1000 230 640 330" fill="none" stroke="#7A5236" stroke-width="22" stroke-linecap="round"/><path d="M1000 232 q-30 -60 -80 -70" fill="none" stroke="#7A5236" stroke-width="12" stroke-linecap="round"/></g>`
    + Array.from({ length: 26 }, (_, i) => { const x = 660 + i * 26, y = 322 - i * 6; return `<path d="M${x} ${y - 10} l-3 -${14 + (i % 3) * 6} M${x + 9} ${y - 12} l4 -${10 + (i % 2) * 8}" stroke="#fff" stroke-width="4" stroke-linecap="round"/>`; }).join('')
    + EN('kelp', 1120, 214, 1.2, { noShadow: true, flip: true, mouth: 'o' }) + `<ellipse cx="1040" cy="170" rx="34" ry="20" fill="#fff" opacity=".7"/>` + K.sp(990, 190, 0.8) + K.sp(950, 160, 0.6) + zoom(330, 230, 135, spiky(), { from: [700, 316] }),
  // 8 inertia
  () => SN({ sun: [1150, 80, 24] }) + `<path d="M120 640 Q300 500 520 640Z" fill="#fff" stroke="#C6D8EA" stroke-width="4"/>` + SC(330, 590, 1.6, sledI(0, 0, 8, 1)) + tag('arrows', `<path d="M420 520 Q700 250 1000 520" fill="none" stroke="#FF8A1F" stroke-width="6" stroke-dasharray="6 16" stroke-linecap="round"/>`) + arrow(980, 496, 1006, 526, '#FF8A1F', 7)
    + P(DEAN, 760, 380, 'cheer', { s: 2.4, rot: 62, noShadow: true, mouth: 'grin', eyes: 'happy' }) + `<path d="M900 660 Q1060 540 1240 660Z" fill="#fff" stroke="#C6D8EA" stroke-width="4"/>` + EN('burr', 560, 470, 0.9, { noShadow: true, rot: 40 }) + EN('reed', 620, 400, 0.9, { noShadow: true, rot: -60 }) + EN('kelp', 500, 430, 0.9, { noShadow: true, rot: 130, eyes: 'wide' }),
  // 9 adaptation
  () => SN({ sun: [1150, 80, 24] }) + bigFoot(220, 360) + shoe(500, 360) + label(360, 380, '=', 70, K.SCI) + EN('reed', 360, 658, 1.0, { look: [0, -4], mouth: 'o' }),
  // 10 migration
  () => SN({ sun: [1180, 90, 24] }) + [[1050, 150], [960, 110], [960, 200], [870, 76], [870, 240], [780, 46], [780, 276], [690, 20], [690, 310], [600, 340]].map(([x, y]) => goose(x, y + V(56, 0), 1.0)).join('') + EN('burr', 600, V(386, 330), 0.6, { noShadow: true, mouth: 'grin' })
    + SC(1000, 620, 1.2, sledI(0, 0, 0, 1)) + HP(970, 570, 'sit', 1.5, { noShadow: true, look: [-2, -4] }) + DN(1040, 566, 'sit', 1.5, { noShadow: true, look: [-2, -4] }),
  // 11 hibernation
  () => SN({ sun: [1150, 300, 0.001] }) + den(330, 520) + `<g filter="url(#ink)">${K.bear(310, 590, 1.9)}</g>` + label(470, 440, 'z', 30, '#fff') + label(510, 400, 'z', 40, '#fff') + label(560, 350, 'Z', 54, '#fff')
    + HP(860, 530, 'walk', 2.1, { flip: true, look: [-3, 0], mouth: 'o' }) + DN(1010, 520, 'walk', 2.1, { flip: true, look: [-3, 0] }) + SC(1180, 620, 1.3, sledI(0, 0, 0, 1)) + `<path d="M1050 560 L1110 606" stroke="#7A4A2A" stroke-width="3"/>` + EN('kelp', 722, 656, 1.4, { eyes: 'closed', mouth: 'o' }),
  // 12 ending
  () => SN({ mode: 'dusk', sun: [0, 0, 0.001] }) + tracks(700, 590, 12) + hareW(V(770, 840), 620, 1.2) + lines(V(720, 790), 600, 3, 16, 180, 16, '#fff', 4) + hareW(V(900, 1000), 610, 2.2, true) + DN(1150, 520, 'walk', 1.5, {}) + HP(1230, 524, 'walk', 1.5, {}) + SC(1060, 556, 0.8, sledI(0, 0, 0, 1))
    + EN('burr', 150, 650, 1.4, { armR: [40, -60] }) + EN('reed', 270, 656, 1.4, { armR: [40, -60], mouth: 'grin' }) + EN('kelp', 385, 658, 1.4, { armR: [40, -60] }),
];
