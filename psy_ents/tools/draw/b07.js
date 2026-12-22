// Book 7: The Psy-Ents Build a Treehouse!
const K = require('./kit.js');
const { sky, ground, hills, E, P, UP, cloud, sun, tree, bush, flower, arrow, lines, mark, sp, sparks, rings, waves, slow, whirl, lift, board, snail, C, SW, PSY, signs } = K;
const NELL = { skin: '#F2C29B', hair: '#FFD23F', style: 'pony', shirt: '#E4572E', sleeve: '#E4572E', pants: '#3B6FD6', s: 1.5 };
const COLE = { skin: '#8D5A3B', hair: '#2A1A12', style: 'curly', shirt: '#5BC0DE', sleeve: '#5BC0DE', pants: '#3C3C4A', s: 1.5 };
const GRAMPS = { adult: true, skin: '#F2C29B', hair: '#E6E6EC', shirt: '#8A6A4A', sleeve: '#8A6A4A', pants: '#5A5A66', hat: 'sunhat', hatC: '#C9B07A', s: 1.4 };
// the big tree on the right-hand page
const bigTree = (x = 1120) => `<path d="M${x - 46} 640 Q${x - 30} 400 ${x - 60} 250 L${x + 60} 250 Q${x + 30} 400 ${x + 50} 640Z" fill="#8A5A36"/><path d="M${x - 40} 330 Q${x - 120} 300 ${x - 170} 250 M${x + 40} 340 Q${x + 120} 300 ${x + 180} 262" fill="none" stroke="#8A5A36" stroke-width="30" stroke-linecap="round"/>`
  + [[x - 200, 180, 90], [x - 60, 110, 120], [x + 90, 130, 110], [x + 210, 200, 80], [x, 200, 100]].map(([a, b, r], i) => `<circle cx="${a}" cy="${b}" r="${r}" fill="${i % 2 ? '#5DBE6E' : '#4FB36B'}"/>`).join('');
const yard = (o = {}) => sky(o.top, o.bot) + (o.sky || cloud(760, 120) + cloud(420, 320, 0.8)) + hills(480, o.hill || '#B8E89A', 5) + tree(40, 560, 1.1) + ground(560, o.g) + (o.noTree ? '' : bigTree(o.tx));
const stack = (x, y) => board(x, y, 200, 0) + board(x + 10, y - 24, 190, 0, '#C9975A') + board(x - 6, y - 48, 200, 0) + board(x + 4, y - 72, 180, 0, '#C9975A');
const house = (x, y, stage = 3) => `<rect x="${x - 150}" y="${y}" width="300" height="20" rx="6" fill="#C9975A"/>` + (stage > 1 ? `<rect x="${x - 120}" y="${y - 130}" width="240" height="130" fill="#D9A86A"/><path d="M${x - 120} ${y - 86} h240 M${x - 120} ${y - 44} h240" stroke="#B5844A" stroke-width="3"/><rect x="${x - 30}" y="${y - 90}" width="60" height="90" rx="8" fill="#8A5A36"/><rect x="${x + 50}" y="${y - 100}" width="46" height="46" rx="6" fill="#BFE8F7" stroke="#8A5A36" stroke-width="5"/>` : '') + (stage > 2 ? `<path d="M${x - 150} ${y - 130} L${x} ${y - 220} L${x + 150} ${y - 130}Z" fill="#E4572E"/>` : '')
  + `<path d="M${x - 130} ${y + 20} L${x - 60} ${y + 90} M${x + 130} ${y + 20} L${x + 60} ${y + 90}" stroke="#B5844A" stroke-width="14" stroke-linecap="round"/>`;
const ladder = (x, y0, y1) => `<path d="M${x - 18} ${y0} L${x - 18} ${y1} M${x + 18} ${y0} L${x + 18} ${y1}" stroke="#B5844A" stroke-width="8" stroke-linecap="round"/>` + Array.from({ length: Math.floor((y1 - y0) / 34) }, (_, i) => `<line x1="${x - 18}" y1="${y0 + 20 + i * 34}" x2="${x + 18}" y2="${y0 + 20 + i * 34}" stroke="#B5844A" stroke-width="7"/>`).join('');
const crew = (o = {}) => E('willow', 95, 622, 1.3, o.willow || {}) + E('fern', 215, 626, 1.4, o.fern || {}) + E('maple', 325, 630, 1.4, o.maple || {}) + E('burr', 435, 632, 1.4, o.burr || {});
const toolbox = (x, y) => `<rect x="${x - 44}" y="${y - 40}" width="88" height="42" rx="6" fill="#E4572E"/><path d="M${x - 20} ${y - 40} q20 -26 40 0" fill="none" stroke="#3C3C4A" stroke-width="6"/><rect x="${x - 8}" y="${y - 26}" width="16" height="10" rx="2" fill="#FFC531"/>`;

exports.coverFrom = [12, 'L'];
exports.cover = () => `<g>` + sky() + cloud(120, 330, 0.8) + hills(480, '#B8E89A', 5) + ground(560) + `</g>` + `<g transform="translate(-760 40)">${bigTree(1120) + house(1120, 400, 3) + ladder(1010, 420, 600)}</g>`
  + P(NELL, 520, 560, 'wave', { mouth: 'grin' }) + P(COLE, 610, 570, 'up') + E('fern', 110, 620, 1.4, { look: [3, -3], mouth: 'grin' }) + E('maple', 215, 624, 1.4, { look: [3, -3], armR: [38, -56] }) + E('burr', 320, 628, 1.4, { look: [3, -3], mouth: 'grin' });
exports.spreads = [
  // 1 the day begins
  () => yard() + stack(820, 620) + toolbox(700, 640) + P(GRAMPS, 960, 560, 'point', { flip: true }) + P(NELL, 1230, 560, 'up', { mouth: 'grin' }) + P(COLE, 1300, 580, 'wave', { flip: true })
    + crew({ willow: { look: [3, 0] }, fern: { look: [3, -1], mouth: 'grin' }, maple: { look: [3, -1] }, burr: { look: [3, -1], mouth: 'grin' } }),
  // 2 design
  () => yard({ noTree: true }) + `<rect x="730" y="170" width="300" height="230" rx="8" fill="#fff" transform="rotate(-4 880 285)"/><g transform="rotate(-4 880 285)" fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="M880 380 L880 300" stroke="#8A5A36" stroke-width="12"/><path d="M800 300 h160 v-70 h-160Z" stroke="#E4572E" stroke-width="6"/><path d="M790 230 L880 190 L970 230" stroke="#3B6FD6" stroke-width="6"/><path d="M930 300 l30 60" stroke="#5DB85B" stroke-width="6"/></g>`
    + P(COLE, 800, 560, 'hold', { hands: [[20, -30], [30, -44]], look: [1, -2] }) + `<rect x="826" y="500" width="10" height="34" rx="4" fill="#E4572E" transform="rotate(20 831 517)"/>`
    + `<g transform="rotate(9 1090 520)"><path d="M1040 620 L1040 440 L1140 440 L1140 620" fill="none" stroke="#C9975A" stroke-width="16" stroke-linejoin="round"/></g>` + lines(1160, 440, 3, 16, -30, 30, '#E4572E', 5) + arrow(1160, 530, 1200, 530, '#FF8A1F', 9)
    + `<path d="M1230 620 L1230 440 L1320 440 L1320 620 M1230 620 L1320 440" fill="none" stroke="#C9975A" stroke-width="16" stroke-linejoin="round"/>` + sp(1276, 400, 1.3, '#FFE14D')
    + crew({ fern: { look: [3, -2] }, maple: { look: [3, -2] }, burr: { look: [3, -2] } }),
  // 3 measure
  () => yard({ noTree: true }) + board(1010, 470, 560, 0) + `<rect x="730" y="420" width="520" height="26" fill="#FFD23F"/>` + Array.from({ length: 27 }, (_, i) => `<line x1="${740 + i * 19.5}" y1="420" x2="${740 + i * 19.5}" y2="${i % 6 === 0 ? 440 : 431}" stroke="#3C3C4A" stroke-width="3"/>`).join('')
    + [1, 2, 3, 4].map(i => mark(740 + i * 117, 408, String(i), 34, '#3C3C4A')).join('') + `<rect x="1240" y="408" width="50" height="50" rx="10" fill="#E4572E"/>`
    + P(NELL, 740, 560, 'hold', { hands: [[-6, -60], [10, -52]] }) + P(GRAMPS, 1250, 560, 'stand', { hands: [[-6, -70], [20, -8]] })
    + crew({ fern: { look: [3, -2] }, maple: { look: [3, -2], mouth: 'o' }, burr: { look: [3, -2] } }),
  // 4 fraction
  () => yard({ noTree: true }) + board(1010, 300, 480, 0) + `<line x1="1010" y1="270" x2="1010" y2="330" stroke="#E4572E" stroke-width="6" stroke-dasharray="6 8"/>` + arrow(1010, 340, 1010, 400, '#FF8A1F', 11)
    + board(880, 450, 236, 0) + board(1140, 450, 236, 0) + mark(880, 520, '½', 60, '#E4572E') + mark(1140, 520, '½', 60, '#E4572E')
    + `<g transform="translate(1250 250) rotate(-30)"><path d="M-70 0 L60 0 L60 26 L-70 12Z" fill="#C9CED6"/><rect x="50" y="-14" width="50" height="50" rx="12" fill="#E4572E"/></g>`
    + P(COLE, 760, 590, 'up', { mouth: 'grin' }) + P(GRAMPS, 1270, 580, 'stand') + crew({ fern: { look: [3, -2] }, maple: { look: [3, -2] }, burr: { look: [3, -2], mouth: 'grin' } }),
  // 5 wedge
  () => yard({ noTree: true }) + slow(1000, 400, 300, 240) + `<path d="M720 430 L960 430 L1000 560 L1040 430 L1290 430 L1290 660 L720 660Z" fill="#D9A86A"/><path d="M760 500 q80 -10 160 0 M1080 520 q80 -10 170 0 M760 600 q200 -14 480 0" fill="none" stroke="#B5844A" stroke-width="4" stroke-linecap="round"/>`
    + `<path d="M976 210 L1024 210 L1024 430 L1000 548 L976 430Z" fill="#8C8C96"/><rect x="950" y="186" width="100" height="26" rx="8" fill="#6E6E78"/>` + arrow(930, 470, 860, 470, '#FF8A1F', 10) + arrow(1070, 470, 1140, 470, '#FF8A1F', 10)
    + `<g transform="translate(1130 150) rotate(20)"><rect x="-50" y="-26" width="100" height="52" rx="10" fill="#5A5A66"/><rect x="-10" y="26" width="20" height="120" rx="8" fill="#B5844A"/></g>` + lines(1000, 180, 3, 16, -90, 40, '#FFC531', 5)
    + E('willow', 95, 622, 1.2) + E('fern', 200, 626, 1.2, { look: [3, -2] }) + E('maple', 290, 630, 1.2, { look: [3, -2] }) + rings(440, 490, 40, 3) + E('burr', 440, 620, 1.7, { eyes: 'closed', armL: [-27, -50], armR: [27, -50] }),
  // 6 screw
  () => yard({ noTree: true }) + `<g transform="translate(940 380)"><rect x="-70" y="-190" width="140" height="40" rx="14" fill="#6E6E78"/><rect x="-8" y="-186" width="16" height="30" fill="#3C3C4A"/><path d="M-30 -150 L30 -150 L22 180 L0 230 L-22 180Z" fill="#A9A9B5"/>${Array.from({ length: 9 }, (_, i) => `<path d="M-36 ${-120 + i * 34} L36 ${-136 + i * 34}" stroke="#E4572E" stroke-width="10" stroke-linecap="round"/>`).join('')}</g>`
    + `<path d="M1040 240 A120 60 0 0 1 1100 330" fill="none" stroke="#FF8A1F" stroke-width="9" stroke-linecap="round"/>` + arrow(1096, 316, 1100, 344) + snail(1200, 600, 2.4)
    + P(NELL, 760, 580, 'point', { look: [2, -1] }) + crew({ fern: { look: [3, -2] }, maple: { look: [3, -2] }, burr: { look: [3, -2] } }),
  // 7 angle
  () => yard({ noTree: true }) + board(900, 520, 380, 0) + board(1090, 350, 360, 90) + `<path d="M1010 509 A70 70 0 0 0 1079 440" fill="none" stroke="#E4572E" stroke-width="9"/><rect x="1045" y="475" width="34" height="34" fill="none" stroke="#E4572E" stroke-width="6"/>`
    + `<path d="M1180 380 L1180 510 L1290 510" fill="none" stroke="#3B6FD6" stroke-width="20" stroke-linejoin="miter"/>` + P(GRAMPS, 1240, 590, 'stand', { hands: [[-30, -60], [20, -8]] }) + P(COLE, 760, 600, 'point', { look: [2, -1] })
    + crew({ fern: { look: [3, -2] }, maple: { look: [3, -2] }, burr: { look: [3, -2] } }),
  // 8 triangle
  () => yard({ noTree: true }) + `<g transform="skewX(-14) translate(140 0)"><path d="M760 600 L760 380 L940 380 L940 600" fill="none" stroke="#C9975A" stroke-width="20" stroke-linejoin="round"/></g>` + lines(800, 360, 3, 18, -150, 30, '#E4572E', 5) + lines(1010, 360, 3, 18, -30, 30, '#E4572E', 5)
    + `<path d="M1080 600 L1080 380 L1270 380 L1270 600" fill="none" stroke="#C9975A" stroke-width="20" stroke-linejoin="round"/><path d="M1080 600 L1270 380" stroke="#B5844A" stroke-width="20" stroke-linecap="round"/><path d="M1096 574 L1096 400 L1246 400Z" fill="#FFD23F" opacity=".55"/>` + sp(1180, 330, 1.5, '#FFE14D')
    + P(NELL, 1010, 610, 'up', { mouth: 'grin', s: 1.2 }) + crew({ fern: { look: [3, -2] }, maple: { look: [3, -2], mouth: 'grin' }, burr: { look: [3, -2] } }),
  // 9 material
  () => yard({ noTree: true }) + signs(800, 330, [board(0, 0, 120, -12), `<path d="M-40 10 q20 -50 40 0 t40 0" fill="none" stroke="#C9A36A" stroke-width="12" stroke-linecap="round"/>`, `<path d="M0 -40 L0 0 q0 36 -30 30 q-20 -6 -14 -26" fill="none" stroke="#8C8C96" stroke-width="12" stroke-linecap="round"/>`], 210).replace(/r="88\.2"/g, 'r="88"')
    + board(800, 560, 220, 0) + `<path d="M1010 470 L1010 600 M970 600 h80" stroke="#C9A36A" stroke-width="9" stroke-linecap="round"/><rect x="965" y="596" width="90" height="14" rx="6" fill="#B5844A"/>` + `<path d="M1220 480 L1220 540 q0 40 -34 34" fill="none" stroke="#8C8C96" stroke-width="12" stroke-linecap="round"/><rect x="1196" y="592" width="46" height="46" rx="8" fill="#E4572E"/>`
    + P(COLE, 1110, 600, 'point', { s: 1.2 }) + crew({ fern: { look: [3, -2] }, maple: { look: [3, -2] }, burr: { look: [3, -2] } }),
  // 10 assembly
  () => yard() + house(1120, 400, 2) + ladder(1010, 420, 620) + board(860, 330, 180, -8) + lift(860, 356, 150) + sparks(860, 330, 110, 6, 2)
    + P(NELL, 760, 580, 'stand', { eyes: 'wide', mouth: 'o', look: [2, -3] }) + mark(790, 440, '?', 46, '#E4572E') + P(COLE, 1150, 362, 'hold', { s: 1.1, hands: [[-30, -30], [-20, -20]] })
    + waves(380, 500, 780, 370, 6) + E('willow', 95, 622, 1.2) + E('maple', 200, 626, 1.2, { look: [3, -2] }) + E('burr', 290, 630, 1.2, { look: [3, -2] }) + rings(440, 490, 40, 3) + E('fern', 440, 620, 1.7, { eyes: 'closed', armL: [-22, -72], armR: [40, -64] }),
  // 11 recycle
  () => yard({ noTree: true }) + `<circle cx="830" cy="360" r="120" fill="#FFF8E7"/><path d="M760 420 L770 320 L900 300 L910 420Z" fill="#C9975A"/><path d="M750 322 L840 262 L920 300" fill="none" stroke="#8A5A36" stroke-width="12" stroke-linejoin="round"/><path d="M800 420 l6 -70 M850 420 l-4 -80 M780 360 l120 -10" stroke="#8A5A36" stroke-width="4"/>`
    + `<path d="M970 340 A90 90 0 0 1 1070 340" fill="none" stroke="#5DB85B" stroke-width="14" stroke-linecap="round"/>` + arrow(1060, 332, 1086, 350, '#5DB85B', 12)
    + `<g transform="translate(110 100) scale(.92)">${bigTree(1190) + house(1190, 400, 3)}</g>` + P(GRAMPS, 760, 590, 'point') + crew({ fern: { look: [3, -2] }, maple: { look: [3, -2] }, burr: { look: [3, -2] } }),
  // 12 the day ends
  () => yard({ top: '#FF9E6B', bot: '#FFE7B0', hill: '#9FD27F', g: '#86C866', tx: 330, sky: sun(760, 460, 54, '#FFC531') }) + `<g transform="translate(-790 60)">${house(1120, 400, 3) + ladder(1010, 420, 580)}</g>`
    + P(NELL, 240, 590, 'stand', { hands: [[30, -30], [40, -10]], eyes: 'closed', s: 1.3 }) + P(COLE, 420, 592, 'stand', { hands: [[-40, -10], [-30, -30]], eyes: 'closed', s: 1.3 })
    + E('maple', 560, 380, 1.3, { mouth: 'grin', ...UP, rot: 8 }) + whirl(552, 364, 1.2)
    + E('willow', 800, 630, 1.2, { eyes: 'happy' }) + E('fern', 900, 634, 1.3, { eyes: 'happy', mouth: 'grin' }) + E('burr', 1000, 636, 1.3, { eyes: 'happy' }) + flower(1150, 630) + flower(1250, 640, '#FFD23F'),
];
