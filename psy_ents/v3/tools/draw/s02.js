// Book 2: The Psy-Ents Go Swimming!
const K = require('./sc.js');
const { frontExcept, ON: LAYERED } = require('./layers.js');
const { land, pondW, sand, tree, pineT, bushB, boulder, grassTuft, E, P, otter, zoom, see, card, link, talk, arrow, lines, wob, cloudC, coverOf, f, rng, figure, front } = K;
const SAM = { id: 'sam', bare: LAYERED, // bare feet at the beach, for the painter
  skin: '#E9B78C', hair: '#5A3A22', style: 'curly', shirt: '#FF8A3D', stripe: '#FFD23F', pants: '#2B8FD6', shorts: true, shoe: '#E9B78C', s: 1.5 };
const LOU = { id: 'lou', bare: LAYERED, // bare feet at the beach, for the painter
  adult: true, skin: '#C98E62', hair: '#3A2418', style: 'bob', shirt: '#E0457B', pants: '#2F5FA8', shorts: true, shoe: '#C98E62', hat: 'sunhat', hatC: '#FFE9A0', s: 1.45 };
const boat = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})" filter="url(#ink)"><path d="M-30 0 L30 0 L20 16 L-20 16Z" fill="#E0362C"/><path d="M0 0 L0 -46" stroke="#7A4A2A" stroke-width="3"/><path d="M2 -44 L26 -8 L2 -8Z" fill="#fff"/><path d="M-2 -36 L-18 -8 L-2 -8Z" fill="#FFD23F"/><path d="M0 -46 l0 -8" stroke="#7A4A2A" stroke-width="2"/><path d="M-5 -50 q0 -9 5 -9 q5 0 5 9Z" fill="#E0362C"/></g>`;
const lily = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M0 0 L22 -4 A22 8 0 1 1 20 5Z" fill="#4EA052"/><circle cx="-6" cy="-3" r="4" fill="#FF9EC4"/></g>`;
const WY = 505;
const base = (o = {}) => land({ y: 470, seed: 2 }) + tree(120, 482, 0.7, undefined, 4) + pineT(300, 478, 0.7, '#2F7D5B', 2) + tree(1240, 486, 0.8, undefined, 7) + bushB(760, 488, 0.6)
  + pondW(WY, { seed: 4, n: 22 }) + [[1150, 560], [1210, 590], [1100, 600], [1260, 548]].map(([x, y], i) => lily(x, y, 0.9 + (i % 2) * 0.3)).join('')
  + sand('M-20 572 Q380 540 720 586 Q860 612 930 700 L-20 700Z') + boulder(520, 660, 54, 30, 3) + grassTuft(40, 660, 2.2, 3) + grassTuft(70, 672, 2.4, 5) + grassTuft(400, 668, 2, 8)
  + (o.boat === false ? '' : boat(...(o.boat || [1040, 540, 0.8, -4])));
const LK = { look: [3, -2] };
const ents = (o = {}) => E('moss', 130, 640, 1.3, { ...LK, ...(o.all || {}), ...(o.moss || {}) }) + E('reed', 240, 648, 1.3, { ...LK, ...(o.all || {}), ...(o.reed || {}) }) + (o.noKelp ? '' : E('kelp', 345, 652, 1.3, { ...LK, ...(o.all || {}), ...(o.kelp || {}) }));
// a patch of water drawn over a wader's legs
const wade = (x, y, w = 70, d = 120) => `<rect x="${x - w}" y="${y}" width="${2 * w}" height="${d}" fill="#5FAFD9" opacity=".82"/><ellipse cx="${x}" cy="${y}" rx="${w * 0.7}" ry="7" fill="none" stroke="#fff" stroke-width="3" opacity=".8"/><ellipse cx="${x}" cy="${y}" rx="${w * 0.95}" ry="10" fill="none" stroke="#fff" stroke-width="2" opacity=".5"/>`;
const sam = (x, y, pose, depth, o = {}) => P(SAM, x, y, pose, { noShadow: true, ...o }) + wade(x, y + depth, 64, 160);
const lou = (x, y, pose, depth, o = {}) => P(LOU, x, y, pose, { noShadow: true, ...o }) + wade(x, y + depth, 70, 170);
const grains = () => { const r = rng(8); let g = '<rect x="-120" y="-120" width="240" height="240" fill="#F2DDB0"/>'; for (let i = 0; i < 46; i++) { const x = (r() - 0.5) * 210, y = (r() - 0.5) * 210, s = 9 + r() * 13, c = ['#E9C58A', '#C9CCD6', '#F2A07A', '#FFF3DC', '#B98A5A', '#8FB9B0', '#D98C8C'][i % 7]; g += `<path d="M${f(x - s)} ${f(y)} L${f(x - s * 0.3)} ${f(y - s * 0.8)} L${f(x + s * 0.8)} ${f(y - s * 0.4)} L${f(x + s)} ${f(y + s * 0.5)} L${f(x - s * 0.2)} ${f(y + s * 0.8)}Z" fill="${c}" stroke="#8C7A66" stroke-width="1.4"/>`; } return g; };
const lungs = (big) => `<rect x="-120" y="-120" width="240" height="240" fill="#FFE1D6"/><path d="M0 -70 L0 -20 M0 -20 Q-10 -8 -22 -4 M0 -20 Q10 -8 22 -4" stroke="#C9788A" stroke-width="9" fill="none" stroke-linecap="round"/><ellipse cx="-36" cy="18" rx="${big ? 32 : 24}" ry="${big ? 48 : 38}" fill="#FF9EB4" stroke="#C9788A" stroke-width="3"/><ellipse cx="36" cy="18" rx="${big ? 32 : 24}" ry="${big ? 48 : 38}" fill="#FF9EB4" stroke="#C9788A" stroke-width="3"/><path d="M-50 0 q10 14 0 34 M50 0 q-10 14 0 34" stroke="#fff" stroke-width="3" fill="none" opacity=".7"/>`;
const heart = () => `<rect x="-120" y="-120" width="240" height="240" fill="#FFE1D6"/><path d="M0 44 C-70 -6 -44 -62 0 -28 C44 -62 70 -6 0 44Z" fill="#E0362C" stroke="#A8261F" stroke-width="3"/><path d="M-22 -18 q8 -12 18 -4" stroke="#fff" stroke-width="4" fill="none" opacity=".7"/>` + lines(-58, -30, 3, 14, 200, 30, '#E0362C', 4) + lines(58, -30, 3, 14, -20, 30, '#E0362C', 4);
const muscle = () => `<rect x="-120" y="-120" width="240" height="240" fill="#FFE1D6"/><path d="M-70 30 L70 -20" stroke="#FFF8E7" stroke-width="20" stroke-linecap="round"/><path d="M-70 30 L70 -20" stroke="#D9C9A8" stroke-width="3"/><path d="M-56 8 Q0 -56 58 -32 Q10 -4 -56 8Z" fill="#E0566A" stroke="#A83A4A" stroke-width="3"/><path d="M-30 -6 Q0 -30 34 -26" stroke="#fff" stroke-width="3" fill="none" opacity=".6"/>` + arrow(40, -50, 0, -40, '#FF8A1F', 6);
const bigFish = () => `<rect x="-200" y="-140" width="400" height="280" fill="#5FAFD9"/><path d="M-200 100 q50 -16 100 0 t100 0 t100 0 t100 0 l0 60 l-400 0Z" fill="#C9B88A"/><g filter="url(#ink)"><path d="M-90 0 Q-20 -62 70 -10 L112 -40 L104 0 L112 40 L70 10 Q-20 62 -90 0Z" fill="#FF9F3D"/><circle cx="-56" cy="-8" r="8" fill="#fff"/><circle cx="-57" cy="-8" r="4" fill="#2E211B"/><path d="M-24 -22 q-14 22 0 44" fill="none" stroke="#E0362C" stroke-width="7" stroke-linecap="round"/><path d="M-12 -20 q-12 20 0 40" fill="none" stroke="#E0362C" stroke-width="5" stroke-linecap="round"/></g>` + [[-128, -30], [-144, -58], [-120, -84]].map(([x, y], i) => `<circle cx="${x}" cy="${y}" r="${5 + i * 2}" fill="none" stroke="#fff" stroke-width="2.4"/>`).join('') + arrow(-150, 6, -104, 2, '#fff', 5);
const { leafP, win, starsS, rad, lin, label } = K;
// ---- version 3 staging ----
const flipX = (g) => `<g transform="translate(1325 0) scale(-1 1)">${g}</g>`;
const SEA = { c: '#6CC6E0', c2: '#2F86B8' };
const bay = (o = {}) => land({ y: 470, seed: 2, mode: o.mode, sun: o.sun }) + pondW(WY, { seed: 4, n: 22, ...SEA })
  + sand(o.sand || 'M-20 572 Q380 540 720 586 Q860 612 930 700 L-20 700Z') + grassTuft(40, 660, 2.2, 3) + grassTuft(70, 672, 2.4, 5)
  + (o.boat ? boat(...o.boat) : '');
const sea = () => land({ y: 150, seed: 5 }) + pondW(176, { seed: 6, n: 60, bot: 720, ...SEA });
const { skyS, sunS } = K;
const bucket = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-44 -70 L44 -70 L34 0 L-34 0Z" fill="#3BA7F0"/><ellipse cx="0" cy="-70" rx="44" ry="10" fill="#1F7FC4"/><path d="M-44 -70 Q0 -130 44 -70" fill="none" stroke="#FFD23F" stroke-width="5"/></g>`;
// for the painter (version 4 only): the bucket with its handle down, so whoever sits on the rim is seen whole
const bucketFront = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-44 -70 L44 -70 L34 0 L-34 0Z" fill="#3BA7F0"/><path d="M-44 -70 Q0 -62 44 -70" fill="none" stroke="#1F7FC4" stroke-width="6" stroke-linecap="round"/><path d="M-43 -66 Q0 -8 43 -66" fill="none" stroke="#FFD23F" stroke-width="5"/></g>`;
const drift = (x, y, w = 260, s = 1) => K.log(x, y, w, s);
const shell = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><path d="M-30 0 Q-34 -40 0 -44 Q34 -40 30 0Z" fill="#FFD9C2"/><path d="M0 -44 L0 0 M-16 -38 L-8 0 M16 -38 L8 0" stroke="#E8A98A" stroke-width="3"/></g>`;
const skel = () => `<rect x="-300" y="-120" width="600" height="240" fill="#2E2450"/><g stroke="#FFF8E7" stroke-width="9" stroke-linecap="round" fill="none"><path d="M-150 0 L110 0"/><path d="M-150 0 L-230 -26 M-150 0 L-236 30"/><path d="M110 0 L190 -18 L250 -30 M110 0 L196 24 L256 10"/>${[-110, -84, -58, -32].map(x => `<path d="M${x} -26 q14 26 0 52"/>`).join('')}</g><circle cx="-190" cy="-2" r="0" /><g filter="url(#ink)"><circle cx="-186" cy="-60" r="0"/></g><circle cx="-178" cy="0" r="34" fill="#FFF8E7"/><circle cx="-190" cy="-6" r="7" fill="#2E2450"/><circle cx="-166" cy="-6" r="7" fill="#2E2450"/><path d="M-190 14 q12 8 24 0" stroke="#2E2450" stroke-width="4" fill="none"/>`;
const moonPull = () => `<rect x="-200" y="-130" width="400" height="260" fill="#1F2A5A"/><circle cx="-120" cy="-60" r="34" fill="#FFF6C9"/><circle cx="70" cy="50" r="70" fill="#3D8FC4"/><path d="M40 20 q20 -20 50 -6 q10 30 -20 40 q-30 0 -30 -34Z" fill="#6CBF5A"/><ellipse cx="60" cy="42" rx="92" ry="74" fill="none" stroke="#9FDCF2" stroke-width="10" transform="rotate(-30 60 42)"/>` + arrow(-20, 0, -80, -36, '#FF8A1F', 8);
const uvRay = (x1, y1, x2, y2) => { const n = 7, dx = (x2 - x1) / n, dy = (y2 - y1) / n; let d = `M${x1} ${y1}`; for (let i = 1; i <= n; i++) d += ` q${f(dx / 2 - dy * 0.25)} ${f(dy / 2 + dx * 0.25)} ${f(dx)} ${f(dy)}`; return `<path d="${d}" fill="none" stroke="#B78CFF" stroke-width="7" stroke-linecap="round"/><path d="${d}" fill="none" stroke="#FFE9A0" stroke-width="3" stroke-linecap="round"/>`; };
const SM = (x, y, pose, s, o = {}) => P(SAM, x, y, pose, { s, noShadow: true, ...o });
const LU = (x, y, pose, s, o = {}) => P(LOU, x, y, pose, { s, noShadow: true, ...o });
const water = (x, y, w, d) => `<rect x="-20" y="${y}" width="1365" height="720" fill="#3F97C6" opacity=".8"/><ellipse cx="${x}" cy="${y}" rx="${w * 0.7}" ry="9" fill="none" stroke="#fff" stroke-width="4" opacity=".8"/>`;
exports.bg = [[640, 476], [1010, 482], [420, 474]];
exports.fg = [[470, 664], [640, 640], [300, 676]];
exports.bgAt = { 1: [[900, 478], [1050, 480]], 2: [[150, 478], [300, 478]], 3: [[700, 478], [760, 520]], 4: [[150, 478], [300, 480]], 5: [[120, 150], [1230, 420]], 6: [[1240, 150], [1180, 620]], 7: [[120, 600], [600, 620]], 8: [[760, 120], [1200, 120]], 9: [[640, 480], [600, 300]], 10: [[760, 480], [1230, 480]], 11: [[760, 478], [900, 478]], 12: [[150, 478], [640, 478]] };
exports.fgAt = { 1: [[520, 655], [620, 650], [900, 660]], 2: [[640, 640], [700, 600], [120, 660]], 3: [[700, 655], [760, 600], [1260, 650]], 4: [[120, 650], [860, 650], [1000, 640]], 5: [[150, 480], [1180, 470], [640, 150]], 6: [[1150, 600], [300, 600], [700, 620]], 7: [[640, 600], [900, 600], [1100, 560]], 8: [[760, 560], [1000, 560], [1240, 560]], 9: [[660, 640], [620, 560], [700, 600]], 10: [[700, 650], [760, 600], [640, 560]], 11: [[640, 560], [700, 600], [120, 650]], 12: [[150, 655], [330, 650], [560, 655]] };
exports.eggs = { nod: { 2: [930, 474, 0.6], 3: [560, 474, 0.7], 6: [1180, 172, 0.7], 10: [300, 172, 0.7], 11: [1080, 476, 0.7] }, on: { easy: 6, hard: 8, snail: 2, mitten: 1, number: 3, acorn: 12, door: 12, hat: 4, moon: 11 }, noMitten: true,
  at: { easy: [1150, 610], door: [880, 640], hat: [1010, 650], acorn: [650, 645], snail: [640, 650] },
  hardArt: () => `<g transform="translate(1230 590)"><path d="M-40 14 q10 -40 20 0 q10 -44 22 0 q10 -36 20 0" stroke="#3F8A45" stroke-width="7" fill="none" stroke-linecap="round"/><ellipse cx="0" cy="-2" rx="15" ry="10" fill="#8A6244"/><circle cx="0" cy="-5" r="4" fill="#2E211B"/><path d="M-7 1 l-16 -3 M-7 4 l-16 5 M7 1 l16 -3 M7 4 l16 5" stroke="#3A2A22" stroke-width="1.6"/></g>`,
  number: () => [[820, 380], [900, 420]].map(([x, y]) => `<g transform="translate(${x} ${y}) scale(1.8)" filter="url(#ink)"><path d="M-14 0 L14 0" stroke="#2B8FD6" stroke-width="4" stroke-linecap="round"/><ellipse cx="-2" cy="-7" rx="10" ry="4" fill="#DDF3FF" transform="rotate(-20 -2 -7)"/><ellipse cx="-2" cy="7" rx="10" ry="4" fill="#DDF3FF" transform="rotate(20 -2 7)"/><circle cx="15" cy="0" r="3.4" fill="#2B8FD6"/></g>`).join('') };
exports.cover = () => bay({ boat: [520, 540, 1.1, -4] }) + SM(330, 560, 'cheer', 2.4, { mouth: 'grin' }) + (LAYERED ? E('moss', 82, 574, 1.1, { noShadow: true }) + E('kelp', 146, 574, 1.1, { noShadow: true }) + front(bucketFront(112, 672, 1.5)) : E('moss', 75, 628, 1.1, {}) + E('kelp', 150, 628, 1.1, {}) + front(bucket(112, 672, 1.5))) + E('reed', 590, 660, 1.4, { flip: true });
exports.back = () => bay({ boat: [420, 540, 1.0, 4] }) + drift(330, 640, 300, 1.3) + E('moss', 220, 616, 1.6, { mouth: 'grin' }) + E('reed', 335, 616, 1.6, {}) + E('kelp', 450, 616, 1.6, { armL: [-40, -52] });
exports.spreads = [
  // 1 opening: the ents on the rim of Sam's sand bucket
  () => bay({ boat: [1150, 528, 0.7, -4] }) + SM(760, 590, 'point', 2.3, { hands: [[-12, 4], [30, -26]], mouth: 'o', look: [3, -1] }) + (LAYERED ? E('moss', 203, 512, 1.1, { look: [4, -2], noShadow: true }) + E('reed', 277, 512, 1.1, { look: [4, -2], noShadow: true }) + E('kelp', 350, 512, 1.1, { look: [4, -2], noShadow: true }) + front(bucketFront(275, 672, 2.4)) : E('moss', 205, 560, 1.25, { look: [4, -2], noShadow: true }) + E('reed', 275, 552, 1.25, { look: [4, -2], noShadow: true }) + E('kelp', 345, 560, 1.25, { look: [4, -2], noShadow: true }) + front(bucket(275, 672, 2.4))),
  // 2 tides
  () => bay({ sand: 'M-20 560 Q380 520 700 560 Q800 580 860 700 L-20 700Z' }) + `<path d="M40 596 Q380 556 700 600" fill="none" stroke="#C9A870" stroke-width="10" stroke-linecap="round" opacity=".6" stroke-dasharray="2 22"/>` + (LAYERED ? boat(676, 520, 0.62, -6) : boat(1080, 530, 0.8, -6))
    + card(330, 200, 400, 250, moonPull()) + LU(170, 500, 'stand', 2.3, { look: [3, 1] }) + SM(360, 560, 'point', 2.3, { hands: [[-12, 4], [30, -10]], mouth: 'o' }) + E('reed', 590, 640, 1.6, { look: [3, 0] }) + water(590, 646, 60, 40),
  // 3 ultraviolet
  () => bay({ sun: [1150, 90, 34] }) + uvRay(1120, 120, 980, 300) + uvRay(1100, 130, 900, 330) + uvRay(1160, 130, 1080, 300) + arrow(900, 330, 820, 250, '#B78CFF', 9)
    + LU(1140, 500, 'point', 2.7, { flip: true, hands: [[-12, 4], [34, -24]], look: [-2, 1] }) + SM(985, 548, 'stand', 2.9, { eyes: 'closed', mouth: 'smile' })
    + `<g transform="translate(790 660)" filter="url(#ink)"><rect x="-26" y="-96" width="52" height="96" rx="12" fill="#FFB52E"/><rect x="-14" y="-116" width="28" height="22" rx="5" fill="#fff"/><circle cx="0" cy="-48" r="16" fill="#FFF3C4"/></g><ellipse cx="850" cy="664" rx="80" ry="12" fill="#3A2A22" opacity=".25"/>` + E('moss', 862, 664, 1.4, { eyes: 'happy' }),
  // 4 reflex
  () => bay({ sand: 'M-20 540 Q380 520 760 560 Q900 590 960 700 L-20 700Z' }) + `<path d="M600 610 q60 -30 130 -8 q60 20 120 -6" fill="none" stroke="#fff" stroke-width="8" stroke-linecap="round" opacity=".85"/>`
    + SM(400, 430, 'cheer', 3.3, { feet: [[-8, 30], [16, 12]], kneeDir: 1, eyes: 'wide', mouth: 'o' }) + lines(470, 560, 3, 22, 160, 40, '#fff', 4)
    + shell(690, LAYERED ? 644 : 668, 1.5) + E('kelp', 690, LAYERED ? 588 : 612, 1.5, { noShadow: true, eyes: 'wide', mouth: 'o', rot: -10 }) + link(640, 560, 470, 500),
  // 5 lungs
  () => sea() + cloudC(300, 110, 0.9, 3) + LU(330, 300, 'stand', 3.0, { look: [3, 1] }) + frontExcept(water(330, 330, 140, 400), 600, 330, 180, 365) + E('moss', 268, 192, 1.0, { noShadow: true, look: [4, 0] })
    + SM(690, 300, 'up', 3.3, { mouth: 'o', eyes: 'closed' }) + front(water(690, 350, 150, 400)) + see(1040, 210, 128, lungs(true), { from: [720, 260] }),
  // 6 buoyancy: seen from above
  () => sea() + (LAYERED ? figure('lou', `<defs><clipPath id="dry"><path d="M600 0 H1300 V384 H600Z"/></clipPath></defs><g clip-path="url(#dry)">${LU(935, 312, 'hold', 2.9, { look: [-2, 3], hands: [[-13, 6], [13, 6]] })}</g>`) : '')
    + P(SAM, 900, 420, 'cheer', { s: 3.2, rot: -90, noShadow: true, eyes: 'happy', feet: [[-8, 46], [8, 46]] }) + front(`<ellipse cx="900" cy="420" rx="230" ry="80" fill="none" stroke="#fff" stroke-width="5" opacity=".6"/>`) + [780, 900, 1020].map(x => arrow(x, 600, x, 520, '#FF8A1F', 12)).join('')
    + `<ellipse cx="420" cy="540" rx="70" ry="26" fill="#4EA052" filter="url(#ink)"/>` + E('reed', 420, 536, 1.3, { noShadow: true, eyes: 'happy' }) + '',
  // 7 muscle
  () => sea() + cloudC(900, 100, 0.8, 5) + P(SAM, 470, 400, 'up', { s: 3.3, rot: 82, noShadow: true, mouth: 'grin', feet: [[-10, 44], [8, 50]] }) + front(water(470, 440, 330, 300))
    + lines(200, 400, 6, 40, 200, 40, '#fff', 6) + [[170, 330], [140, 380], [210, 300]].map(([x, y]) => K.drop(x, y, 0.8)).join('') + E('kelp', 130, 430, 1.2, { noShadow: true, mouth: 'grin', armL: [-36, -50], armR: [36, -50] })
    + zoom(330, 190, 112, muscle(), { from: [300, 400] }),
  // 8 skeleton
  () => sea() + cloudC(300, 100, 0.8, 5) + P(SAM, 960, 430, 'up', { s: 3.4, rot: 82, noShadow: true, feet: [[-10, 44], [8, 50]] }) + frontExcept(water(960, 475, 340, 100), 640, 400, 150, 250)
    + K.win(960, 270, 560, 190, skel()) + boulder(712, 600, 60, 40, 3) + E('moss', 712, 566, 1.4, { noShadow: true, armR: [40, -56], eyes: 'wide' }),
  // 9 heart
  () => sea() + cloudC(900, 110, 0.8, 5) + boat(590, 470, 1.4, 6) + SM(300, 480, 'point', 4.4, { hands: [[-12, 4], [36, -12]], mouth: 'grin' }) + frontExcept(water(300, 520, 300, 300), 750, 440, 140, 175)
    + see(560, 230, 104, heart(), { from: [330, 400] }) + E("moss", 820, 600, 1.3, { noShadow: true, armR: [40, -56] }) + front(water(820, 610, 60, 80)),
  // 10 waterproof
  () => sea() + cloudC(1100, 130, 0.8, 5) + SM(960, 430, 'up', 3.4, { mouth: 'grin', eyes: 'happy' }) + front(water(960, 470, 200, 300)) + figure('sam', boat(960, 250, 2.6, -4))
    + E('moss', 905, 252, 0.7, { noShadow: true }) + E('reed', 960, 256, 0.7, { noShadow: true, mouth: 'grin' }) + E('kelp', 1010, 252, 0.7, { noShadow: true })
    + [[840, 300], [1090, 290], [1060, 340], [870, 350]].map(([x, y]) => K.drop(x, y, 0.6)).join(''),
  // 11 evaporation
  () => bay({ sun: [520, 90, 34], boat: [560, 560, 0.9, -8] }) + `<path d="M150 640 L520 610 L560 668 L190 700Z" fill="#FF8FC0" filter="url(#ink)"/><path d="M190 636 L226 696 M300 628 L336 690 M410 620 L446 680" stroke="#fff" stroke-width="8"/>`
    + SM(330, 590, 'sit', 2.9, { eyes: 'happy' }) + front(wob(300, 440, 5, 90, '#7CCBEA', 6)) + front(wob(320, 300, 3, 80, '#7CCBEA', 5)) + cloudC(330, 190, 0.7, 5)
    + E('kelp', 590, 640, 1.5, { eyes: 'happy' }) + front(wob(575, 520, 3, 50, '#7CCBEA', 4)),
  // 12 ending
  () => bay(LAYERED ? { mode: 'dusk' } : {}) + LU(260, 520, 'walk', 2.0, { flip: true }) + SM(390, 560, 'walk', 2.0, { flip: true, mouth: 'grin' }) + `<g transform="translate(200 560)" filter="url(#ink)"><rect x="-22" y="-10" width="44" height="50" rx="8" fill="#FFD23F"/><path d="M-14 -10 q14 -26 28 0" fill="none" stroke="#C99A1F" stroke-width="5"/></g>`
    + drift(1010, 640, 360, 1.5) + E('moss', 880, 612, 1.8, { eyes: 'happy', mouth: 'grin', armL: [-12, -66], armR: [12, -66], flip: true }) + E('kelp', 1000, 612, 1.8, { armL: [-12, -62], armR: [12, -62], flip: true }) + E('reed', 1120, 612, 1.8, { look: [3, 2] })
    + `<g transform="translate(1235 652) scale(1.6)" filter="url(#ink)"><ellipse cx="0" cy="-9" rx="16" ry="9" fill="#E5483A"/><circle cx="-6" cy="-20" r="2.6" fill="#fff"/><circle cx="6" cy="-20" r="2.6" fill="#fff"/><circle cx="-6" cy="-20" r="1.2" fill="#2E211B"/><circle cx="6" cy="-20" r="1.2" fill="#2E211B"/><circle cx="-27" cy="-20" r="5" fill="#E5483A"/><circle cx="27" cy="-20" r="5" fill="#E5483A"/></g>` + talk(1150, 560, 1225, 610, 4),
];

