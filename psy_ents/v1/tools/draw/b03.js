// Book 3: The Psy-Ents Go Camping!
const K = require('./kit.js');
const { sky, ground, hills, E, P, UP, cloud, sun, tree, pine, arrow, lines, mark, sp, sparks, rings, waves, whirl, stars, tent, fire, moon, earth, telescope, owl, bat, glow, C, SW, PSY, signs, log } = K;
const MAX = { skin: '#F2C29B', hair: '#C9822B', shirt: '#E4572E', sleeve: '#E4572E', pants: '#3C3C4A', s: 1.5 };
const JUNE = { skin: '#D9A06B', hair: '#2A1A12', style: 'long', shirt: '#FFD23F', sleeve: '#FFD23F', pants: '#3B6FD6', s: 1.5 };
const night = (o = {}) => sky(o.top || '#16224A', o.bot || '#3A4F8A') + stars(o.seed || 5, o.n || 70, 430) + hills(470, '#27463B', 2) + pine(40, 520, 1.2, '#1F3B33') + pine(1290, 530, 1.4, '#1F3B33') + pine(640, 500, 0.9, '#1F3B33') + ground(560, '#3F6B4A', 3, '#335A3E');
const camp = (o = {}) => tent(1180, 590, 1.2) + (o.noFire ? '' : `<circle cx="960" cy="560" r="120" fill="#FFB347" opacity=".16"/>` + fire(960, 600, 1.1));
// Miss Maeve with her pretend glow
const maeve = (x, y, s = 1.3, o = {}) => glow(x, y - 70 * s, 78 * s, 96 * s) + sparks(x, y - 70 * s, 90 * s, 5, 4) + E('maeve', x, y, s, o);
const trio = (o = {}) => E('twig', 210, 624, 1.35, o.twig || {}) + E('reed', 320, 628, 1.35, o.reed || {}) + E('maple', 430, 630, 1.35, o.maple || {});
const moth = (x, y) => `<g transform="translate(${x} ${y})"><path d="M0 0 l-12 -9 l2 14Z M0 0 l12 -9 l-2 14Z" fill="#E8DCC0"/></g>`;
const bigStar = (x, y, s = 1) => sp(x, y, s, '#FFE98A');

exports.coverFrom = [1, 'R'];
exports.spreads = [
  // 1 the day begins
  () => sky('#F2706B', '#FFD9A0') + sun(1000, 470, 60, '#FFC531') + hills(470, '#5E8C5A', 2) + pine(40, 520, 1.2, '#2F5E49') + pine(1290, 530, 1.4, '#2F5E49') + pine(700, 500, 0.9, '#2F5E49') + ground(560, '#5FA35F', 3, '#4E8F52')
    + camp() + log(820, 632, 130) + P(JUNE, 800, 596, 'sit', { mouth: 'grin' }) + P(MAX, 1050, 620, 'sit', { flip: true })
    + maeve(95, 620, 1.3) + trio({ twig: { look: [3, 0] }, reed: { look: [3, 0], mouth: 'grin' }, maple: { look: [3, 0], armR: [38, -56] } }),
  // 2 rotation
  () => night() + sun(1250, 250, 34) + earth(950, 300, 120) + `<path d="M950 180 A120 120 0 0 0 950 420Z" fill="#0B1533" opacity=".6"/>`
    + `<path d="M840 150 A180 60 0 0 1 1070 150" fill="none" stroke="#FFD23F" stroke-width="8" stroke-linecap="round"/>` + arrow(1060, 146, 1084, 160, '#FFD23F', 7)
    + `<g transform="translate(950 180)">${tent(0, 0, 0.16)}</g>` + [0, 1, 2].map(i => `<line x1="1200" y1="${230 + i * 30}" x2="1100" y2="${250 + i * 40}" stroke="#FFE98A" stroke-width="5" stroke-linecap="round" opacity=".8"/>`).join('')
    + P(MAX, 1000, 596, 'pointUp', { look: [1, -2] }) + P(JUNE, 1120, 600, 'stand', { look: [0, -2] })
    + maeve(95, 620, 1.2) + rings(210, 520, 38, 3) + trio({ twig: { eyes: 'closed', armL: [-27, -50], armR: [27, -50] } }) + waves(270, 500, 940, 540, 6),
  // 3 star
  () => night({ n: 110, seed: 8 }) + bigStar(820, 120, 2.6) + bigStar(1010, 220, 1.8) + bigStar(1180, 110, 2) + bigStar(900, 330, 1.4) + bigStar(1260, 300, 1.5) + bigStar(730, 280, 1.2)
    + camp() + P(JUNE, 820, 596, 'pointUp', { look: [1, -2], mouth: 'grin' }) + P(MAX, 1060, 616, 'sit', { flip: true, look: [0, -2] })
    + maeve(95, 620, 1.2) + trio({ twig: { look: [3, -3] }, reed: { look: [3, -3], mouth: 'o' }, maple: { look: [3, -3] } }),
  // 4 moon phases
  () => night() + moon(1090, 150, 70, 0.25) + [0.15, 0.4, 0.7, 1].map((p, i) => moon(780 + i * 150, 360, 34, p)).join('') + `<path d="M770 414 L1240 414" stroke="#FFE98A" stroke-width="4" stroke-dasharray="3 12" stroke-linecap="round"/>` + arrow(1200, 414, 1250, 414, '#FFE98A', 5)
    + P(MAX, 880, 600, 'pointUp') + P(JUNE, 1000, 604, 'stand', { look: [1, -2] }) + tent(1200, 596, 1)
    + maeve(95, 620, 1.2) + trio({ twig: { look: [3, -3] }, reed: { look: [3, -3] }, maple: { look: [3, -3], mouth: 'o' } }),
  // 5 planet
  () => night({ seed: 12 }) + `<circle cx="820" cy="200" r="9" fill="#FFE1A8"/><circle cx="820" cy="200" r="20" fill="#FFE1A8" opacity=".3"/>` + `<path d="M840 214 L960 280" stroke="#FFF8E7" stroke-width="4" stroke-dasharray="3 10" stroke-linecap="round"/>`
    + `<circle cx="1060" cy="330" r="118" fill="#FFF8E7"/><circle cx="1060" cy="330" r="86" fill="#E8A86B"/><path d="M978 306 q82 -18 164 0 M976 340 q84 18 168 0 M990 372 q70 14 140 0" fill="none" stroke="#C97B4A" stroke-width="10" stroke-linecap="round"/><ellipse cx="1090" cy="352" rx="16" ry="9" fill="#E0564A"/>`
    + camp({}) + maeve(420, 624, 1.45, { look: [3, -3], armR: [46, -92], mouth: 'grin' }) + E('twig', 110, 624, 1.3, { look: [3, -3] }) + E('reed', 210, 628, 1.3, { look: [3, -3] }) + E('maple', 300, 630, 1.3, { look: [3, -3] }),
  // 6 orbit
  () => night() + `<circle cx="990" cy="520" r="150" fill="#FFB347" opacity=".14"/>` + fire(990, 600, 1.3)
    + `<ellipse cx="990" cy="520" rx="250" ry="92" fill="none" stroke="${PSY}" stroke-width="7" stroke-dasharray="16 12" stroke-linecap="round"/>` + E('maple', 1238, 546, 1.3, { rot: 14, mouth: 'grin', ...UP }) + sparks(1238, 470, 60, 5, 6) + arrow(770, 470, 800, 448, PSY, 7)
    + `<g transform="translate(1000 210)"><ellipse rx="150" ry="52" fill="none" stroke="#FFE98A" stroke-width="4"/><circle r="30" fill="#FFC531"/><circle cx="150" cy="0" r="14" fill="#4BA3E3"/><circle cx="-96" cy="-40" r="10" fill="#E8A86B"/></g>`
    + maeve(95, 620, 1.2) + E('twig', 220, 624, 1.35, { look: [3, -1] }) + E('reed', 330, 628, 1.35, { look: [3, -1], mouth: 'grin' }),
  // 7 galaxy
  () => night({ n: 40 }) + `<path d="M620 420 Q900 120 1345 60 L1345 190 Q960 230 760 470Z" fill="#fff" opacity=".2"/>` + stars(21, 120, 400).replace(/cx="(\d+\.?\d*)"/g, (m, x) => `cx="${700 + (+x) * 0.48}"`)
    + `<g transform="translate(1140 330)"><circle r="96" fill="#0B1533" stroke="#FFF8E7" stroke-width="6"/><path d="M0 0 q40 -50 -10 -70 q-70 -10 -70 60 q10 80 90 60 q70 -30 50 -100" fill="none" stroke="#FFF6C9" stroke-width="12" stroke-linecap="round"/><circle r="12" fill="#FFE98A"/></g>`
    + P(JUNE, 900, 620, 'star', { rot: -90, look: [0, -2], eyes: 'wide', mouth: 'o' }) + tent(1220, 606, 0.9)
    + maeve(95, 620, 1.2) + rings(210, 520, 38, 3) + trio({ twig: { eyes: 'closed', armL: [-27, -50], armR: [27, -50] } }) + waves(270, 520, 800, 600, 5),
  // 8 lens
  () => night() + moon(760, 130, 30, 1) + telescope(900, 540, 1.5) + P(MAX, 800, 590, 'hold', { hands: [[26, -36], [40, -26]], look: [2, -1] })
    + `<path d="M970 460 L1040 400" stroke="#FFF8E7" stroke-width="4" stroke-dasharray="3 10" stroke-linecap="round"/><circle cx="1140" cy="300" r="140" fill="#0B1533" stroke="#FFF8E7" stroke-width="8"/>` + moon(1140, 300, 110, 1) + `<circle cx="1180" cy="250" r="16" fill="#E8DDA6"/><circle cx="1100" cy="350" r="22" fill="#E8DDA6"/><circle cx="1190" cy="350" r="9" fill="#E8DDA6"/>`
    + P(JUNE, 700, 600, 'wave', { flip: true }) + maeve(95, 620, 1.2) + trio({ twig: { look: [3, -2] }, reed: { look: [3, -2] }, maple: { look: [3, -2], mouth: 'o' } }),
  // 9 burning
  () => night() + `<circle cx="980" cy="500" r="210" fill="#FFB347" opacity=".16"/>` + fire(980, 610, 2.2)
    + signs(830, 300, [`<rect x="-20" y="-8" width="40" height="16" rx="8" fill="#8A5A36"/>`, `<path d="M0 -20 q16 16 9 28 q-4 8 -9 8 q-7 0 -10 -8 q-5 -12 10 -28Z" fill="#FF8A1F"/>`, `<path d="M-18 -6 q10 -10 20 0 t18 0 M-18 8 q10 -10 20 0 t18 0" fill="none" stroke="#5BB8F0" stroke-width="5" stroke-linecap="round"/>`], 150).replace(/r="63"/g, 'r="50"')
    + mark(905, 316, '+', 44, '#FFF8E7') + mark(1055, 316, '+', 44, '#FFF8E7')
    + P(MAX, 760, 610, 'sit') + P(JUNE, 1220, 610, 'sit', { flip: true, mouth: 'grin' }) + maeve(95, 620, 1.2) + trio({ twig: { look: [3, -1] }, reed: { look: [3, -1] }, maple: { look: [3, -1] } }),
  // 10 nocturnal
  () => night() + moon(1230, 110, 44, 1) + `<path d="M1345 420 Q1000 400 760 440" fill="none" stroke="#3A2A22" stroke-width="30" stroke-linecap="round"/><path d="M1000 418 q-30 -50 -70 -60" fill="none" stroke="#3A2A22" stroke-width="14" stroke-linecap="round"/>`
    + owl(1090, 360, 2.2) + E('reed', 900, 426, 1.4, { look: [3, -1], mouth: 'grin', armR: [40, -56] }) + rings(960, 330, 22, 2)
    + bat(800, 200, 1.6) + bat(1000, 130, 1.1) + bat(1270, 250, 1.3) + moth(860, 560) + moth(1180, 520) + moth(1010, 600)
    + maeve(95, 620, 1.2) + E('twig', 220, 624, 1.35, { look: [3, -3] }) + E('maple', 330, 630, 1.35, { look: [3, -3], mouth: 'o' }),
  // 11 sound
  () => night() + `<path d="M1040 700 Q1100 330 1345 300 L1345 700Z" fill="#1F3B33"/>` + K.bareTree(760, 600, 1.5) + owl(716, 380, 1.3)
    + [0, 1, 2, 3, 4].map(i => `<path d="M${800 + i * 52} ${330 - i * 4} q30 50 0 100" fill="none" stroke="#FFF8E7" stroke-width="6" stroke-linecap="round" opacity="${0.95 - i * 0.14}"/>`).join('')
    + [0, 1, 2].map(i => `<path d="M${1090 - i * 50} ${470 + i * 6} q-26 40 0 80" fill="none" stroke="#FFD23F" stroke-width="5" stroke-linecap="round" stroke-dasharray="8 8" opacity="${0.9 - i * 0.2}"/>`).join('')
    + P(MAX, 900, 610, 'stand', { hands: [[-21, -5], [16, -62]], look: [-2, -1] })
    + maeve(95, 620, 1.2) + trio({ twig: { look: [3, -2] }, reed: { look: [3, -2], mouth: 'o', armR: [36, -60] }, maple: { look: [3, -2] } }),
  // 12 the day ends
  () => night({ n: 90 }) + tent(1180, 600, 1.1) + fire(960, 610, 1, true) + P(MAX, 820, 600, 'wave', { eyes: 'closed', mouth: 'o' })
    + maeve(110, 624, 1.3, { armL: [-46, -90] }) + trio({ twig: { eyes: 'happy' }, reed: { eyes: 'happy', mouth: 'grin' }, maple: { eyes: 'happy', armR: [38, -56] } }),
];
