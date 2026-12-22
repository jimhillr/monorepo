// Book 9: The Psy-Ents Go Treasure Hunting!
const K = require('./kit.js');
const { sky, ground, hills, E, P, UP, cloud, sun, tree, pine, bush, flower, arrow, lines, mark, sp, sparks, rings, waves, whirl, glow, lens, robot, satellite, stone, ladybug, rock, C, SW, PSY, signs } = K;
const JO = { skin: '#8D5A3B', hair: '#2A1A12', style: 'buns', shirt: '#FFD23F', sleeve: '#FFD23F', pants: '#3B6FD6', s: 1.5 };
const KAI = { skin: '#F2C29B', hair: '#3A2418', shirt: '#3B6FD6', sleeve: '#3B6FD6', pants: '#5A5A66', s: 1.5 };
const moor = (o = {}) => sky(o.top || '#CFE3EA', o.bot || '#F3F1E4') + (o.sky || cloud(760, 110, 1.3) + cloud(1150, 170, 1) + cloud(420, 330, 0.9)) + hills(470, o.hill || '#A9D3A0', 4) + pine(40, 540, 1.2) + pine(1295, 548, 1.3) + ground(560, o.g || '#8FCF7E', 6) + bush(650, 580, 0.9);
const maeve = (x, y, s = 1.2, o = {}) => glow(x, y - 70 * s, 78 * s, 96 * s) + sparks(x, y - 70 * s, 90 * s, 5, 4) + E('maeve', x, y, s, o);
const trio = (o = {}) => E('twig', 215, 626, 1.4, o.twig || {}) + E('maple', 325, 630, 1.4, o.maple || {}) + E('moss', 435, 630, 1.4, o.moss || {});
// treasure map: paper with a wiggly path and a red X
const map = (x, y, w, h, grid, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot})"><rect x="${-w / 2}" y="${-h / 2}" width="${w}" height="${h}" rx="8" fill="#F6E7B8" stroke="#C9A85A" stroke-width="5"/>`
  + (grid ? [1, 2, 3].map(i => `<line x1="${-w / 2 + i * w / 4}" y1="${-h / 2}" x2="${-w / 2 + i * w / 4}" y2="${h / 2}" stroke="#C9A85A" stroke-width="3"/>`).join('') + [1, 2].map(i => `<line x1="${-w / 2}" y1="${-h / 2 + i * h / 3}" x2="${w / 2}" y2="${-h / 2 + i * h / 3}" stroke="#C9A85A" stroke-width="3"/>`).join('') + `<rect x="${w / 4}" y="${-h / 2}" width="${w / 4}" height="${h / 3}" fill="#FFD23F" opacity=".7"/>` : '')
  + `<path d="M${-w * 0.38} ${h * 0.3} q${w * 0.14} ${-h * 0.4} ${w * 0.3} ${-h * 0.14} t${w * 0.4} ${-h * 0.42}" fill="none" stroke="#8A5A36" stroke-width="${w * 0.016 + 2}" stroke-dasharray="${w * 0.03} ${w * 0.03}" stroke-linecap="round"/>`
  + `<path d="M${w * 0.33} ${-h * 0.4} l${w * 0.08} ${h * 0.12} M${w * 0.41} ${-h * 0.4} l${-w * 0.08} ${h * 0.12}" stroke="#E0362C" stroke-width="${w * 0.02 + 2}" stroke-linecap="round"/>`
  + `<path d="M${-w * 0.3} ${-h * 0.1} l${w * 0.05} ${-h * 0.16} l${w * 0.05} ${h * 0.16}Z" fill="#4FB36B"/><path d="M${-w * 0.02} ${h * 0.34} q${w * 0.08} ${-h * 0.14} ${w * 0.16} 0" fill="#6EC6F0"/></g>`;
const compass = (x, y, r, ang = -20) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#C9A85A"/><circle cx="${x}" cy="${y}" r="${r * 0.86}" fill="#FFF8E7"/>` + mark(x, y - r * 0.6, 'N', r * 0.26, '#3C3C4A') + mark(x, y + r * 0.76, 'S', r * 0.2, '#9A9AA6') + mark(x + r * 0.68, y + r * 0.08, 'E', r * 0.2, '#9A9AA6') + mark(x - r * 0.68, y + r * 0.08, 'W', r * 0.2, '#9A9AA6')
  + `<g transform="translate(${x} ${y}) rotate(${ang})"><path d="M0 ${-r * 0.5} L${r * 0.11} 0 L${-r * 0.11} 0Z" fill="#E0362C"/><path d="M0 ${r * 0.5} L${r * 0.11} 0 L${-r * 0.11} 0Z" fill="#9A9AA6"/><circle r="${r * 0.07}" fill="#3C3C4A"/></g>`;
const chest = (x, y, s = 1, open) => `<g transform="translate(${x} ${y}) scale(${s})"><rect x="-44" y="-40" width="88" height="42" rx="4" fill="#8A5A36"/><path d="M-44 -40 q44 ${open ? -70 : -34} 88 0Z" fill="#A9713E" ${open ? 'transform="rotate(-24 -44 -40)"' : ''}/><rect x="-7" y="-34" width="14" height="16" rx="3" fill="#FFD23F"/><path d="M-44 -22 h88" stroke="#FFD23F" stroke-width="4"/></g>`;
const flag = (x, y, c = '#E0362C') => `<line x1="${x}" y1="${y}" x2="${x}" y2="${y - 70}" stroke="#8A5A36" stroke-width="6" stroke-linecap="round"/><path d="M${x} ${y - 70} l38 14 l-38 14Z" fill="${c}"/>`;
const btn = (x, y, a, c = '#3BA7F0') => `<rect x="${x - 34}" y="${y - 34}" width="68" height="68" rx="14" fill="${c}"/><g transform="translate(${x} ${y}) rotate(${a})"><path d="M-18 0 L8 0 M0 -12 L16 0 L0 12" fill="none" stroke="#fff" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/></g>`;

exports.coverFrom = [1, 'R'];
exports.spreads = [
  // 1 the day begins
  () => moor() + P(JO, 840, 560, 'hold', { hands: [[18, -34], [34, -34]], look: [1, 1] }) + map(880, 500, 70, 50, false, -6) + P(KAI, 1010, 562, 'point', { mouth: 'grin' }) + robot(1170, 640, 1.6) + flag(1270, 600)
    + maeve(95, 624, 1.25) + trio({ twig: { look: [3, -1], mouth: 'grin' }, maple: { look: [3, -1] }, moss: { look: [3, -1] } }),
  // 2 map
  () => moor({ sky: cloud(480, 330, 0.9) }) + map(1000, 330, 520, 360, false, -3) + E('maple', 1240, 130, 1.1, { ...UP, mouth: 'grin', look: [-2, 3], rot: -8 }) + whirl(1236, 116, 1) + sparks(1240, 110, 80, 5, 3)
    + P(JO, 780, 600, 'point', { s: 1.2, look: [1, -2] }) + maeve(95, 624, 1.2) + E('twig', 260, 626, 1.4, { look: [3, -2] }) + E('moss', 380, 630, 1.4, { look: [3, -2] }),
  // 3 magnet
  () => moor() + compass(1010, 350, 190, -24) + `<path d="M1240 130 l0 60 M1240 130 l-16 22 M1240 130 l16 22" stroke="#E0362C" stroke-width="9" stroke-linecap="round" fill="none"/>` + mark(1240, 240, 'north', 30, '#E0362C')
    + `<g transform="translate(790 250) rotate(-20)"><path d="M-40 -40 L-40 10 A40 40 0 0 0 40 10 L40 -40 L16 -40 L16 10 A16 16 0 0 1 -16 10 L-16 -40Z" fill="#E0362C"/><rect x="-40" y="-40" width="24" height="20" fill="#C9CED6"/><rect x="16" y="-40" width="24" height="20" fill="#C9CED6"/></g>`
    + P(KAI, 780, 600, 'hold', { s: 1.2, look: [2, -2] }) + maeve(95, 624, 1.2) + trio({ twig: { look: [3, -2] }, maple: { look: [3, -2] }, moss: { look: [3, -2], mouth: 'o' } }),
  // 4 grid
  () => moor() + map(1010, 350, 500, 360, true) + ['A', 'B', 'C', 'D'].map((l, i) => mark(822 + i * 125, 160, l, 36, '#3C3C4A')).join('') + ['1', '2', '3'].map((l, i) => mark(736, 242 + i * 120, l, 36, '#3C3C4A')).join('')
    + arrow(1197, 120, 1197, 150, '#FF8A1F', 9) + arrow(700, 230, 740, 230, '#FF8A1F', 9) + P(JO, 1240, 610, 'pointUp', { s: 1.2, flip: true, mouth: 'grin' })
    + maeve(95, 624, 1.2) + trio({ twig: { look: [3, -2] }, maple: { look: [3, -2] }, moss: { look: [3, -2] } }),
  // 5 pattern
  () => moor() + `<path d="M700 640 Q1000 560 1300 600" fill="none" stroke="#E8D9A8" stroke-width="60" stroke-linecap="round"/>`
    + [0, 1, 2, 3, 4, 5].map(i => `<ellipse cx="${740 + i * 84}" cy="${622 - i * 7}" rx="30" ry="21" fill="${i % 2 ? '#fff' : '#E0362C'}" stroke="#3C3C4A" stroke-width="3"/>`).join('') + `<ellipse cx="1244" cy="582" rx="30" ry="21" fill="none" stroke="#3C3C4A" stroke-width="4" stroke-dasharray="8 8"/>` + mark(1244, 594, '?', 34, '#3C3C4A')
    + signs(840, 300, [`<ellipse rx="34" ry="24" fill="#E0362C"/>`, `<ellipse rx="34" ry="24" fill="#fff" stroke="#3C3C4A" stroke-width="3"/>`, `<ellipse rx="34" ry="24" fill="#E0362C"/>`, `<ellipse rx="34" ry="24" fill="#fff" stroke="#3C3C4A" stroke-width="3"/>`], 120)
    + P(KAI, 1160, 520, 'point', { s: 1.2 }) + maeve(95, 624, 1.2) + trio({ twig: { look: [3, -2] }, maple: { look: [3, -2], mouth: 'grin' }, moss: { look: [3, -2] } }),
  // 6 algorithm
  () => moor() + [[0, `<path d="M-10 22 L-10 -6 M10 22 L10 -6 M-18 -14 h36" stroke="#3C3C4A" stroke-width="8" stroke-linecap="round" fill="none"/>`], [1, `<path d="M-24 0 h40 M4 -14 l16 14 l-16 14" stroke="#3BA7F0" stroke-width="9" stroke-linecap="round" stroke-linejoin="round" fill="none"/>`], [2, `<path d="M-20 20 L-20 -20 M-20 -20 l30 12 l-30 12" stroke="#E0362C" stroke-width="8" stroke-linejoin="round" stroke-linecap="round" fill="#E0362C"/>`], [3, `<path d="M-22 14 h44 M-14 14 l8 -30 M14 14 l-8 -30 M-8 -16 h16" stroke="#8A5A36" stroke-width="8" stroke-linecap="round" fill="none"/>`]]
      .map(([i, ic]) => `<g transform="translate(${790 + i * 150} 330)"><rect x="-60" y="-70" width="120" height="140" rx="18" fill="#FFF8E7" stroke="#C9B07A" stroke-width="4"/><circle cx="-36" cy="-46" r="18" fill="#E4572E"/>${mark(-36, -36, String(i + 1), 26, '#fff')}<g transform="translate(0 16)">${ic}</g></g>` + (i < 3 ? arrow(855 + i * 150, 330, 875 + i * 150, 330, '#FF8A1F', 8) : '')).join('')
    + P(JO, 860, 600, 'point', { s: 1.2 }) + robot(1100, 640, 1.4) + maeve(95, 624, 1.2) + trio({ twig: { look: [3, -2] }, maple: { look: [3, -2] }, moss: { look: [3, -2] } }),
  // 7 code
  () => moor() + robot(1100, 610, 3.2) + btn(780, 250, -90) + btn(870, 250, -90) + btn(960, 250, 0, '#5DB85B') + btn(1050, 250, -90) + `<rect x="1110" y="216" width="68" height="68" rx="14" fill="#E0362C"/><rect x="1132" y="238" width="24" height="24" rx="4" fill="#fff"/>`
    + P(KAI, 800, 600, 'hold', { s: 1.3, hands: [[22, -36], [34, -26]], mouth: 'grin' }) + `<rect x="826" y="540" width="44" height="30" rx="6" fill="#3C3C4A"/>` + lines(880, 540, 3, 14, -20, 22, '#3BA7F0', 4)
    + maeve(95, 624, 1.2) + trio({ twig: { look: [3, -2] }, maple: { look: [3, -2] }, moss: { look: [3, -2] } }),
  // 8 binary
  () => moor() + robot(800, 630, 1.8) + `<path d="M850 540 L920 470" stroke="${PSY}" stroke-width="5" stroke-dasharray="3 11" stroke-linecap="round"/>`
    + lens(1080, 350, 200, '<g transform="translate(-1080 -350)">' + [1, 0, 1, 1, 0, 0, 1, 0].map((b, i) => { const x = 975 + (i % 4) * 70, y = 300 + Math.floor(i / 4) * 110; return `<circle cx="${x}" cy="${y}" r="27" fill="${b ? '#FFD23F' : '#4A4E66'}"/>` + (b ? `<circle cx="${x}" cy="${y}" r="36" fill="#FFD23F" opacity=".3"/>` : '') + mark(x, y + 58, String(b), 26, b ? '#FFD23F' : '#9A9AA6'); }).join('') + '</g>', '#2B2F46')
    + maeve(95, 624, 1.2) + E('twig', 215, 626, 1.3, { look: [3, -2] }) + E('maple', 315, 630, 1.3, { look: [3, -2] }) + rings(450, 500, 40, 3) + E('moss', 450, 626, 1.7, { eyes: 'wide', armR: [40, -64] }),
  // 9 sensor
  () => moor() + robot(900, 640, 2.2) + `<path d="M990 560 L1120 520 M990 580 L1120 580 M990 600 L1120 630" stroke="#3BA7F0" stroke-width="6" stroke-dasharray="4 12" stroke-linecap="round"/>` + rock(1130, 1300, 430, 660, 4, 5)
    + mark(1010, 450, '!', 60, '#E4572E') + lines(900, 440, 3, 16, -90, 30, '#E4572E', 5) + P(JO, 760, 600, 'up', { s: 1.2, mouth: 'o' })
    + maeve(95, 624, 1.2) + trio({ twig: { look: [3, -2] }, maple: { look: [3, -2], mouth: 'o' }, moss: { look: [3, -2] } }),
  // 10 bug
  () => moor() + flag(1260, 620) + arrow(1100, 560, 1200, 560, '#5DB85B', 12) + robot(900, 640, 2, { flip: true }) + arrow(800, 560, 720, 560, '#E0362C', 12) + mark(700, 520, '✗', 50, '#E0362C')
    + ladybug(1010, 420, 2.6) + `<circle cx="1010" cy="420" r="58" fill="none" stroke="#FFD23F" stroke-width="6" stroke-dasharray="10 10"/>` + P(KAI, 1120, 640, 'hold', { s: 1.2, eyes: 'wide', mouth: 'o', flip: true })
    + K.thought(1180, 380, 70) + btn(1180, 380, 180, '#E0362C').replace(/68/g, '56') + waves(400, 480, 1090, 400, 6)
    + maeve(95, 624, 1.2) + E('maple', 215, 630, 1.3, { look: [3, -2] }) + E('moss', 315, 630, 1.3, { look: [3, -2] }) + rings(450, 500, 40, 3) + E('twig', 450, 626, 1.7, { eyes: 'closed', armL: [-27, -50], armR: [27, -50] }),
  // 11 satellite
  () => sky('#2B3A78', '#CFE3EA') + K.stars(4, 20, 160) + hills(470, '#A9D3A0', 4) + pine(40, 540, 1.2) + pine(1295, 548, 1.3) + ground(560, '#8FCF7E', 6) + satellite(1060, 150, 2)
    + `<path d="M1040 220 L930 470" stroke="#FFD23F" stroke-width="6" stroke-dasharray="4 14" stroke-linecap="round"/>` + [0, 1, 2].map(i => `<path d="M${1010 - i * 24} ${262 + i * 56} q26 -4 40 16" fill="none" stroke="#FFD23F" stroke-width="5" stroke-linecap="round"/>`).join('')
    + P(KAI, 900, 590, 'hold', { hands: [[20, -64], [30, -40]], look: [1, -1], mouth: 'grin' }) + `<rect x="920" y="486" width="22" height="20" rx="5" fill="#3C3C4A"/><circle cx="931" cy="496" r="4" fill="#5DB85B"/>`
    + `<circle cx="1190" cy="470" r="80" fill="#FFF8E7"/><path d="M1190 430 q28 0 28 28 q0 22 -28 50 q-28 -28 -28 -50 q0 -28 28 -28Z" fill="#E0362C"/><circle cx="1190" cy="458" r="11" fill="#fff"/>` + P(JO, 1080, 610, 'point', { s: 1.2 })
    + maeve(95, 624, 1.2) + trio({ twig: { look: [3, -3] }, maple: { look: [3, -3] }, moss: { look: [3, -3], mouth: 'o' } }),
  // 12 the day ends
  () => sky('#8FD3F4', '#FFF3C4') + sun(600, 150, 50) + lines(600, 150, 10, 90, 0, 36, '#FFE14D', 6) + hills(430, '#BFE3B0', 8) + hills(500, '#9FD78C', 3) + `<path d="M-10 520 q200 -30 420 10 t500 -10 t420 10 L1340 700 L-10 700Z" fill="#6EC6F0" opacity=".55"/>` + ground(580, '#8FCF7E', 6) + pine(40, 560, 1.2) + pine(1295, 570, 1.3)
    + chest(1010, 640, 1.2, true) + sp(1010, 560, 1.4, '#FFE14D') + P(JO, 880, 610, 'up', { s: 1.2, mouth: 'grin' }) + P(KAI, 1150, 612, 'hold', { s: 1.2, flip: true }) + `<path d="M1090 600 q-16 30 0 54 q22 8 40 0 q14 -26 0 -54Z" fill="#5DB85B"/>` + robot(1250, 650, 1.2, { flip: true })
    + maeve(95, 626, 1.25) + trio({ twig: { eyes: 'happy', ...UP }, maple: { eyes: 'happy', mouth: 'grin' }, moss: { eyes: 'happy' } }),
];
