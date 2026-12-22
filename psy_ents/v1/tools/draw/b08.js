// Book 8: The Psy-Ents Cook Dinner!
const K = require('./kit.js');
const { sky, ground, hills, E, P, UP, pine, arrow, lines, mark, sp, sparks, rings, waves, lens, lift, glow, stars, fire, pot, jug, lemon, log, C, SW, PSY, signs } = K;
const TESS = { skin: '#D9A06B', hair: '#3A2418', style: 'long', shirt: '#FF8A3D', sleeve: '#FF8A3D', pants: '#3B6FD6', s: 1.5 };
const RAY = { skin: '#D9A06B', hair: '#3A2418', shirt: '#5DB85B', sleeve: '#5DB85B', pants: '#3C3C4A', s: 1.5 };
const dusk = (o = {}) => sky(o.top || '#4A4E94', o.bot || '#FFB37A') + stars(7, 24, 200) + hills(470, '#5E8C5A', 2) + pine(40, 520, 1.2, '#2F5E49') + pine(1290, 530, 1.4, '#2F5E49') + pine(660, 500, 0.9, '#2F5E49') + ground(560, '#5FA35F', 3, '#4E8F52');
const campfire = (x = 1000, y = 610, s = 1.2) => `<circle cx="${x}" cy="${y - 50}" r="${130 * s}" fill="#FFB347" opacity=".18"/>` + fire(x, y, s);
const maeve = (x, y, s = 1.2, o = {}) => glow(x, y - 70 * s, 78 * s, 96 * s) + sparks(x, y - 70 * s, 90 * s, 5, 4) + E('maeve', x, y, s, o);
const trio = (o = {}) => E('pip', 215, 628, 1.4, o.pip || {}) + E('fern', 325, 628, 1.4, o.fern || {}) + E('reed', 435, 630, 1.35, o.reed || {});
const dough = (x, y, s = 1, puff = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse cy="${-30 - puff * 22}" rx="${50 + puff * 6}" ry="${24 + puff * 22}" fill="#F3DFB8"/><path d="M-64 -30 L64 -30 Q60 16 0 18 Q-60 16 -64 -30Z" fill="#3BA7F0"/></g>`;
const zoom = (x, y, r, inner, bg = '#2B2F66') => `<defs><clipPath id="zz"><circle cx="${x}" cy="${y}" r="${r}"/></clipPath></defs><circle cx="${x}" cy="${y}" r="${r + 10}" fill="${PSY}" opacity=".35"/><g clip-path="url(#zz)"><rect x="${x - r}" y="${y - r}" width="${2 * r}" height="${2 * r}" fill="${bg}"/>${inner}</g><circle cx="${x}" cy="${y}" r="${r}" fill="none" stroke="${PSY}" stroke-width="7" stroke-dasharray="16 10" stroke-linecap="round"/>` + sp(x + r * 0.8, y - r * 0.8, 1.2) + sp(x - r * 0.9, y + r * 0.6, 1, '#D9C2FF');
const plain = (x, y, r, inner, bg = '#FFF8E7') => `<circle cx="${x}" cy="${y}" r="${r}" fill="${bg}" stroke="#C9B07A" stroke-width="5"/>` + inner;
const atom = (x, y, r, c) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/><circle cx="${x - r * 0.3}" cy="${y - r * 0.3}" r="${r * 0.25}" fill="#fff" opacity=".7"/>`;
const h2o = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})">${atom(-26, 22, 15, '#fff') + atom(26, 22, 15, '#fff') + atom(0, 0, 26, '#E0564A')}<circle cx="-8" cy="-4" r="3" fill="${C.ink}"/><circle cx="8" cy="-4" r="3" fill="${C.ink}"/><path d="M-7 6 q7 6 14 0" fill="none" stroke="${C.ink}" stroke-width="2.4" stroke-linecap="round"/></g>`;
const yeast = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse rx="22" ry="17" fill="#F3D27A"/><circle cx="18" cy="-12" r="9" fill="#F3D27A"/><circle cx="-7" cy="-3" r="2.6" fill="${C.ink}"/><circle cx="6" cy="-3" r="2.6" fill="${C.ink}"/><path d="M-6 5 q6 5 12 0" fill="none" stroke="${C.ink}" stroke-width="2.2" stroke-linecap="round"/></g>`;
const stick = (x, y, rot = -20, len = 170) => `<g transform="translate(${x} ${y}) rotate(${rot})"><line x1="0" y1="0" x2="${len}" y2="0" stroke="#8A5A36" stroke-width="7" stroke-linecap="round"/><path d="M${len - 56} 0 q8 -14 16 0 t16 0 t16 0" fill="none" stroke="#E0A85A" stroke-width="14" stroke-linecap="round"/></g>`;

exports.coverFrom = [1, 'R'];
exports.spreads = [
  // 1 the day begins
  () => dusk() + campfire(1000, 620, 1.2) + `<path d="M930 450 L1000 560 L1070 450" fill="none" stroke="#3C3C4A" stroke-width="7" stroke-linecap="round"/>` + pot(1000, 520, 0.9) + log(1220, 640, 150) + dough(1220, 612, 0.8, 0.3) + jug(760, 640, 1)
    + P(TESS, 850, 560, 'up', { mouth: 'grin' }) + P(RAY, 1130, 570, 'hold', { flip: true }) + maeve(95, 624, 1.25) + trio({ pip: { look: [3, -1], mouth: 'grin' }, fern: { look: [3, -1] }, reed: { look: [3, -1] } }),
  // 2 atom
  () => dusk() + E('pip', 720, 620, 1.3, { mouth: 'grin' }) + arrow(770, 560, 800, 540, PSY, 6) + E('pip', 830, 560, 0.8) + arrow(862, 520, 886, 500, PSY, 6) + E('pip', 906, 506, 0.45) + sparks(830, 500, 80, 6, 3)
    + zoom(1100, 360, 190, [[980, 260, 44, '#E0564A'], [1090, 240, 34, '#3BA7F0'], [1190, 300, 50, '#FFD23F'], [1010, 380, 36, '#5DB85B'], [1210, 430, 38, '#E0564A'], [1000, 480, 46, '#3BA7F0'], [1120, 520, 30, '#FFD23F']].map(a => atom(...a)).join('') + E('pip', 1110, 440, 1.3, { eyes: 'wide', mouth: 'o', ...UP }))
    + maeve(95, 624, 1.2) + E('fern', 260, 628, 1.4, { look: [3, -2] }) + E('reed', 380, 630, 1.35, { look: [3, -2], mouth: 'o' }),
  // 3 molecule
  () => dusk() + pot(760, 620, 1.1) + `<path d="M800 560 L960 470" stroke="${PSY}" stroke-width="5" stroke-dasharray="3 11" stroke-linecap="round"/>`
    + zoom(1090, 360, 200, h2o(1000, 280, 1.5, -10) + h2o(1180, 300, 1.4, 20) + h2o(1040, 450, 1.5, 12) + h2o(1200, 470, 1.3, -24) + E('pip', 1100, 380, 0.9, { mouth: 'grin', armL: [-36, -30], armR: [36, -30] }))
    + maeve(95, 624, 1.2) + E('fern', 260, 628, 1.4, { look: [3, -2] }) + E('reed', 380, 630, 1.35, { look: [3, -2] }),
  // 4 mixture
  () => dusk() + `<circle cx="1010" cy="390" r="220" fill="#3C3C4A"/><circle cx="1010" cy="390" r="194" fill="#E8A33D"/>`
    + [[900, 320], [960, 470], [1100, 300], [1130, 450], [1020, 380], [940, 400], [1070, 520]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="15" fill="#5DB85B"/>`).join('') + [[980, 290], [1150, 370], [900, 460], [1040, 460]].map(([x, y], i) => `<ellipse cx="${x}" cy="${y}" rx="22" ry="13" fill="#B56A4A" transform="rotate(${i * 40} ${x} ${y})"/>`).join('') + [[1060, 340], [940, 350], [1000, 520], [1120, 520]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="18" fill="#FF8A3D"/>`).join('')
    + `<path d="M1010 390 L1230 170" stroke="#C9975A" stroke-width="18" stroke-linecap="round"/><ellipse cx="1010" cy="390" rx="34" ry="24" fill="#C9975A"/>` + lift(1130, 280, 150) + sparks(1140, 260, 90, 6, 5) + `<path d="M930 300 A120 120 0 0 1 1100 300" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round" opacity=".8"/>`
    + P(RAY, 760, 580, 'stand', { eyes: 'wide', mouth: 'o', look: [2, -2] }) + waves(380, 500, 900, 330, 6)
    + maeve(95, 624, 1.2) + E('pip', 215, 628, 1.3, { look: [3, -2] }) + rings(330, 500, 40, 3) + E('fern', 330, 628, 1.6, { eyes: 'closed', armL: [-22, -72], armR: [40, -64] }) + E('reed', 460, 630, 1.3, { look: [3, -2] }),
  // 5 dissolve
  () => dusk() + `<path d="M900 300 L1180 300 L1150 600 L930 600Z" fill="#DFF3FB" stroke="#9CCFE5" stroke-width="6"/><path d="M910 380 L1170 380 L1148 594 L932 594Z" fill="#BFE8F7"/>`
    + [[1000, 250, 1], [1040, 220, 1], [1080, 262, 1], [1020, 330, 0.8], [1060, 400, 0.6], [1010, 450, 0.4], [1080, 500, 0.25], [1040, 550, 0.12]].map(([x, y, o]) => `<rect x="${x - 9}" y="${y - 9}" width="18" height="18" rx="3" fill="#fff" opacity="${o}" stroke="#C9CED6" stroke-width="${o > 0.7 ? 2 : 0}"/>`).join('')
    + `<path d="M1090 170 L1150 110" stroke="#C9CED6" stroke-width="12" stroke-linecap="round"/><ellipse cx="1080" cy="184" rx="26" ry="14" fill="#C9CED6"/>` + mark(1240, 420, '?', 70, '#FFF8E7')
    + P(TESS, 780, 580, 'hold', { hands: [[20, -44], [30, -30]], eyes: 'happy' }) + `<rect x="806" y="508" width="26" height="32" rx="5" fill="#DFF3FB" stroke="#9CCFE5" stroke-width="3"/>`
    + maeve(95, 624, 1.2) + trio({ pip: { look: [3, -2] }, fern: { look: [3, -2] }, reed: { look: [3, -2] } }),
  // 6 acid
  () => dusk() + P(RAY, 1010, 500, 'stand', { s: 3, eyes: 'closed', mouth: 'sour', hands: [[-21, -5], [26, -40]] }) + lemon(1090, 384, 2.4) + lines(1010, 250, 5, 26, -90, 26, '#FFE14D', 6) + [[880, 330], [1150, 300], [900, 250]].map(([x, y]) => K.drop(x, y, 0.8).replace(/#5BB8F0/g, '#FFE14D')).join('')
    + maeve(95, 624, 1.2) + trio({ pip: { look: [3, -2], mouth: 'grin' }, fern: { look: [3, -2], mouth: 'o' }, reed: { look: [3, -2], mouth: 'grin' } }),
  // 7 reaction
  () => dusk() + jug(1010, 600, 3.6, true) + [[900, 250, 16], [1130, 230, 12], [960, 180, 10], [1080, 150, 14], [1180, 330, 9], [860, 340, 8]].map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#fff" stroke="#9CCFE5" stroke-width="3"/>`).join('')
    + `<path d="M900 560 q20 40 -10 70 M1110 570 q-10 40 20 60" fill="none" stroke="#FFE98A" stroke-width="14" stroke-linecap="round"/>` + P(TESS, 780, 570, 'up', { mouth: 'o', eyes: 'wide' }) + `<rect x="1196" y="560" width="70" height="80" rx="8" fill="#FF8A3D"/><rect x="1206" y="582" width="50" height="30" rx="4" fill="#fff"/>`
    + maeve(95, 624, 1.2) + trio({ pip: { mouth: 'o', eyes: 'wide', ...UP }, fern: { look: [3, -2], mouth: 'grin' }, reed: { look: [3, -2] } }),
  // 8 microbe
  () => dusk() + log(1010, 610, 420, 1.3) + dough(1080, 572, 2.2, 0.7) + E('reed', 880, 580, 1.5, { rot: 16, eyes: 'closed', mouth: 'smile', armR: [36, -40] }) + rings(940, 470, 24, 2)
    + `<path d="M1150 440 L1190 330" stroke="#C9B07A" stroke-width="5" stroke-dasharray="3 11" stroke-linecap="round"/>` + plain(1210, 220, 106, yeast(1170, 190, 1.3) + yeast(1250, 220, 1.1) + yeast(1190, 266, 1.2) + yeast(1140, 240, 0.8))
    + maeve(95, 624, 1.2) + E('pip', 250, 628, 1.4, { look: [3, -2] }) + E('fern', 370, 628, 1.4, { look: [3, -2] }),
  // 9 gas
  () => dusk() + `<path d="M760 560 Q760 180 1020 180 Q1280 180 1280 560Z" fill="#F3DFB8"/><path d="M740 560 L1300 560 Q1290 650 1020 656 Q750 650 740 560Z" fill="#3BA7F0"/>`
    + [[880, 420, 46], [1000, 300, 56], [1130, 400, 50], [1010, 470, 34], [900, 300, 26], [1200, 500, 30], [1120, 260, 24], [840, 510, 22]].map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#FFF8E7" stroke="#E0C48A" stroke-width="4"/>`).join('')
    + yeast(950, 520, 1.3) + yeast(1090, 510, 1.2) + yeast(1180, 330, 1) + arrow(1000, 250, 1000, 200, '#FF8A1F', 9) + arrow(860, 300, 830, 260, '#FF8A1F', 9) + arrow(1190, 290, 1220, 250, '#FF8A1F', 9)
    + maeve(95, 624, 1.2) + trio({ pip: { look: [3, -2] }, fern: { look: [3, -2] }, reed: { look: [3, -2], mouth: 'grin', armR: [36, -56] } }),
  // 10 heat
  () => dusk() + `<circle cx="1010" cy="560" r="170" fill="#FFB347" opacity=".2"/><ellipse cx="1010" cy="620" rx="150" ry="30" fill="#3C3C4A"/>` + [[920, 612], [980, 622], [1040, 610], [1100, 620]].map(([x, y]) => `<ellipse cx="${x}" cy="${y}" rx="26" ry="13" fill="#FF6B2A"/>`).join('')
    + [0, 1, 2, 3].map(i => `<path d="M${930 + i * 54} 580 q-12 -24 0 -48 q12 -24 0 -48" fill="none" stroke="#E0362C" stroke-width="6" stroke-linecap="round"/>`).join('') + arrow(1010, 470, 1010, 430, '#E0362C', 9)
    + stick(820, 470, -16, 200) + P(TESS, 780, 560, 'hold', { hands: [[26, -52], [34, -40]] }) + `<g transform="translate(2020 0) scale(-1 1)">${stick(820, 450, -16, 200) + P(RAY, 780, 560, 'hold', { hands: [[26, -58], [34, -46]], mouth: 'grin' })}</g>`
    + maeve(95, 624, 1.2) + trio({ pip: { look: [3, -2] }, fern: { look: [3, -2] }, reed: { look: [3, -2] } }),
  // 11 senses
  () => dusk() + campfire(1010, 640, 0.9) + signs(760, 300, [
      `<path d="M-4 -22 q-4 30 -16 34 q10 12 26 4" fill="none" stroke="#E0564A" stroke-width="7" stroke-linecap="round"/>`,
      `<path d="M-18 -10 q18 -12 36 0 q0 34 -18 36 q-18 -2 -18 -36Z" fill="#FF8FA3"/><line x1="0" y1="-8" x2="0" y2="16" stroke="#E0564A" stroke-width="3"/>`,
      `<path d="M-16 18 L-16 -8 M-6 18 L-6 -18 M4 18 L4 -20 M14 18 L14 -12 M-18 16 q18 14 34 0" fill="none" stroke="#D9A06B" stroke-width="8" stroke-linecap="round"/>`,
      `<path d="M8 -22 q-26 -4 -24 22 q4 20 20 18 M2 -6 q-10 6 0 16" fill="none" stroke="#D9A06B" stroke-width="7" stroke-linecap="round"/>`,
      `<path d="M-26 0 q26 -26 52 0 q-26 26 -52 0Z" fill="#fff" stroke="#3C3C4A" stroke-width="4"/><circle r="9" fill="#3B6FD6"/><circle r="4" fill="${C.ink}"/>`], 118)
    + log(860, 620, 150) + log(1170, 620, 150) + P(TESS, 850, 590, 'sit', { hands: [[16, -40], [24, -30]], eyes: 'happy' }) + P(RAY, 1180, 590, 'sit', { flip: true, hands: [[16, -40], [24, -30]], mouth: 'grin' })
    + `<ellipse cx="884" cy="538" rx="18" ry="10" fill="#E0A85A"/><ellipse cx="1146" cy="538" rx="18" ry="10" fill="#E0A85A"/>`
    + maeve(95, 624, 1.2) + trio({ pip: { eyes: 'happy', mouth: 'grin' }, fern: { eyes: 'happy' }, reed: { eyes: 'happy', mouth: 'grin' } }),
  // 12 the day ends
  () => dusk({ top: '#16224A', bot: '#4A4E94' }) + stars(3, 60, 420) + fire(1140, 630, 1, true) + `<path d="M780 660 Q900 500 1020 660Z" fill="#6B4423"/>` + lemon(880, 590, 1.2) + `<path d="M920 610 q14 -20 34 -8" fill="none" stroke="#FF8A3D" stroke-width="9" stroke-linecap="round"/>` + K.sprout(1040, 650, 1.4, 3) + P(TESS, 760, 590, 'hold', { hands: [[20, -20], [30, -10]], s: 1.2 })
    + maeve(110, 626, 1.3, { armL: [-46, -90] }) + trio({ pip: { eyes: 'happy' }, fern: { eyes: 'happy', mouth: 'grin' }, reed: { eyes: 'happy' } }),
];
