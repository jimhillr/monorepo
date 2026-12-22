// Book 4: The Psy-Ents Plant a Garden!
const K = require('./kit.js');
const { sky, ground, hills, E, P, UP, cloud, sun, tree, bush, flower, arrow, lines, mark, sp, sparks, rings, waves, lens, peek, bee, bird, butterfly, worm, beetle, ladybug, fox, snail, can, sprout, bloom, bean, leaf, C, SW, PSY, signs } = K;
const ROSE = { skin: '#F2C29B', hair: '#E4572E', style: 'buns', shirt: '#5DB85B', sleeve: '#5DB85B', pants: '#3B6FD6', hat: 'sunhat', s: 1.5 };
const LEE = { skin: '#B9774A', hair: '#2A1A12', style: 'curly', shirt: '#FFD23F', sleeve: '#FFD23F', pants: '#8E5BD9', s: 1.5 };
const bed = (x0 = 700, x1 = 1345, y = 560) => `<path d="M${x0} ${y} Q${(x0 + x1) / 2} ${y - 24} ${x1} ${y} L${x1} 700 L${x0 - 30} 700Z" fill="#8A5A36"/>` + [0, 1, 2].map(i => `<path d="M${x0 + 10} ${y + 34 + i * 34} Q${(x0 + x1) / 2} ${y + 14 + i * 34} ${x1} ${y + 34 + i * 34}" fill="none" stroke="#6B4423" stroke-width="5"/>`).join('');
const morn = (o = {}) => sky('#FFDFA0', '#C9ECF8') + sun(o.sx || 1210, o.sy || 150, 40) + cloud(820, 120, 0.8) + hills(480, '#B8E89A', 4) + tree(40, 560, 1.2) + ground(552) + (o.noBed ? '' : bed());
const trio = (o = {}) => E('pip', 220, 626, 1.4, o.pip || {}) + E('reed', 330, 628, 1.35, o.reed || {}) + E('moss', 440, 630, 1.4, o.moss || {});
const willow = (o = {}) => E('willow', 100, 622, 1.3, o);
const bigLeaf = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})"><path d="M0 100 Q-110 20 0 -110 Q110 20 0 100Z" fill="#5DB85B"/><path d="M0 100 L0 -90 M0 40 l-44 -30 M0 40 l44 -30 M0 -10 l-34 -26 M0 -10 l34 -26" fill="none" stroke="#3E9E4A" stroke-width="5" stroke-linecap="round"/></g>`;

exports.coverFrom = [1, 'R'];
exports.spreads = [
  // 1 the day begins
  () => morn() + P(ROSE, 860, 540, 'hold', { hands: [[18, -8], [26, 4]] }) + `<line x1="884" y1="520" x2="930" y2="610" stroke="#8A5A36" stroke-width="7" stroke-linecap="round"/><path d="M918 600 l24 -8 l8 30 l-20 6Z" fill="#8C8C96"/>`
    + P(LEE, 1100, 550, 'up', { mouth: 'grin' }) + sprout(980, 600, 1.2, 1) + sprout(1220, 610, 1.2, 2) + can(560, 640, 1.6)
    + willow({ look: [3, 0] }) + E('pip', 440, 640, 1.3, { look: [3, 0], mouth: 'grin' }) + E('reed', 250, 630, 1.3, { look: [3, 0] }) + E('moss', 350, 634, 1.3, { look: [3, 0] }) + flower(640, 620),
  // 2 seed
  () => morn() + `<circle cx="1050" cy="300" r="170" fill="#FFF8E7"/><path d="M930 250 q120 -120 240 0 q40 130 -70 130 q-60 -50 -120 0 q-90 0 -50 -130Z" fill="#B56A4A"/><path d="M950 262 q100 -96 200 0 q30 100 -56 100 q-50 -42 -100 0 q-70 0 -44 -100Z" fill="#F3D9A4"/>`
    + `<path d="M1000 300 q20 -50 70 -30 q30 20 10 50" fill="none" stroke="#6CCB7F" stroke-width="12" stroke-linecap="round"/>` + leaf(1082, 318, 12, 150, '#6CCB7F') + leaf(1000, 302, 10, -30, '#6CCB7F')
    + `<path d="M900 470 L960 420" stroke="#FFF8E7" stroke-width="5" stroke-dasharray="3 11" stroke-linecap="round"/>` + P(ROSE, 860, 550, 'hold', { hands: [[22, -26], [10, -16]], look: [2, 0] }) + bean(896, 512, 0.9) + P(LEE, 1220, 556, 'point', { flip: true })
    + willow() + trio({ pip: { look: [3, -2] }, reed: { look: [3, -2] }, moss: { look: [3, -2], mouth: 'o' } }),
  // 3 root
  () => morn({ noBed: true }) + `<path d="M690 470 L1345 470 L1345 700 L690 700Z" fill="#8A5A36"/><path d="M690 470 q160 -16 330 0 t330 0" fill="none" stroke="#6DBE55" stroke-width="16"/>`
    + sprout(1010, 470, 2.6, 3) + `<path d="M1010 474 q-10 60 -70 90 M1010 474 q20 70 80 100 M1010 474 q0 90 -10 170 M980 540 q-50 10 -80 50 M1050 560 q50 0 90 40 M1006 600 q-40 30 -50 70" fill="none" stroke="#FFF3DC" stroke-width="7" stroke-linecap="round"/>`
    + `<circle cx="1010" cy="580" r="112" fill="none" stroke="${PSY}" stroke-width="6" stroke-dasharray="14 8" stroke-linecap="round"/>` + sp(1100, 500, 0.9) + sp(916, 660, 0.7, '#D9C2FF') + worm(1230, 620, 1)
    + peek(820, 330, 250, 130, bean(-86, 26, 0.8) + arrow(-62, 20, -40, 20, '#B5844A', 4) + `<g transform="translate(-10 40)">${sprout(0, 0, 0.9, 1)}</g>` + arrow(14, 20, 36, 20, '#B5844A', 4) + `<g transform="translate(76 46)">${sprout(0, 0, 1.1, 3)}</g>`)
    + E('willow', 100, 622, 1.35, { eyes: 'closed', armL: [-30, -84], armR: [30, -84] }) + rings(100, 474, 44, 2) + trio({ moss: { eyes: 'wide', look: [4, 0], armR: [44, -50], mouth: 'o' }, pip: { look: [3, -1] }, reed: { look: [3, -1] } }) + waves(500, 560, 880, 580, 4),
  // 4 photosynthesis
  () => morn({ noBed: true, sx: 800, sy: 130 }) + bed() + bigLeaf(1050, 360, 1.7, 20) + [0, 1, 2].map(i => arrow(840 + i * 30, 170 + i * 34, 940 + i * 20, 250 + i * 30, '#FFC531', 9)).join('')
    + K.drop(1250, 470, 1.5) + arrow(1230, 450, 1150, 410, '#3BA7F0', 8) + `<g transform="translate(1100 200) rotate(14)"><rect x="-26" y="0" width="52" height="24" rx="4" fill="#fff"/><circle cx="-18" cy="-6" r="16" fill="#fff"/><circle cx="18" cy="-6" r="16" fill="#fff"/><circle cx="0" cy="-16" r="18" fill="#fff"/></g>`
    + sp(1000, 380, 1.4, '#FFE98A') + sp(1090, 420, 1.1, '#FFE98A') + P(ROSE, 800, 560, 'pointUp', { look: [2, -1] })
    + willow() + trio({ pip: { look: [3, -3] }, reed: { look: [3, -3], mouth: 'grin' }, moss: { look: [3, -3] } }),
  // 5 cell
  () => { let cells = ''; for (let r = 0; r < 5; r++) for (let c = 0; c < 6; c++) cells += `<rect x="${-268 + c * 90 + (r % 2) * 40}" y="${-232 + r * 94}" width="82" height="86" rx="18" fill="#8FD98A" stroke="#3E9E4A" stroke-width="5"/><circle cx="${-240 + c * 90 + (r % 2) * 40}" cy="${-204 + r * 94}" r="11" fill="#3E9E4A"/>`;
    return morn() + bigLeaf(790, 300, 0.7, -20) + `<defs><clipPath id="cc"><circle cx="1030" cy="370" r="230"/></clipPath></defs><circle cx="1030" cy="370" r="240" fill="${PSY}" opacity=".3"/><g clip-path="url(#cc)"><rect x="780" y="120" width="500" height="500" fill="#C9F0C0"/><g transform="translate(1030 370)">${cells}</g>${E('pip', 1040, 470, 1.7, { eyes: 'wide', mouth: 'o', look: [2, -2], ...UP })}</g>`
      + `<circle cx="1030" cy="370" r="230" fill="none" stroke="${PSY}" stroke-width="7" stroke-dasharray="16 10" stroke-linecap="round"/>` + sp(1240, 190, 1.2) + sp(820, 560, 1, '#D9C2FF') + `<path d="M810 330 L850 350" stroke="${PSY}" stroke-width="5" stroke-dasharray="3 10" stroke-linecap="round"/>`
      + willow() + E('reed', 260, 628, 1.35, { look: [3, -2] }) + E('moss', 380, 630, 1.4, { look: [3, -2], mouth: 'o' }); },
  // 6 pollination
  () => morn({ noBed: true }) + bloom(860, 400, 2.6, '#FF7EB6') + bloom(1220, 440, 2.2, '#8E5BD9') + bee(1040, 330, 3) + `<path d="M930 380 q60 -90 110 -60 M1100 350 q60 20 110 80" fill="none" stroke="#FFD23F" stroke-width="5" stroke-dasharray="4 12" stroke-linecap="round"/>`
    + [[980, 300], [1010, 280], [1150, 400], [900, 360]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="5" fill="#FFD23F"/>`).join('')
    + E('reed', 700, 600, 1.5, { look: [3, -3], mouth: 'grin', armR: [40, -62] }) + rings(760, 480, 24, 2)
    + willow() + E('pip', 240, 626, 1.4, { look: [3, -2] }) + E('moss', 370, 630, 1.4, { look: [3, -2] }),
  // 7 traits
  () => morn() + `<rect x="760" y="250" width="200" height="230" rx="12" fill="#C98F52"/><rect x="778" y="268" width="164" height="194" rx="6" fill="#DFF3FB"/>` + P({ ...LEE, adult: true, shirt: '#E4572E', sleeve: '#E4572E', s: 1.25 }, 860, 440, 'stand', { mouth: 'grin' })
    + `<rect x="760" y="462" width="200" height="18" fill="#C98F52"/>` + P(LEE, 1010, 556, 'point', { flip: true, mouth: 'grin' })
    + sprout(1190, 600, 2.8, 4) + [[1160, 520], [1226, 500]].map(([x, y]) => `<path d="M${x} ${y} q16 30 0 62 q-16 -30 0 -62Z" fill="#6CCB7F"/>`).join('') + bean(1120, 630, 0.9, 20) + bean(1260, 636, 0.9, -30) + bean(1190, 650, 0.9, 80)
    + willow() + trio({ pip: { look: [3, -2] }, reed: { look: [3, -2] }, moss: { look: [3, -2] } }),
  // 8 symmetry
  () => morn() + butterfly(1010, 300, 5) + `<line x1="1010" y1="150" x2="1010" y2="470" stroke="#E4572E" stroke-width="5" stroke-dasharray="6 12" stroke-linecap="round"/>`
    + E('pip', 1010, 620, 1.7, { armL: [-46, -40], armR: [46, -40], mouth: 'grin' }) + `<line x1="1010" y1="500" x2="1010" y2="640" stroke="#E4572E" stroke-width="4" stroke-dasharray="6 12" stroke-linecap="round"/>` + P(ROSE, 780, 560, 'pointUp', { look: [2, -2] }) + bloom(1250, 500, 1.6, '#FFD23F')
    + willow() + E('reed', 250, 628, 1.35, { look: [3, -3] }) + E('moss', 370, 630, 1.4, { look: [3, -3] }),
  // 9 food chain
  () => morn({ noBed: true }) + bigLeaf(770, 420, 0.55, -10) + arrow(830, 420, 880, 420, '#E4572E', 9) + beetle(940, 420, 2) + arrow(1000, 420, 1050, 420, '#E4572E', 9) + bird(1110, 410, 1.6, '#E0564A') + arrow(1170, 420, 1210, 420, '#E4572E', 9) + fox(1262, 450, 1.25)
    + willow() + trio({ pip: { look: [3, -2] }, reed: { look: [3, -2], mouth: 'o' }, moss: { look: [3, -2] } }) + flower(700, 620) + flower(900, 640, '#FFD23F') + flower(1100, 620, '#fff'),
  // 10 compost
  () => morn({ noBed: true }) + `<path d="M760 640 Q1000 280 1260 640Z" fill="#6B4423"/><path d="M810 640 Q1000 360 1210 640Z" fill="#8A5A36"/>` + worm(940, 560, 1.6) + worm(1090, 600, 1.4) + worm(1000, 480, 1.2)
    + `<path d="M900 470 q20 -30 50 -10" fill="none" stroke="#FFD23F" stroke-width="12" stroke-linecap="round"/><circle cx="1080" cy="500" r="12" fill="#E0362C"/>` + leaf(1010, 420, 12, 40, '#C9822B') + leaf(1130, 560, 12, -60, '#C9822B') + leaf(880, 580, 12, 100, '#E09A3E')
    + P(LEE, 760, 540, 'hold', { hands: [[24, -20], [30, -6]] }) + sprout(1280, 640, 1.8, 3) + sp(1240, 540, 1.2, '#FFE98A')
    + willow() + trio({ pip: { look: [3, -1], mouth: 'grin' }, reed: { look: [3, -1] }, moss: { look: [3, -1] } }),
  // 11 habitat
  () => morn() + bloom(760, 470, 1.6) + bloom(900, 450, 1.9, '#FFD23F') + bloom(1240, 460, 1.7, '#8E5BD9') + sprout(1080, 600, 2, 4) + bee(840, 340, 1.4) + butterfly(1060, 300, 1.6, '#3BA7F0') + bird(1220, 300, 1.2) + worm(980, 640, 1) + ladybug(1130, 520, 1.4) + snail(1250, 640, 1.2) + K.frog(720, 640, 1)
    + P(ROSE, 990, 540, 'up', { mouth: 'grin' }) + P(LEE, 1150, 560, 'wave')
    + willow({ mouth: 'grin' }) + trio({ pip: { mouth: 'grin', ...UP }, reed: { eyes: 'happy' }, moss: { mouth: 'grin' } }),
  // 12 the day ends
  () => morn({ sx: 240, sy: 330 }) + bloom(760, 520, 1.5) + bloom(1260, 530, 1.5, '#FFD23F') + sprout(900, 620, 1.8, 4) + sprout(1100, 620, 1.8, 4) + P(ROSE, 990, 560, 'wave', { mouth: 'grin', s: 1.3 }) + P(LEE, 1180, 570, 'up', { s: 1.3 }) + butterfly(860, 460, 1)
    + willow({ armR: [46, -90], mouth: 'grin' }) + trio({ pip: { mouth: 'grin', armR: [34, -56] }, reed: { eyes: 'happy' }, moss: { eyes: 'happy', mouth: 'grin' } }),
];
