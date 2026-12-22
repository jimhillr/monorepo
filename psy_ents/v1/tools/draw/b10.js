// Book 10: The Psy-Ents Go Sledding!
const K = require('./kit.js');
const { sky, E, P, UP, cloud, sun, arrow, lines, mark, sp, sparks, rings, waves, slow, lift, peek, glow, snowfall, snowGround, snowPine, bareTree, bear, hare, geese, sled, snowflake, thermo, drop, earth, tree, C, SW, PSY, signs } = K;
const HOPE = { skin: '#8D5A3B', hair: '#2A1A12', hat: 'beanie', hatC: '#E0362C', shirt: '#B04FCF', sleeve: '#B04FCF', pants: '#3B6FD6', mitt: '#E0362C', s: 1.5 };
const DEAN = { skin: '#F2C29B', hair: '#C9822B', hat: 'beanie', hatC: '#3BA7F0', shirt: '#FF8A3D', sleeve: '#FF8A3D', pants: '#3C3C4A', mitt: '#3BA7F0', s: 1.5 };
const snow = (o = {}) => sky(o.top || '#BFE3F7', o.bot || '#F4FAFF') + (o.noFall ? '' : snowfall(o.seed || 9, 46)) + `<path d="M-10 500 q220 -70 460 -10 t460 -10 t440 10 L1340 700 L-10 700Z" fill="#E3F1FB"/>` + snowPine(40, 548, 1.2) + snowPine(1296, 556, 1.3) + (o.mid === false ? '' : snowPine(660, 530, 0.9)) + snowGround(566, 3);
const SC = { scarf: true };
const trio = (o = {}) => E('reed', 215, 628, 1.35, { ...SC, ...(o.reed || {}) }) + E('burr', 325, 630, 1.4, { ...SC, ...(o.burr || {}) }) + E('fern', 435, 630, 1.4, { ...SC, ...(o.fern || {}) });
const willow = (o = {}) => E('willow', 95, 624, 1.3, { ...SC, ...o });
const crew = (o = {}) => willow(o.willow) + trio(o);
const slope = (c = '#F4FAFF') => `<path d="M690 300 Q900 320 1060 480 T1340 600 L1340 700 L690 700Z" fill="${c}"/><path d="M690 300 Q900 320 1060 480 T1340 600" fill="none" stroke="#D5E8F7" stroke-width="6"/>`;
const ice = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><rect x="-26" y="-26" width="52" height="52" rx="8" fill="#CFEFFF" stroke="#8CCBEA" stroke-width="4"/><path d="M-14 -12 l12 -8 M-14 2 l22 -16" stroke="#fff" stroke-width="5" stroke-linecap="round"/></g>`;
const puff = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" fill="#fff" stroke="#C9D8E4" stroke-width="3"><circle cx="-16" cy="4" r="14"/><circle cx="4" cy="-8" r="18"/><circle cx="22" cy="6" r="12"/></g>`;
const miniTree = (x, y, kind) => `<g transform="translate(${x} ${y})"><rect x="-6" y="-40" width="12" height="42" fill="#8A5A36"/>` + (kind === 3 ? `<path d="M0 -40 L-22 -70 M0 -40 L22 -72 M0 -44 L0 -84" stroke="#8A5A36" stroke-width="6" stroke-linecap="round"/><path d="M-30 2 q30 -12 60 0Z" fill="#fff"/>` : `<circle cy="-66" r="34" fill="${['#8EDB8A', '#3FA858', '#F08A3C'][kind]}"/>` + (kind === 0 ? [[-14, -72], [12, -58], [4, -84]].map(([a, b]) => `<circle cx="${a}" cy="${b}" r="6" fill="#FF8FB3"/>`).join('') : '')) + `</g>`;

exports.coverFrom = [4, 'R'];
exports.spreads = [
  // 1 the day begins
  () => snow() + P(HOPE, 860, 560, 'up', { mouth: 'grin' }) + P(DEAN, 1010, 566, 'hold', { hands: [[26, -20], [34, -10]] }) + `<path d="M1048 548 L1130 618" stroke="#C9A36A" stroke-width="5"/>` + sled(1190, 632, 1.3)
    + puff(900, 486, 0.7) + crew({ reed: { look: [3, -1] }, burr: { look: [3, -1], mouth: 'grin' }, fern: { look: [3, -1] } }),
  // 2 temperature
  () => snow() + thermo(1010, 520, 3.2, 0.22) + [0, 1, 2, 3, 4].map(i => `<line x1="1070" y1="${500 - i * 74}" x2="${i % 2 ? 1096 : 1110}" y2="${500 - i * 74}" stroke="#3C3C4A" stroke-width="6" stroke-linecap="round"/>`).join('')
    + sun(1200, 210, 30) + mark(1200, 280, 'hot', 32, '#E0362C') + snowflake(1200, 470, 34, '#3BA7F0', 6) + mark(1200, 550, 'cold', 32, '#3BA7F0') + arrow(940, 440, 940, 520, '#3BA7F0', 10)
    + P(HOPE, 800, 590, 'point', { look: [2, -2] }) + crew({ reed: { look: [3, -2] }, burr: { look: [3, -2] }, fern: { look: [3, -2], mouth: 'o' } }),
  // 3 insulation
  () => snow() + `<path d="M860 260 Q1010 200 1160 260 L1200 560 Q1010 610 820 560Z" fill="#B04FCF"/><path d="M896 290 Q1010 250 1124 290 L1150 530 Q1010 566 870 530Z" fill="#FFF8E7"/>`
    + [[930, 330], [1000, 310], [1080, 330], [920, 410], [1000, 400], [1090, 410], [930, 490], [1010, 500], [1100, 490]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="26" fill="#fff" stroke="#E6D9B8" stroke-width="3"/>`).join('')
    + [0, 1, 2].map(i => `<path d="M${960 + i * 50} 470 q-10 -22 0 -44 q10 -22 0 -44" fill="none" stroke="#E0362C" stroke-width="6" stroke-linecap="round"/>`).join('')
    + arrow(1280, 330, 1220, 350, '#3BA7F0', 10) + arrow(740, 330, 800, 350, '#3BA7F0', 10) + mark(1010, 250, '', 1) + `<path d="M1190 330 l-8 22 M830 330 l8 22" stroke="#3BA7F0" stroke-width="8" stroke-linecap="round"/>`
    + P(DEAN, 1250, 610, 'stand', { s: 1.2, eyes: 'happy', hands: [[-14, -30], [14, -30]] }) + crew({ reed: { look: [3, -2] }, burr: { look: [3, -2] }, fern: { look: [3, -2] } }),
  // 4 ramp
  () => snow({ mid: false }) + slope() + `<g transform="translate(960 398) rotate(34)">${sled(0, 0, 1.4)}${P(HOPE, -10, -34, 'sit', { s: 1.2, mouth: 'grin', hands: [[20, -34], [-20, -50]] })}</g>`
    + lines(880, 330, 4, 22, 200, 44, '#fff', 6) + arrow(1090, 470, 1200, 540, '#FF8A1F', 13) + `<path d="M700 640 L1300 640 L700 330Z" fill="none" stroke="#3BA7F0" stroke-width="5" stroke-dasharray="10 10" opacity="0"/>`
    + P(DEAN, 760, 268, 'up', { s: 1.1, mouth: 'grin' }) + crew({ reed: { look: [3, -2], mouth: 'grin' }, burr: { look: [3, -2] }, fern: { look: [3, -2] } }),
  // 5 crystal
  () => snow({ noFall: true }) + slow(1010, 360, 300, 250) + snowflake(1010, 360, 180, '#fff', 13) + snowflake(1010, 360, 180, '#BFE3F7', 4) + [[0, 6]].map(() => [0, 1, 2, 3, 4, 5].map(i => mark(1010 + 216 * Math.cos(i * Math.PI / 3 - Math.PI / 2), 372 + 216 * Math.sin(i * Math.PI / 3 - Math.PI / 2), String(i + 1), 34, '#3B6FD6')).join('')).join('')
    + snowflake(770, 200, 30) + snowflake(1260, 520, 26) + P(HOPE, 780, 610, 'hold', { s: 1.2, hands: [[24, -30], [10, -24]], look: [1, 0] })
    + willow() + E('reed', 200, 628, 1.2, { ...SC, look: [3, -2] }) + E('fern', 290, 630, 1.2, { ...SC, look: [3, -2] }) + rings(440, 490, 40, 3) + E('burr', 440, 622, 1.7, { ...SC, eyes: 'closed', armL: [-27, -50], armR: [27, -50] }),
  // 6 states of matter
  () => snow() + signs(830, 320, [ice(0, 0, 1.6), drop(0, 4, 2.2), puff(-2, 0, 1.6)], 190).replace(/r="79\.8"/g, 'r="80"') + mark(830, 448, 'solid', 34, '#3C3C4A') + mark(1020, 448, 'liquid', 34, '#3C3C4A') + mark(1210, 448, 'gas', 34, '#3C3C4A')
    + arrow(920, 320, 936, 320, '#FF8A1F', 9) + arrow(1110, 320, 1126, 320, '#FF8A1F', 9) + P(DEAN, 900, 600, 'stand', { s: 1.3, mouth: 'o' }) + puff(960, 520, 0.9) + P(HOPE, 1140, 600, 'point', { s: 1.3, flip: true })
    + crew({ reed: { look: [3, -2] }, burr: { look: [3, -2] }, fern: { look: [3, -2] } }),
  // 7 melt and freeze
  () => snow() + `<path d="M760 150 L1280 150 L1280 190 L760 190Z" fill="#8A5A36"/><path d="M760 150 L1280 150 L1280 168 L760 168Z" fill="#fff"/>` + [[820, 150], [900, 210], [980, 120], [1220, 170]].map(([x, h]) => `<path d="M${x - 16} 190 L${x + 16} 190 L${x} ${190 + h}Z" fill="#CFEFFF" stroke="#8CCBEA" stroke-width="3"/>`).join('') + drop(980, 350, 0.9) + drop(900, 440, 0.7)
    + P(HOPE, 1090, 470, 'stand', { s: 2.4, hands: [[30, -26], [-20, -6]], look: [2, 1], mitt: null }) + `<ellipse cx="1166" cy="400" rx="30" ry="14" fill="#fff" stroke="#C9D8E4" stroke-width="3"/>` + drop(1160, 450, 0.8) + drop(1176, 500, 0.6)
    + arrow(1240, 330, 1240, 400, '#E0362C', 9) + mark(1240, 310, 'melt', 30, '#E0362C') + arrow(760, 400, 760, 330, '#3BA7F0', 9) + mark(770, 440, 'freeze', 30, '#3BA7F0')
    + crew({ reed: { look: [3, -2] }, burr: { look: [3, -2] }, fern: { look: [3, -2] } }),
  // 8 seasons
  () => snow({ noFall: true }) + peek(1000, 250, 520, 170, '<g transform="translate(-1000 -250)">' + [0, 1, 2, 3].map(i => `<rect x="${740 + i * 130}" y="165" width="130" height="170" fill="${['#DFF7D8', '#BFEFA8', '#FFE2B8', '#E8F4FF'][i]}"/>` + miniTree(805 + i * 130, 318, i)).join('') + '</g>')
    + sun(1000, 500, 40) + `<ellipse cx="1000" cy="500" rx="250" ry="90" fill="none" stroke="#9AA6C9" stroke-width="4" stroke-dasharray="8 10"/>` + earth(750, 500, 36) + `<line x1="736" y1="452" x2="764" y2="548" stroke="#3C3C4A" stroke-width="5" stroke-linecap="round"/>` + earth(1250, 500, 36) + `<line x1="1236" y1="452" x2="1264" y2="548" stroke="#3C3C4A" stroke-width="5" stroke-linecap="round"/>`
    + rings(110, 470, 40, 3) + waves(170, 450, 740, 300, 5) + E('willow', 110, 624, 1.5, { ...SC, eyes: 'closed', armR: [40, -70] }) + trio({ reed: { look: [3, -3] }, burr: { look: [3, -3], mouth: 'o' }, fern: { look: [3, -3] } }),
  // 9 hibernation
  () => snow() + `<path d="M720 660 Q740 380 1010 370 Q1280 380 1300 660Z" fill="#fff"/><path d="M790 660 Q810 450 1010 440 Q1210 450 1230 660Z" fill="#6B4423"/><path d="M830 650 q180 -30 360 0" fill="none" stroke="#C9A36A" stroke-width="10" stroke-linecap="round"/>` + bear(1000, 600, 1.5)
    + mark(1150, 500, 'z', 34, '#fff') + mark(1180, 462, 'z', 44, '#fff') + mark(1216, 416, 'Z', 56, '#fff') + E('reed', 800, 380, 1.2, { ...SC, rot: 10, eyes: 'closed', armR: [36, -40] }) + rings(850, 300, 22, 2)
    + willow() + E('burr', 250, 630, 1.4, { ...SC, look: [3, -1] }) + E('fern', 370, 630, 1.4, { ...SC, look: [3, -1], mouth: 'o' }),
  // 10 adaptation
  () => snow() + bareTree(1230, 600, 1.4) + hare(980, 600, 3.2) + `<circle cx="980" cy="560" r="150" fill="none" stroke="#FFD23F" stroke-width="6" stroke-dasharray="12 12"/>` + lines(1150, 430, 3, 16, -40, 30, '#FFD23F', 5)
    + `<path d="M800 640 q20 -8 40 0 M850 620 q20 -8 40 0" stroke="#C9D8E4" stroke-width="6" stroke-linecap="round" fill="none"/>` + P(DEAN, 760, 560, 'point', { s: 1.2, look: [2, 0] })
    + crew({ reed: { look: [3, -1], mouth: 'grin' }, burr: { look: [3, -1] }, fern: { look: [3, -1] } }),
  // 11 migration
  () => snow({ top: '#9FCDEB', noFall: true, mid: false }) + geese(1010, 180, 2.2) + arrow(1150, 130, 1250, 100, '#FF8A1F', 10) + mark(1250, 170, 'south', 30, '#FF8A1F') + sun(1270, 300, 26)
    + snowPine(760, 600, 2) + E('reed', 760, 262, 1.1, { ...SC, ...UP, mouth: 'grin', look: [3, -3] }) + rings(812, 180, 22, 2) + P(HOPE, 1000, 600, 'pointUp', { s: 1.3 }) + P(DEAN, 1140, 604, 'wave', { s: 1.3, flip: true })
    + willow() + E('burr', 250, 630, 1.4, { ...SC, look: [3, -3] }) + E('fern', 370, 630, 1.4, { ...SC, look: [3, -3] }),
  // 12 the day ends
  () => snow({ top: '#2B3A78', bot: '#9FA8E0', noFall: true }) + K.stars(6, 30, 200) + P(HOPE, 800, 600, 'walk', { s: 1.2, flip: true }) + P(DEAN, 900, 604, 'walk', { s: 1.2, flip: true, hands: [[20, -20], [30, -8]] }) + `<path d="M930 590 L1010 630" stroke="#C9A36A" stroke-width="5"/>` + glow(1080, 630, 100, 40) + sled(1080, 636, 1.2) + sparks(1080, 620, 90, 5, 2)
    + `<path d="M720 650 q10 -6 20 0 M770 656 q10 -6 20 0" stroke="#C9D8E4" stroke-width="5" fill="none"/>` + waves(470, 560, 970, 620, 5)
    + willow({ eyes: 'happy' }) + E('reed', 215, 628, 1.35, { ...SC, eyes: 'happy' }) + E('burr', 325, 630, 1.4, { ...SC, eyes: 'happy', mouth: 'grin' }) + E('fern', 445, 630, 1.5, { ...SC, eyes: 'closed', armR: [40, -64] }),
];
