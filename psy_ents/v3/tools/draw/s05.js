// Book 5: The Psy-Ents Go Storm Chasing!
const K = require('./sc.js');
const { tag } = require('./layers.js');
const { land, tree, bushB, E, P, zoom, card, talk, arrow, lines, wob, coverOf, label, lin, rng, f, cloudC, figure, front } = K;
const JACK = { id: 'jack', skin: '#F0C8A0', hair: '#E0B040', shirt: '#3FA65B', stripe: '#BFE8A0', pants: '#5B4FB8', shorts: true, shoe: '#E4572E', s: 1.4 };
const MAY = { id: 'may', skin: '#F0C8A0', hair: '#C99A30', style: 'pony', shirt: '#FFD23F', pants: '#E0457B', shoe: '#3B6FD6', s: 1.65 };
const DAD = { id: 'dad', adult: true, skin: '#F0C8A0', hair: '#7A5A2A', shirt: '#3B6FD6', pants: '#8A7A5A', shoe: '#5A3A22', glasses: true, s: 1.45 };
const hill = (c = '#74C25A') => { const [gf, gd] = lin([[0, K.mix(c, '#E8F5A8', 0.3)], [1, K.shade(c, 0.7)]], 0, 0, 0, 1); return gd + `<path d="M-20 650 Q300 520 760 532 Q1120 540 1345 610 L1345 700 L-20 700Z" fill="${gf}"/>` + Array.from({ length: 60 }, (_, i) => K.grassTuft(20 + (i * 211) % 1300, 590 + (i * 53) % 90, 0.7 + (i % 4) * 0.2, i, K.shade(c, 0.8))).join(''); };
const blanket = (x, y) => `<g filter="url(#ink)"><path d="M${x - 110} ${y} L${x + 90} ${y - 12} L${x + 130} ${y + 34} L${x - 90} ${y + 48}Z" fill="#E0362C"/><path d="M${x - 60} ${y - 3} L${x - 36} ${y + 45} M${x - 10} ${y - 6} L${x + 20} ${y + 41} M${x + 40} ${y - 9} L${x + 76} ${y + 37} M${x - 104} ${y + 16} L${x + 104} ${y + 4} M${x - 96} ${y + 32} L${x + 118} ${y + 20}" stroke="#fff" stroke-width="4" opacity=".8"/><path d="M${x + 30} ${y - 4} l34 -2 l4 -22 l-42 2Z" fill="#C99A62"/><path d="M${x + 34} ${y - 26} q18 -22 36 -2" fill="none" stroke="#A87A42" stroke-width="4"/></g>`;
const big = (x, y, s = 1, c = '#5E6A84') => `<g filter="url(#b2)">${K.darkCloud(x, y, s, c)}${K.darkCloud(x - 40 * s, y - 46 * s, s * 0.8, K.shade(c, 1.12))}${K.darkCloud(x + 50 * s, y - 70 * s, s * 0.6, K.shade(c, 1.25))}</g>`;
const base = (o = {}) => land({ mode: o.mode || 'day', y: 500, seed: 5, sun: o.mode ? false : [300, 90, 26], ...(o.mode === 'storm' ? {} : {}) }) + (o.cloud === false ? '' : big(...(o.cloud || [1180, 300, 0.9]))) + (o.far || '') + hill(o.mode === 'storm' ? '#5EA85A' : '#74C25A') + tree(170, 606, 1.25, undefined, 4) + blanket(980, 600);
const LK = { look: [4, -2] };
const ents = (o = {}) => E('rowan', 300, 630, 1.15, { ...LK, ...(o.all || {}), ...(o.rowan || {}) }) + (o.noMaple ? '' : E('maple', 400, 646, 1.3, { ...LK, ...(o.all || {}), ...(o.maple || {}) })) + E('reed', 500, 654, 1.3, { ...LK, ...(o.all || {}), ...(o.reed || {}) }) + (o.noPip ? '' : E('pip', 590, 660, 1.3, { ...LK, ...(o.all || {}), ...(o.pip || {}) }));
const fam = (o = {}) => P(DAD, 1140, 560, o.dad || 'stand', { look: [3, -2], ...(o.dadO || {}) }) + P(MAY, 860, 566, o.may || 'stand', { look: [3, -2], ...(o.mayO || {}) }) + P(JACK, 760, 586, o.jack || 'stand', { look: [3, -2], ...(o.jackO || {}) });
const tarp = () => `<g filter="url(#ink)"><path d="M720 470 L720 630 M1230 452 L1230 620" stroke="#8A6A46" stroke-width="7"/><path d="M700 474 Q980 420 1250 452 L1270 480 Q980 452 690 500Z" fill="#3B8FE0"/></g>` + [[800, 448], [900, 436], [1040, 432], [1150, 440]].map(([x, y]) => `<ellipse cx="${x}" cy="${y}" rx="6" ry="4" fill="#DDF3FF" stroke="#fff"/>`).join('');
const under = (o = {}) => tarp() + P(DAD, 1140, 600, 'sit', { look: [3, -3], ...(o.dadO || {}) }) + P(MAY, 880, 606, 'sit', { look: [3, -3], ...(o.mayO || {}) }) + P(JACK, 780, 610, 'sit', { look: [3, -3], ...(o.jackO || {}) });
const dry = (o = {}) => ents(o) + K.bubble(440, 590, 190);
const rainAll = (n = 150, s = 4) => K.rain(s, n, 0, 1325, 220, 640);
const { leafP, see, win, link, starsS, rad, pineT, boulder, grassTuft, sand, pondW, skyS, sunS } = K;
// ---- version 3 staging ----
const B = (o = {}) => land({ mode: o.mode || 'day', y: 500, seed: 5, sun: o.mode ? false : (o.sun || [300, 90, 26]) }) + (o.far || '') + hill(o.mode === 'storm' ? '#5EA85A' : '#74C25A');
const SC = (x, y, s, g) => `<g transform="translate(${x} ${y}) scale(${s})">${g}</g>`;
const JK = (x, y, pose, s, o = {}) => P(JACK, x, y, pose, { s, ...o });
const MY = (x, y, pose, s, o = {}) => P(MAY, x, y, pose, { s, ...o });
const DD = (x, y, pose, s, o = {}) => P(DAD, x, y, pose, { s, ...o });
const basket = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-60 -50 L60 -50 L50 0 L-50 0Z" fill="#C99A62"/><path d="M-56 -34 L56 -34 M-52 -16 L52 -16" stroke="#A87A42" stroke-width="4"/><rect x="-66" y="-60" width="132" height="14" rx="5" fill="#B5894E"/></g>`;
const cupP = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-22 -50 L22 -50 L16 0 L-16 0Z" fill="#3BA7F0"/><ellipse cx="0" cy="-50" rx="22" ry="6" fill="#1F7FC4"/></g>`;
const loaf = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-60 0 Q-70 -44 -30 -46 L30 -46 Q70 -44 60 0Z" fill="#D9A05A"/><path d="M-30 -44 l10 16 M0 -46 l10 16 M30 -44 l10 16" stroke="#A8702E" stroke-width="4"/></g>`;
const think = (x, y) => `<g filter="url(#ink)"><ellipse cx="${x}" cy="${y}" rx="190" ry="96" fill="#fff"/><circle cx="${x - 170}" cy="${y + 100}" r="20" fill="#fff"/><circle cx="${x - 205}" cy="${y + 140}" r="11" fill="#fff"/></g>` + SC(x - 110, y + 10, 0.42, K.darkCloud(0, 0, 1)) + `<g transform="translate(${x} ${y})"><circle r="38" fill="#FFF8E7" stroke="#3A2A22" stroke-width="5"/><path d="M0 0 L0 -24 M0 0 L16 10" stroke="#E4572E" stroke-width="5" stroke-linecap="round"/></g>` + K.drop(x + 110, y + 4, 1.3) + arrow(x - 62, y, x - 44, y, '#FF8A1F', 5) + arrow(x + 46, y, x + 66, y, '#FF8A1F', 5);
const radio = (x, y) => `<g filter="url(#ink)"><rect x="${x - 60}" y="${y - 40}" width="120" height="80" rx="12" fill="#E0362C"/><circle cx="${x - 22}" cy="${y}" r="24" fill="#3C3C4A"/><circle cx="${x + 34}" cy="${y - 12}" r="9" fill="#FFD23F"/><path d="M${x + 44} ${y - 40} L${x + 96} ${y - 190}" stroke="#C9C9D2" stroke-width="6" stroke-linecap="round"/><circle cx="${x + 96}" cy="${y - 190}" r="6" fill="#C9C9D2"/></g>`;
const tower = (x, y, h = 150) => `<g filter="url(#ink)" stroke="#8C8C96" stroke-width="4" fill="none"><path d="M${x - 22} ${y} L${x} ${y - h} L${x + 22} ${y} M${x - 15} ${y - h * 0.3} L${x + 15} ${y - h * 0.3} M${x - 9} ${y - h * 0.6} L${x + 9} ${y - h * 0.6}"/></g><circle cx="${x}" cy="${y - h}" r="6" fill="#E0362C"/>`;
const dots = () => `<rect x="-160" y="-95" width="320" height="190" fill="#FFF8E7"/><rect x="-150" y="-85" width="140" height="170" fill="#BFE0FF"/><rect x="10" y="-85" width="140" height="170" fill="#FFD0C4"/>` + Array.from({ length: 36 }, (_, i) => `<circle cx="${-136 + (i % 6) * 22}" cy="${-70 + Math.floor(i / 6) * 26}" r="8" fill="#3B6FD6"/>`).join('') + Array.from({ length: 9 }, (_, i) => `<circle cx="${34 + (i % 3) * 46}" cy="${-56 + Math.floor(i / 3) * 54}" r="8" fill="#E0362C"/>`).join('');
const cloudIn = () => { const r = rng(7); let g = `<rect x="-20" y="-20" width="1365" height="715" fill="#AEB8CC"/>`; for (let i = 0; i < 16; i++) g += `<ellipse cx="${f(r() * 1325)}" cy="${f(r() * 675)}" rx="${f(160 + r() * 160)}" ry="${f(70 + r() * 70)}" fill="#fff" opacity=".35"/>`; for (let i = 0; i < 420; i++) g += `<circle cx="${f(r() * 1325)}" cy="${f(r() * 675)}" r="${f(1.5 + r() * 3)}" fill="#EAF6FF" stroke="#7FA6D0" stroke-width=".8"/>`; return g; };
const mini = (inner) => `<rect x="-65" y="-55" width="130" height="110" fill="#DDEBF7"/>` + inner;
const pad = () => `<g transform="translate(330 350) rotate(-5)" filter="url(#ink)"><rect x="-250" y="-220" width="500" height="440" rx="10" fill="#FFF8E7" stroke="#C9A870" stroke-width="5"/>${[-150, -90, -30, 30, 90, 150].map(y => `<path d="M-220 ${y} L220 ${y}" stroke="#BFD6EA" stroke-width="2"/>`).join('')}<g stroke="#3A2A22" stroke-width="9" stroke-linecap="round"><path d="M-180 -150 l0 80 M-150 -150 l0 80 M-120 -150 l0 80 M-90 -150 l0 80 M-200 -80 L-70 -140"/><path d="M-180 10 l0 80 M-150 10 l0 80 M-120 10 l0 80"/></g><text x="60" y="-80" font-family="Fredoka" font-size="90" font-weight="700" fill="#E4572E">5</text><text x="60" y="80" font-family="Fredoka" font-size="90" font-weight="700" fill="#E4572E">3</text>${[-180, -120, -60, 0, 60, 120, 180].map(x => `<circle cx="${x}" cy="-205" r="7" fill="#8C8C96"/>`).join('')}</g>`;
const town = (x, y) => [0, 1, 2, 3].map(i => SC(x + i * 46, y, 0.22 + (i % 2) * 0.05, K.house(0, 0, 1, {}))).join('');
const post = (x, y, h) => `<g filter="url(#ink)"><rect x="${x - 13}" y="${y - h}" width="26" height="${h}" rx="5" fill="#8A6A46"/></g>`;
exports.night = (i) => (i === 7 || i === 9) ? false : false;
exports.bg = [[480, 540], [1010, 548], [640, 536], [200, 590]];
exports.fg = [[500, 664], [640, 660], [1000, 662], [120, 668]];
exports.bgAt = { 6: [[1010, 380], [1090, 380]] };
exports.fgAt = { 6: [[150, 150], [1200, 150], [640, 420]] };
exports.eggs = { nod: { 4: [860, 538, 0.6], 5: [1120, 552, 0.6], 9: [690, 536, 0.5], 10: [1225, 566, 0.6], 11: [620, 536, 0.6] },
  on: { easy: 2, hard: 8, snail: 10, mitten: 3, number: 11, acorn: 5, door: 12, hat: 1, moon: 7 }, at: { hat: [1240, 600] },
  hardArt: () => `<g transform="translate(120 150)" opacity=".95"><path d="M-40 10 q-14 -24 10 -30 q10 -24 36 -12 q26 -10 30 16 q16 14 -4 26Z" fill="#fff"/><circle cx="-18" cy="-18" r="7" fill="#fff"/><circle cx="-6" cy="-24" r="7" fill="#fff"/></g>` };
exports.cover = () => B({ sun: [560, 80, 26] }) + big(140, 190, 0.6) + SC(340, 590, 1.3, blanket(0, 0)) + MY(330, 480, 'point', 2.3, { hands: [[-12, 4], [-34, -24]], look: [-3, -2] }) + E('rowan', 80, 650, 1.2, {}) + E('maple', 560, 420, 1.0, { noShadow: true, rot: -8 }) + E('reed', 580, 660, 1.2, { flip: true }) + E('pip', 490, 664, 1.0, {});
exports.back = () => B({ sun: [200, 90, 26] }) + K.rainbow(420, 560, 260) + hill() + E('rowan', 140, 640, 1.5, { eyes: 'happy' }) + E('maple', 270, 650, 1.5, {}) + E('reed', 390, 654, 1.5, { mouth: 'grin' }) + E('pip', 500, 660, 1.5, { armL: [-36, -50] });
exports.spreads = [
  // 1 opening
  () => B({ sun: [700, 80, 26] }) + big(1190, 250, 0.7) + SC(900, 560, 2.1, blanket(0, 0)) + JK(1150, 500, 'sit', 2.2, { look: [3, -3] }) + cupP(760, 610, 1.6) + E('pip', 760, 548, 0.9, { noShadow: true, mouth: 'grin', armL: [-36, -50] }) + cupP(760, 610, 0.0001)
    + loaf(900, 640, 1.3) + E('reed', 900, 584, 1.2, { noShadow: true }) + E('rowan', 1262, 642, 1.35, { look: [-4, -3], flip: true }),
  // 2 forecast
  () => B({ sun: [300, 300, 0.001] }) + big(1230, 330, 0.8) + basket(780, 650, 1.8) + MY(780, 440, 'point', 2.7, { hands: [[-12, 4], [16, -46]], look: [3, -2] }) + E('maple', 842, 335, 0.7, { noShadow: true, armR: [20, -70], look: [3, -2] }) + tag('diagram', think(1040, 150)),
  // 3 humidity
  () => B({ sun: [1150, 90, 30] }) + JK(330, 400, 'hold', 4.3, { mouth: 'o', eyes: 'closed', hands: [[-14, -6], [14, -6]] }) + [[120, 150], [220, 90], [470, 120], [560, 220], [90, 330], [590, 400], [640, 130], [520, 520], [140, 520], [700, 300], [760, 180]].map(([x, y], i) => K.drop(x, y, 0.35 + (i % 3) * 0.12)).join('')
    + wob(250, 190, 3, 40, '#fff', 4) + wob(400, 180, 3, 40, '#fff', 4) + E('reed', 620, 650, 1.6, { flip: true, eyes: 'closed', mouth: 'o', armL: [-50, -50] }) + K.leafP(690, 560, 30, 30, '#5DB85B'),
  // 4 antenna
  () => B({ sun: [200, 90, 26] }) + tower(1150, 520, 170) + [60, 110, 160, 210].map(r => `<path d="M${1150 - r} ${350 + r * 0.5} A${r} ${r} 0 0 1 ${1150 - r} ${350 - r * 0.5}" fill="none" stroke="#FF8A1F" stroke-width="5" stroke-linecap="round" opacity="${f(1 - r / 300)}"/>`).join('')
    + DD(330, 430, 'pointUp', 3.0, { look: [3, -3], mouth: 'grin' }) + figure('dad', radio(455, 250)) + E('pip', 556, 96, 0.7, { noShadow: true, rot: 160, mouth: 'grin', armL: [-10, -64], armR: [10, -64] }),
  // 5 density
  () => B({ sun: [200, 300, 0.001] }) + `<path d="M-20 660 L760 660 Q520 430 -20 380Z" fill="#3B8FE0" opacity=".45"/><path d="M660 640 Q820 420 1345 300 L1345 110 Q820 200 600 480Z" fill="#E0362C" opacity=".3"/>` + arrow(200, 560, 560, 600, '#1F5FB8', 12) + arrow(760, 470, 900, 300, '#C0392B', 12) + arrow(940, 420, 1090, 290, '#C0392B', 12)
    + [[640, 430, 20], [730, 360, -30], [560, 330, 50], [820, 250, 10]].map(([x, y, r]) => `<rect x="${x - 16}" y="${y - 16}" width="32" height="32" fill="#fff" stroke="#C9C9D2" stroke-width="2" transform="rotate(${r} ${x} ${y})"/>`).join('') + card(330, 190, 330, 200, dots())
    + MY(1000, 520, 'up', 2.0, { look: [-3, -3], mouth: 'o' }),
  // 6 condensation
  () => cloudIn() + `<defs><clipPath id="gap5"><ellipse cx="1050" cy="330" rx="170" ry="110"/></clipPath></defs><g clip-path="url(#gap5)"><rect x="850" y="200" width="400" height="260" fill="#BFE6F7"/><path d="M850 400 Q1050 300 1250 400 L1250 470 L850 470Z" fill="#74C25A"/><rect x="1020" y="352" width="46" height="14" fill="#E0362C" transform="rotate(-6 1040 360)"/></g><ellipse cx="1050" cy="330" rx="170" ry="110" fill="none" stroke="#fff" stroke-width="16" opacity=".7"/>`
    + E('maple', 480, 330, 2.1, { noShadow: true, rot: -10, mouth: 'grin', armL: [-56, -30], armR: [56, -30] }) + E('pip', 470, 150, 0.8, { noShadow: true, eyes: 'wide', mouth: 'o' }) + lines(330, 300, 3, 40, 170, 40, '#fff', 5),
  // 7 precipitation
  () => B({ mode: 'storm' }) + big(300, 150, 1.1) + K.rain(4, 130, 40, 620, 230, 560) + `<g transform="translate(60 -10)">${tarp()}</g>` + DD(1290, 500, 'up', 2.1, { look: [-3, -2] }) + MY(790, 520, 'up', 2.1, { look: [3, -2] }) + JK(1040, 590, 'crouch', 2.1, { look: [-3, -3] }) + front(SC(1040, 620, 1.2, blanket(0, 0)))
    + card(150, 400, 130, 110, mini(K.drop(-20, -10, 0.8) + K.drop(20, 10, 0.8))) + card(310, 400, 130, 110, mini(K.snowflake(0, 0, 34, '#5FA8E0', 5))) + card(470, 400, 130, 110, mini(`<circle cx="-18" cy="-8" r="16" fill="#fff" stroke="#7FA6D0" stroke-width="3"/><circle cx="20" cy="14" r="20" fill="#fff" stroke="#7FA6D0" stroke-width="3"/>`)),
  // 8 water cycle
  () => land({ y: 560, seed: 5, sun: [1150, 90, 30], clouds: false }) + `<path d="M-20 600 Q300 560 600 610 T1345 590 L1345 700 L-20 700Z" fill="#4FA6DF"/><path d="M900 610 Q1100 560 1345 590 L1345 700 L900 700Z" fill="#2F86C8"/>` + big(260, 170, 0.75) + K.rain(3, 40, 150, 380, 240, 560) + cloudC(1060, 150, 1.0, 4)
    + arrow(260, 300, 260, 520, '#FF8A1F', 10) + arrow(360, 640, 820, 648, '#FF8A1F', 10) + arrow(1180, 540, 1120, 240, '#FF8A1F', 10) + arrow(900, 130, 440, 130, '#FF8A1F', 10) + wob(1230, 520, 4, 60, '#fff', 5)
    + K.leafP(620, 606, 120, 86, '#5DB85B') + E('rowan', 540, 600, 0.75, { noShadow: true }) + E('maple', 600, 602, 0.8, { noShadow: true, mouth: 'grin' }) + E('reed', 655, 602, 0.8, { noShadow: true }) + E('pip', 705, 604, 0.8, { noShadow: true, armR: [36, -50] }),
  // 9 lightning
  () => B({ mode: 'storm' }) + big(640, 150, 1.2) + SC(650, 330, 1.6, K.bolt(0, 0, 1)) + K.rain(4, 90, 0, 1325, 220, 560) + `<g transform="translate(110 20)">${under({})}</g>`
    + K.bubble(756, 612, 96) + E('rowan', 706, 664, 0.7, { look: [3, -4] }) + E('pip', 745, 670, 0.45, { look: [3, -4] }) + E('maple', 780, 666, 0.62, { look: [3, -4], eyes: 'wide' }) + E('reed', 822, 666, 0.6, { look: [3, -4] }),
  // 10 data
  () => B({ sun: [1150, 300, 0.001] }) + pad() + `<g transform="translate(560 470) rotate(-35)" filter="url(#ink)"><rect x="-8" y="-150" width="16" height="130" fill="#FFD23F"/><path d="M-8 -20 L8 -20 L0 6Z" fill="#E8B98A"/><rect x="-8" y="-164" width="16" height="16" fill="#FF8FA8"/></g>` + E('reed', 760, 566, 1.3, { flip: true, armL: [-46, -40], mouth: 'grin' })
    + JK(980, 500, 'hold', 2.8, { look: [0, 2], mouth: 'o', hands: [[-16, -14], [16, -14]] }),
  // 11 pollution
  () => B({ sun: [300, 90, 30], far: K.rainbow(900, 520, 300) + town(820, 508) }) + post(250, 700, 250) + post(430, 700, 200) + `<path d="M250 500 L430 540 M250 600 L430 620" stroke="#A8825A" stroke-width="10"/>` + SC(250, 432, 2.4, K.bird(0, 0, 1, '#C99A30'))
    + E('reed', 430, 502, 1.3, { noShadow: true, flip: true, mouth: 'grin', armL: [-40, -50] }) + talk(380, 420, 310, 410, 4) + K.sp(700, 200, 1) + K.sp(1100, 160, 0.8) + K.sp(560, 330, 0.7),
  // 12 ending
  () => B({ sun: [1150, 90, 30], far: K.rainbow(700, 520, 330) }) + DD(1150, 500, 'walk', 2.2, {}) + basket(1255, 520, 0.9) + MY(1000, 520, 'walk', 2.2, { mouth: 'grin' }) + JK(880, 550, 'walk', 2.2, { eyes: 'happy' })
    + `<circle cx="400" cy="560" r="110" fill="none" stroke="#B78CFF" stroke-width="7" stroke-dasharray="26 34" opacity=".8"/>` + [[280, 450], [520, 460], [400, 420], [300, 640], [540, 600]].map(([x, y], i) => K.sp(x, y, 0.8 + (i % 2) * 0.4, '#B78CFF')).join('')
    + E('rowan', 300, 650, 1.4, { eyes: 'happy', armL: [-50, -60], armR: [50, -60] }) + E('maple', 400, 656, 1.3, { mouth: 'grin' }) + E('reed', 490, 656, 1.3, {}) + E('pip', 570, 660, 1.2, { armR: [36, -50] }),
];

exports.eggs.bug = { 6: [1040, 372, 0, 0.5] };
