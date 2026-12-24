// Book 3: The Psy-Ents Go Camping!
const K = require('./sc.js');
const { frontExcept } = require('./layers.js');
const { land, starsS, tree, pineT, bushB, boulder, E, P, zoom, card, talk, arrow, lines, wob, coverOf, rad, label, f, rng, figure, front } = K;
const JUNE = { id: 'june', skin: '#F0C8A0', hair: '#C2542A', style: 'braids', shirt: '#F2C230', pants: '#5B4FB8', shoe: '#E4572E', freckles: true, s: 1.5 };
const MAX = { id: 'max', adult: true, skin: '#F0C8A0', hair: '#A8481F', shirt: '#3F8FB8', pants: '#5A5A66', shoe: '#7A4A2A', hat: 'beanie', hatC: '#E0362C', s: 1.4 };
const tentT = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-96 0 L0 -112 L96 0Z" fill="#E8703A"/><path d="M0 -112 L40 0 L96 0Z" fill="#F29A5A"/><path d="M0 -112 L-20 0 L20 0Z" fill="#4A2A1C"/><path d="M96 0 L130 14 M-96 0 L-130 14" stroke="#EDE3D0" stroke-width="2.4"/><path d="M128 6 l4 16 M-128 6 l-4 16" stroke="#7A4A2A" stroke-width="4" stroke-linecap="round"/></g>`;
const campfire = (x, y, s = 1, low) => { const [gf, gd] = rad([[0, '#FFD27A', low ? 0.35 : 0.6], [1, '#FF9A3D', 0]]); return gd + `<ellipse cx="${x}" cy="${y - 20}" rx="${(low ? 130 : 210) * s}" ry="${(low ? 90 : 150) * s}" fill="${gf}"/><g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-38 6 L32 -8 M-32 -8 L38 6" stroke="#6A4028" stroke-width="13" stroke-linecap="round"/>${low ? `<path d="M-14 -8 Q-10 -22 0 -26 Q12 -20 14 -8Z" fill="#FF8A1F"/><path d="M-6 -8 Q-4 -16 1 -18 Q6 -14 7 -8Z" fill="#FFE066"/>` : `<path d="M-24 -6 Q-30 -40 -6 -58 Q-8 -40 4 -46 Q2 -70 16 -80 Q14 -56 26 -40 Q34 -22 22 -6Z" fill="#FF8A1F"/><path d="M-12 -6 Q-14 -28 0 -40 Q12 -28 12 -6Z" fill="#FFE066"/>`}</g>`; };
const dark = (a = 0.28) => `<rect x="-20" y="-20" width="1365" height="715" fill="#141B3E" opacity="${a}"/>`;
const base = (o = {}) => land({ mode: 'night', y: 548, seed: 3, stars: o.stars || 120 }) + pineT(70, 560, 1.5, '#1F4F48', 1) + pineT(1270, 566, 1.4, '#1F4F48', 5) + tree(600, 566, 0.9, ['#1F4A3C', '#2E6A4E', '#4E8A62'], 3) + pineT(1130, 556, 1, '#1F4F48', 8)
  + (o.tent === false ? '' : tentT(930, 590, 1)) + boulder(1180, 640, 40, 24, 4, '#6A7288') + `<g filter="url(#ink)"><rect x="640" y="640" width="120" height="22" rx="11" fill="#6A4028"/><circle cx="646" cy="651" r="10" fill="#C99A62"/></g>` + campfire(760, 630, 1, o.low);
const LK = { look: [3, -2] };
const maeve = (o = {}) => { const [gf, gd] = rad([[0, '#FFF2B0', o.dim ? 0.3 : 0.65], [1, '#FFF2B0', 0]]); return gd + `<ellipse cx="70" cy="560" rx="${o.dim ? 60 : 120}" ry="${o.dim ? 70 : 150}" fill="${gf}"/>` + (o.dot ? '' : E('maeve', 70, 628, 1.15, { ...LK, ...o })); };
const ents = (o = {}) => maeve(o.maeve || {}) + E('twig', 190, 640, 1.3, { ...LK, ...(o.all || {}), ...(o.twig || {}) }) + E('reed', 300, 648, 1.3, { ...LK, ...(o.all || {}), ...(o.reed || {}) }) + (o.noMaple ? '' : E('maple', 405, 652, 1.3, { ...LK, ...(o.all || {}), ...(o.maple || {}) }));
const kids = (o = {}) => P(MAX, 1080, 628, o.max || 'sit', { look: [-3, -1], ...(o.maxO || {}) }) + P(JUNE, 600, 630, o.june || 'sit', { look: [3, -1], ...(o.juneO || {}) });
const moonBig = (r = 100) => `<circle r="${r + 30}" fill="#141B3E"/><circle r="${r}" fill="#EDE9D6"/>` + [[-40, -30, 22], [30, 20, 30], [-20, 46, 14], [50, -44, 12], [-64, 16, 10], [6, -62, 9], [66, 56, 8]].map(([x, y, c]) => `<circle cx="${x}" cy="${y}" r="${c}" fill="#CFCAB6"/><path d="M${x - c} ${y} a${c} ${c} 0 0 1 ${2 * c} 0" fill="none" stroke="#A8A28C" stroke-width="3"/>`).join('');
const cone = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})" filter="url(#ink)"><ellipse cx="0" cy="0" rx="13" ry="20" fill="#8A5A36"/>${[-12, -4, 4, 12].map((yy, i) => `<path d="M-11 ${yy} q5 6 11 0 q6 6 11 0" fill="none" stroke="#5A3820" stroke-width="2.4"/>`).join('')}</g>`;
const { leafP, see, win, link, cloudC, lin, grassTuft, sand, pondW, skyS, sunS } = K;
// ---- version 3 staging ----
const N = (y = 548, o = {}) => land({ mode: 'night', y, seed: o.seed || 3, stars: o.stars || 130 }) + (o.trees === false ? '' : pineT(70, y + 12, 1.5, '#1F4F48', 1) + pineT(1270, y + 18, 1.4, '#1F4F48', 5));
const space = (n = 220) => `<rect x="-20" y="-20" width="1365" height="715" fill="#141B3E"/>` + starsS(9, n, 675);
const J = (x, y, pose, s, o = {}) => P(JUNE, x, y, pose, { s, ...o });
const M = (x, y, pose, s, o = {}) => P(MAX, x, y, pose, { s, ...o });
const halo = (x, y, rx, ry, c = '#FFF2B0', a = 0.6) => { const [gf, gd] = rad([[0, c, a], [1, c, 0]]); return gd + `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${gf}"/>`; };
const fly = (x, y, s = 1) => halo(x, y, 26 * s, 26 * s, '#E8FF8A', 0.9) + `<circle cx="${x}" cy="${y}" r="${4 * s}" fill="#F4FFB0"/>`;
const blanket = (x, y, w, h, c = '#D94F6A') => `<g filter="url(#ink)"><path d="M${x - w / 2} ${y} Q${x} ${y - h * 0.5} ${x + w / 2} ${y} L${x + w / 2 + 14} ${y + h} L${x - w / 2 - 14} ${y + h}Z" fill="${c}"/><path d="M${x - w / 2 + 10} ${y + h * 0.45} L${x + w / 2 - 6} ${y + h * 0.45}" stroke="#FFD9A0" stroke-width="6"/></g>`;
const bigLog = (x, y) => `<g filter="url(#ink)"><rect x="${x - 330}" y="${y - 70}" width="640" height="140" rx="70" fill="#6A4A30"/><path d="M${x - 260} ${y - 40} l120 6 M${x - 120} ${y + 30} l150 -8 M${x + 20} ${y - 46} l110 10" stroke="#4A3220" stroke-width="5" stroke-linecap="round"/><ellipse cx="${x + 300}" cy="${y}" rx="46" ry="70" fill="#B9905E"/><ellipse cx="${x + 300}" cy="${y}" rx="30" ry="52" fill="#2A1C14"/><path d="M${x - 200} ${y - 70} q10 -18 24 0 M${x - 60} ${y - 70} q14 -22 30 0" fill="#C96A4A"/><path d="M${x + 100} ${y + 66} q-20 20 -50 14 M${x - 280} ${y + 60} q-10 16 -40 16" stroke="#4A3220" stroke-width="8" stroke-linecap="round" fill="none"/></g>`;
const soil = () => `<rect x="-140" y="-140" width="280" height="280" fill="#5A3E2A"/>` + Array.from({ length: 26 }, (_, i) => `<circle cx="${-110 + (i * 53) % 220}" cy="${-110 + (i * 97) % 220}" r="${4 + (i % 4) * 2}" fill="${['#7A5A3C', '#3F2A1C', '#8A6A48'][i % 3]}"/>`).join('') + `<path d="M-120 -30 q40 -30 80 0 t80 0 t80 0 M-110 50 q50 30 100 0 t110 10" stroke="#F4EAD8" stroke-width="3" fill="none"/><path d="M-40 -30 l-6 30 M40 -30 l10 34 M-10 50 l-4 -30" stroke="#F4EAD8" stroke-width="2"/>` + K.beetle(-50, -70, 1.5) + K.beetle(54, 10, 1.3, '#2F8A5A') + K.beetle(-30, 84, 1.1, '#B5553A');
const orbits = () => `<rect x="-170" y="-115" width="340" height="230" fill="#1B2A52"/><circle r="22" fill="#FFD23F"/>` + [[48, '#C9A27A', 5, 30], [78, '#4BA3E3', 8, 200], [112, '#E0623C', 7, 120], [150, '#E8C68A', 13, 320]].map(([r, c, pr, a]) => `<ellipse rx="${r}" ry="${r * 0.62}" fill="none" stroke="#8FA3D9" stroke-width="1.6"/><circle cx="${f(Math.cos(a / 57.3) * r)}" cy="${f(Math.sin(a / 57.3) * r * 0.62)}" r="${pr}" fill="${c}"/>`).join('');
const BEAR = [[620, 150], [700, 120], [790, 140], [860, 190], [960, 180], [1040, 230], [1010, 310], [900, 300], [860, 190]];
const milky = () => { const r = rng(4); let g = `<g transform="rotate(-18 662 300)"><ellipse cx="662" cy="300" rx="760" ry="120" fill="#B9C6FF" opacity=".18"/><ellipse cx="662" cy="300" rx="700" ry="60" fill="#E8E0FF" opacity=".22"/><ellipse cx="662" cy="300" rx="560" ry="22" fill="#FFF6E0" opacity=".25"/>`; for (let i = 0; i < 260; i++) { const x = -60 + r() * 1440, y = 300 + (r() - 0.5) * (r() * 220); g += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(0.8 + r() * 2.2)}" fill="${['#fff', '#FFE9B0', '#CFE0FF'][i % 3]}" opacity="${f(0.5 + r() * 0.5)}"/>`; } return g + '</g>'; };
const boot = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-22 -70 L20 -70 L22 -22 Q56 -18 58 0 L-24 0Z" fill="#E4572E"/><rect x="-26" y="-2" width="88" height="10" rx="4" fill="#3A2A22"/><path d="M-22 -58 L20 -58" stroke="#FFD23F" stroke-width="5"/></g>`;
exports.night = true; exports.backNight = true;
exports.bg = [[480, 556], [1010, 556], [330, 552], [1220, 560]];
exports.fg = [[500, 664], [880, 664], [1000, 656], [1240, 668]];
exports.fgAt = { 3: [[80, 640], [300, 650], [640, 655]], 7: [[640, 650], [200, 655], [520, 660]], 11: [[80, 600], [600, 600], [640, 560]] };
exports.bgAt = { 3: [[200, 640], [500, 650]], 6: [[200, 440], [700, 440]], 7: [[560, 606], [100, 606]], 11: [[100, 560], [640, 610]] };
exports.eggs = { nod: { 2: [1262, 566, 0.6], 4: [1215, 566, 0.6], 5: [1130, 562, 0.7], 6: [1150, 440, 0.6], 10: [1090, 566, 0.7] },
  on: { easy: 2, hard: 7, snail: 6, mitten: 5, number: 4, acorn: 8, door: 9, hat: 10, moon: 9 }, noMoon: true, noNumber: true,
  at: { easy: [520, 600], hat: [860, 650], door: [1210, 600] },
  hardArt: () => `<g opacity=".9">${[[0, 0], [22, -8], [40, 6], [58, -4], [20, 14], [44, 22]].map(([x, y]) => `<circle cx="${250 + x}" cy="${130 + y}" r="2.6" fill="#FFF6C9"/>`).join('')}<path d="M250 130 L272 122 L290 136 L308 126 M272 122 L270 144 L294 152" stroke="#C9D6FF" stroke-width="1" fill="none"/></g>` };
exports.cover = () => N() + tentT(300, 610, 1.5) + campfire(560, 640, 1.1) + J(480, 590, 'sit', 2.3, { look: [3, -1] }) + E('twig', 80, 650, 1.2, {}) + E('reed', 610, 656, 1.2, { flip: true }) + E('maple', 300, 380, 1.0, { noShadow: true, rot: -8 });
exports.back = () => N() + campfire(380, 630, 1, true) + halo(160, 560, 130, 150) + E('maeve', 160, 630, 1.6, { eyes: 'happy' }) + E('twig', 290, 640, 1.5, {}) + E('reed', 470, 640, 1.5, { flip: true }) + E('maple', 580, 644, 1.5, { flip: true, mouth: 'grin' });
exports.spreads = [
  // 1 opening
  () => N() + tree(1180, 566, 1.0, ['#1F4A3C', '#2E6A4E', '#4E8A62'], 3) + halo(1120, 520, 110, 140) + E('maeve', 1105, 590, 1.2, { look: [-3, 0] }) + tree(1180, 566, 0.0001) + tentT(250, 610, 1.6) + campfire(560, 640, 1.2, true)
    + M(880, 590, 'sit', 2.3, { look: [-3, -1] }) + J(740, 596, 'sit', 2.3, { look: [-3, 1] }) + front(blanket(745, 606, 130, 44)) + boot(445, 660, 1.1) + E('twig', 440, 590, 0.9, { noShadow: true, look: [3, 0] }) + boot(445, 660, 0.0001),
  // 2 dome
  () => N() + tentT(900, 640, 2.9) + [0, 1, 2].map(i => `<path d="M${470 + i * 40} ${330 - i * 46} Q900 ${150 - i * 60} ${1300 - i * 30} ${330 - i * 46}" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity=".75" stroke-dasharray="90 26"/>`).join('') + arrow(1260, 300, 1310, 350, '#fff', 7)
    + E('maple', 900, 322, 1.3, { noShadow: true, rot: 12, eyes: 'wide', mouth: 'grin', armL: [-44, -40], armR: [40, -30] }) + lines(960, 270, 3, 26, 0, 30, '#fff', 4),
  // 3 rotation
  () => space(160) + halo(40, 380, 420, 420, '#FFE9A0', 0.55) + K.earth(700, 370, 235) + `<path d="M700 135 A235 235 0 0 1 700 605 A80 235 0 0 0 700 135Z" fill="#0B1030" opacity=".62"/>` + `<g transform="translate(850 300) rotate(60)">${tentT(0, 0, 0.22)}</g>`
    + `<path d="M470 560 Q700 690 930 560" fill="none" stroke="#FF8A1F" stroke-width="9" stroke-linecap="round"/>` + arrow(900, 580, 946, 548, '#FF8A1F', 9)
    + J(1150, 600, 'sit', 1.6, { look: [-3, -2] }) + M(1245, 596, 'sit', 1.6, { look: [-3, -2] }) + frontExcept(`<ellipse cx="1190" cy="640" rx="150" ry="16" fill="#2F6A4E"/>`, 1000, 600, 80, 60) + E('twig', 1040, 640, 1.0, { look: [-3, -3] }),
  // 4 nocturnal
  () => N() + `<g filter="url(#ink)"><path d="M1345 330 Q1000 350 700 400 L704 426 Q1000 384 1345 372Z" fill="#4A3220"/><path d="M860 392 q-30 -60 -70 -70" stroke="#4A3220" stroke-width="10" fill="none" stroke-linecap="round"/></g>` + K.owl(1040, 280, 3.2) + E('reed', 800, 398, 1.4, { noShadow: true, look: [4, -2], mouth: 'grin', armR: [40, -50] }) + talk(850, 300, 940, 270, 5)
    + J(730, 560, 'stand', 2.7, { look: [2, -4], mouth: 'o', hands: [[-10, 4], [14, -30]] }),
  // 5 decompose
  () => N() + bigLog(640, 590) + E('twig', 940, 622, 1.0, { noShadow: true, look: [-3, 0], mouth: 'grin' }) + J(200, 590, 'crouch', 2.6, { look: [3, 1], hands: [[-10, 4], [24, -6]] }) + figure('june', `<path d="M262 574 L370 548" stroke="#C99A62" stroke-width="7" stroke-linecap="round"/>`)
    + zoom(330, 250, 135, soil(), { from: [420, 540] }),
  // 6 bioluminescence
  () => N(430, { trees: false }) + J(420, 330, 'hold', 3.4, { look: [2, -1], mouth: 'o', hands: [[-26, -18], [26, -22]] }) + halo(900, 330, 190, 210, '#C9A6F5', 0.7) + E('maeve', 900, 440, 2.0, { eyes: 'happy', mouth: 'grin', armL: [-40, -60], armR: [40, -60] })
    + [[250, 200], [330, 120], [520, 150], [600, 250], [690, 120], [760, 330], [1040, 180], [1130, 300], [1220, 150], [180, 330], [640, 400], [1080, 400]].map(([x, y], i) => fly(x, y, 0.7 + (i % 3) * 0.25)).join(''),
  // 7 constellation
  () => N(600, { stars: 200 }) + `<path d="M${BEAR.map(p => p.join(' ')).join(' L')}" fill="none" stroke="#C9D6FF" stroke-width="2.4"/><path d="M1040 230 L1100 250 M900 300 L880 370 M1010 310 L1020 380 M620 150 L570 190" stroke="#C9D6FF" stroke-width="2.4"/>` + BEAR.concat([[1100, 250], [880, 370], [1020, 380], [570, 190]]).map(([x, y]) => K.sp(x, y, 0.8, '#FFF6C9')).join('')
    + E('maple', 380, 210, 1.4, { noShadow: true, rot: -14, mouth: 'grin', armL: [-50, -30], armR: [50, -30] }) + lines(300, 250, 3, 30, 160, 34, '#fff', 4)
    + P(JUNE, 330, 620, 'point', { s: 2.4, rot: -90, noShadow: true, hands: [[-12, 4], [34, -30]], look: [0, -3] }) + front(`<ellipse cx="330" cy="650" rx="190" ry="14" fill="#1F4A3C" opacity=".6"/>`),
  // 8 planet
  () => N(580, { stars: 150 }) + halo(900, 170, 60, 60, '#FFE9A0', 0.9) + `<circle cx="900" cy="170" r="9" fill="#FFF3C4"/>` + arrow(1000, 240, 928, 190, '#FF8A1F', 6) + card(1050, 400, 340, 230, orbits())
    + J(330, 590, 'sit', 2.7, { look: [3, -3], hands: [[-10, 4], [30, -34]] }) + E('reed', 500, 640, 1.4, { look: [3, -3] }) + E('twig', 600, 644, 1.4, { look: [3, -3] }) + front(blanket(470, 644, 430, 40)),
  // 9 moon phases
  () => N(560) + [0, 1, 2, 3, 4, 5, 6].map(i => { const x = 180 + i * 162, y = 250 - Math.sin(i / 6 * Math.PI) * 130, ph = [0.0, 0.25, 0.55, 1, 0.55, 0.25, 0.0][i]; return i < 4 ? K.moon(x, y, 38, ph) : `<g transform="translate(${2 * x} 0) scale(-1 1)">${K.moon(x, y, 38, ph)}</g>`; }).join('') + `<path d="M180 320 Q660 120 1150 320" fill="none" stroke="#C9D6FF" stroke-width="2" stroke-dasharray="4 12"/>`
    + J(980, 590, 'point', 2.2, { hands: [[-12, 4], [-30, -34]], look: [-3, -3] }) + M(1110, 580, 'stand', 2.2, { look: [-3, -3] }) + E('reed', 740, 640, 1.3, { look: [0, -4] }) + E('twig', 830, 644, 1.3, { look: [0, -4] }),
  // 10 telescope
  () => N() + `<g filter="url(#ink)">${K.telescope(700, 470, 2.3)}</g>` + J(840, 560, 'stand', 2.6, { flip: true, look: [-3, -1], hands: [[-10, 4], [26, -20]] }) + E('maple', 590, 395, 0.9, { noShadow: true, flip: true, eyes: 'wide', rot: -20 })
    + zoom(300, 250, 150, moonBig(104), { from: [590, 400] }),
  // 11 galaxy
  () => N(610, { stars: 120, trees: false }) + milky() + P(JUNE, 200, 636, 'stand', { s: 1.4, rot: -90, noShadow: true }) + P(MAX, 400, 636, 'stand', { s: 1.4, rot: -90, noShadow: true })
    + E('twig', 500, 650, 0.9, { look: [0, -4] }) + E('reed', 562, 652, 0.9, { look: [0, -4] }) + E('maple', 622, 650, 0.9, { look: [0, -4] }) + halo(70, 620, 50, 60) + E('maeve', 70, 652, 0.9, { look: [0, -4] }),
  // 12 ending
  () => N() + tentT(1130, 600, 1.2) + P(JUNE, 330, 624, 'stand', { s: 2.2, rot: -90, noShadow: true, eyes: 'closed' }) + front(blanket(380, 606, 210, 50)) + campfire(700, 640, 1.1, true) + wob(700, 520, 4, 70, '#C9D0E0', 5)
    + M(860, 580, 'hold', 2.3, { flip: true, look: [-2, 2], hands: [[-10, 4], [30, -8]] }) + figure('max', `<g filter="url(#ink)"><path d="M770 548 l-34 -8 l-6 34 l30 6Z" fill="#3BA7F0"/></g>`) + [[726, 590], [716, 610], [736, 606]].map(([x, y]) => K.drop(x, y, 0.5)).join('')
    + `<g filter="url(#ink)"><path d="M960 660 Q950 610 985 606 Q1020 610 1010 660Z" fill="#3C3C4A"/><path d="M975 606 q10 -18 20 0" fill="none" stroke="#FFD23F" stroke-width="4"/></g>` + halo(560, 470, 46, 46, '#C9A6F5', 0.9) + `<circle cx="560" cy="470" r="7" fill="#F4E9FF"/>`,
];
