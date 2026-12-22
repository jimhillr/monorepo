// Book 2: The Psy-Ents Go Swimming!
const K = require('./kit.js');
const { sky, ground, hills, E, P, UP, cloud, sun, tree, bush, flower, arrow, lines, mark, sp, sparks, rings, waves, lens, bubble, fish, frog, skater, ball, stone, water, C, SW } = K;
const SAM = { skin: '#F2C29B', hair: '#8A5A2B', shirt: '#FF8A3D', sleeve: '#F2C29B', pants: '#2386D1', shoe: '#F2C29B', s: 1.5 };
const LOU = { skin: '#8D5A3B', hair: '#2A1A12', style: 'buns', shirt: '#FF5DA2', pants: '#FF5DA2', shoe: '#8D5A3B', s: 1.5 };
const reeds = (x, y, n = 4) => Array.from({ length: n }, (_, i) => `<path d="M${x + i * 16} ${y} q${-4 + i * 2} -50 ${i * 3} -${90 + (i % 2) * 24}" fill="none" stroke="#5FAF55" stroke-width="5" stroke-linecap="round"/><rect x="${x + i * 19 - 5}" y="${y - 118 - (i % 2) * 24}" width="10" height="28" rx="5" fill="#7A4A2A"/>`).join('');
const lily = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M0 0 L40 -8 A40 14 0 1 0 40 8Z" fill="#4FB36B"/></g>`;
const bank = (x0 = 930) => `<path d="M${x0} 700 Q${x0 + 30} 520 ${x0 + 200} 500 L1345 480 L1345 700Z" fill="#8ED36B"/><path d="M${x0 + 16} 700 Q${x0 + 46} 548 ${x0 + 200} 526 L1345 508 L1345 700Z" fill="#EBD6A4"/>`;
const pond = (o = {}) => sky(o.top, o.bot) + (o.sky || cloud(800, 120) + cloud(1120, 200, 0.7)) + hills(400, o.hill || '#A9E08A') + reeds(60, 420) + reeds(520, 410, 3) + reeds(1180, 412, 5) + reeds(820, 408, 3) + water(o.y || 400, o.water);
const deep = (o = {}) => sky() + cloud(900, 90, 0.8) + hills(250) + reeds(100, 262, 4) + reeds(1150, 262, 4) + water(250, '#7FD0F2') + `<rect x="-10" y="420" width="1345" height="280" fill="#3BA7F0" opacity=".35"/><path d="M-10 640 Q300 610 660 636 T1345 620 L1345 700 L-10 700Z" fill="#EBD6A4"/>`;
// the bubble boat with its crew
const boat = (x, y, r = 92, o = {}) => bubble(x, y, r) + E('rowan', x - r * 0.42, y + r * 0.62, 0.62, o.rowan || {}) + E('moss', x + r * 0.5, y + r * 0.62, 0.62, o.moss || {}) + E('reed', x + r * 0.08, y + r * 0.7, 0.62, o.reed || {}) + E('pip', x - r * 0.02, y + r * 0.84, 0.62, o.pip || {});
const boat3 = (x, y, r, o = {}) => bubble(x, y, r) + E('rowan', x - r * 0.42, y + r * 0.62, 0.62, o.rowan || {}) + (o.no === 'moss' ? '' : E('moss', x + r * 0.5, y + r * 0.62, 0.62, o.moss || {})) + (o.no === 'reed' ? '' : E('reed', x + r * 0.08, y + r * 0.7, 0.62, o.reed || {})) + (o.no === 'pip' ? '' : E('pip', x - r * 0.02, y + r * 0.84, 0.62, o.pip || {}));
const ripples = (x, y, n = 3, w = 60) => Array.from({ length: n }, (_, i) => `<ellipse cx="${x}" cy="${y}" rx="${w + i * 46}" ry="${(w + i * 46) * 0.22}" fill="none" stroke="#fff" stroke-width="5" opacity="${0.9 - i * 0.22}"/>`).join('');

exports.coverFrom = [1, 'R'];
exports.spreads = [
  // 1 the day begins
  () => pond({ sky: sun(1200, 330, 30) + cloud(760, 320, 0.8) }) + bank(900) + lily(300, 600) + lily(520, 500, 0.8) + frog(320, 590, 0.9)
    + boat(740, 500, 100, { all: 1 }) + P(SAM, 1060, 520, 'up', { mouth: 'grin' }) + P(LOU, 1200, 540, 'wave', { mouth: 'grin' }) + flower(1280, 600) + flower(1000, 640, '#FFD23F') + ball(1120, 640, 22),
  // 2 float
  () => pond({ y: 380 }) + boat(330, 500, 96, { pip: { look: [3, -1], mouth: 'o' }, rowan: { look: [3, 0] } })
    + arrow(880, 560, 880, 500, '#3BA7F0', 11) + arrow(990, 580, 990, 520, '#3BA7F0', 11) + arrow(1100, 560, 1100, 500, '#3BA7F0', 11)
    + P(SAM, 990, 440, 'star', { rot: -90, eyes: 'happy', mouth: 'grin', s: 1.7 }) + ripples(990, 452, 2, 150) + lily(1240, 600),
  // 3 density
  () => deep() + boat(330, 336, 86, { reed: { look: [3, 2] }, moss: { look: [3, 2] } })
    + ball(880, 232, 34) + ripples(880, 256, 1, 44) + stone(1040, 600, 44, 30) + [[1040, 520, 7], [1052, 470, 5], [1034, 420, 6], [1046, 360, 4]].map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="none" stroke="#fff" stroke-width="3"/>`).join('')
    + arrow(1120, 380, 1120, 520, '#FF8A1F', 10) + arrow(960, 330, 960, 280, '#3BA7F0', 10) + fish(700, 480, 0.8, '#FFD23F') + P(LOU, 1230, 232, 'point', { flip: true, hands: [[-21, -5], [34, -10]] }) + `<rect x="1150" y="250" width="180" height="120" fill="#7FD0F2" opacity=".75"/>`,
  // 4 streamlined
  () => deep() + [0, 1, 2, 3].map(i => `<path d="M${640 + i * 10} ${400 + i * 38} q120 ${-16 + i * 8} 240 0" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity=".8"/>`).join('')
    + fish(1040, 450, 3.2, '#FF9F3D') + boat3(330, 470, 96, { no: 'reed' }) + E('reed', 470, 520, 1.3, { look: [3, -1], mouth: 'grin', armR: [40, -56] }) + rings(520, 440, 24, 2) + fish(760, 580, 0.6, '#FFD23F', true),
  // 5 gills
  () => deep() + fish(960, 430, 4.4, '#FF9F3D') + `<path d="M1010 372 q-36 56 0 112 M1040 380 q-30 50 0 100" fill="none" stroke="#E4572E" stroke-width="9" stroke-linecap="round"/>`
    + arrow(1210, 300, 1060, 400, '#3BA7F0', 9) + [[1140, 520, 8], [1180, 560, 6], [1110, 570, 5], [1220, 500, 5]].map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#fff" opacity=".9"/>`).join('')
    + boat3(300, 480, 92, { no: 'reed' }) + E('reed', 450, 540, 1.3, { look: [3, -2], mouth: 'o', armR: [40, -60] }) + rings(500, 452, 24, 2),
  // 6 lungs
  () => { const lungs = `<path d="M-8 -50 L-8 -10 Q-60 -20 -62 40 Q-40 62 -8 44Z M8 -50 L8 -10 Q60 -20 62 40 Q40 62 8 44Z" fill="#FF8FA3"/><rect x="-5" y="-66" width="10" height="40" rx="5" fill="#E0564A"/>`;
    return deep() + P(SAM, 1030, 440, 'star', { s: 2.4, mouth: 'o', eyes: 'wide', hands: [[-34, -20], [34, -20]] }) + lens(1030, 392, 78, lungs)
      + [[1100, 250, 9], [1116, 210, 6]].map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="none" stroke="#fff" stroke-width="3"/>`).join('')
      + boat3(310, 470, 96, { no: 'moss' }) + E('moss', 460, 530, 1.4, { eyes: 'wide', look: [4, -2], mouth: 'o', armR: [44, -60] }) + waves(520, 470, 920, 410, 5); },
  // 7 wave
  () => pond({ y: 380 }) + ripples(1040, 480, 4, 50) + `<path d="M990 470 q10 -70 30 -90 M1040 464 q0 -80 10 -110 M1090 470 q-4 -60 -24 -84" fill="none" stroke="#fff" stroke-width="8" stroke-linecap="round"/>`
    + P(LOU, 1040, 400, 'up', { mouth: 'grin', eyes: 'happy' }) + `<rect x="960" y="440" width="170" height="90" fill="#6EC6F0"/>` + ripples(1040, 446, 1, 60)
    + `<g transform="rotate(-9 380 520)">${boat(380, 500, 96, { pip: { mouth: 'o', eyes: 'wide' }, reed: { mouth: 'grin' } })}</g>` + `<path d="M230 610 q60 -26 120 0 t120 0 t120 0" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round"/>`,
  // 8 reflection
  () => pond({ y: 400, sky: cloud(980, 150) + sun(1200, 120, 30) }) + tree(1180, 404, 1.2) + `<g transform="translate(0 808) scale(1 -1)" opacity=".5">${tree(1180, 404, 1.2) + cloud(980, 150) + E('pip', 900, 398, 1.9, { look: [0, 3], mouth: 'o' })}</g>`
    + K.log(900, 404, 200) + E('pip', 900, 392, 1.9, { look: [0, 3], mouth: 'o', armL: [-34, -30], armR: [34, -30] }) + boat3(320, 500, 92, { no: 'pip' }) + lily(620, 600),
  // 9 refraction
  () => pond({ y: 420 }) + `<defs><clipPath id="up"><rect x="0" y="0" width="1325" height="420"/></clipPath><clipPath id="dn"><rect x="0" y="420" width="1325" height="300"/></clipPath></defs>`
    + `<g clip-path="url(#up)">${P(LOU, 1000, 420, 'stand', { s: 2.2, eyes: 'wide', look: [0, 3], mouth: 'o', hands: [[-26, -10], [26, -10]] })}<line x1="1200" y1="230" x2="1150" y2="430" stroke="#8A5A36" stroke-width="10" stroke-linecap="round"/></g>`
    + `<g clip-path="url(#dn)" opacity=".75" transform="translate(26 150) scale(1 0.64)">${P(LOU, 1000, 420, 'stand', { s: 2.2 })}</g><line x1="1170" y1="420" x2="1196" y2="560" stroke="#8A5A36" stroke-width="10" stroke-linecap="round" opacity=".75"/>`
    + ripples(1000, 424, 1, 80) + boat3(330, 500, 96, { no: 'moss', pip: { look: [3, 0] } }) + E('moss', 500, 560, 1.3, { look: [3, -1], armR: [44, -56], mouth: 'grin' }) + waves(560, 500, 900, 520, 4),
  // 10 surface tension
  () => pond({ y: 330 }) + skater(960, 470, 3.2) + E('pip', 960, 452, 0.75, { mouth: 'grin', ...UP }) + sparks(960, 400, 70, 6, 2)
    + boat3(280, 520, 92, { no: 'pip', reed: { look: [3, -1] }, moss: { look: [3, -1] } }) + lily(1220, 610, 1.2) + lily(640, 420, 0.7),
  // 11 evaporation
  () => pond({ y: 400, sky: sun(1150, 150, 40) }) + bank(760) + `<rect x="900" y="560" width="150" height="80" rx="10" fill="#FF5DA2" transform="rotate(-6 975 600)"/><rect x="1110" y="540" width="150" height="80" rx="10" fill="#3BA7F0" transform="rotate(5 1185 580)"/>`
    + P(SAM, 980, 560, 'sit', { eyes: 'happy' }) + P(LOU, 1190, 540, 'sit', { mouth: 'grin' })
    + [[850, 610], [880, 640], [830, 650]].map(([x, y]) => `<ellipse cx="${x}" cy="${y}" rx="14" ry="7" fill="#C9B07A"/>`).join('')
    + [0, 1, 2, 3].map(i => `<path d="M${830 + i * 36} 590 q-10 -20 0 -40 q10 -20 0 -40" fill="none" stroke="#5BB8F0" stroke-width="5" stroke-linecap="round" opacity=".8"/>`).join('') + arrow(884, 470, 884, 420, '#5BB8F0', 7)
    + boat(330, 520, 96),
  // 12 the day ends
  () => pond({ y: 420, top: '#FF9E6B', bot: '#FFE7B0', hill: '#9FD27F', water: '#F5B98A', sky: sun(240, 380, 54, '#FFC531') }) + bank(980) + lily(820, 560, 1.3) + frog(850, 548, 1.1) + lily(960, 640, 0.9) + flower(1250, 600) + flower(1150, 640, '#fff')
    + `<path d="M-10 700 Q60 560 330 560 Q560 570 640 700Z" fill="#86C866"/>` + E('rowan', 110, 640, 1.2, { armR: [46, -90] }) + E('pip', 230, 646, 1.3, { mouth: 'grin', armR: [34, -56] }) + E('reed', 330, 648, 1.3, { armL: [-34, -60] }) + E('moss', 440, 650, 1.3, { eyes: 'happy', mouth: 'grin' }),
];
