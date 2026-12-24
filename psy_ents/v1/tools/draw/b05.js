// Book 5: The Psy-Ents Go Storm Chasing!
const K = require('./kit.js');
const { sky, ground, hills, E, P, UP, cloud, sun, arrow, lines, mark, sp, sparks, rings, waves, bubble, slow, whirl, darkCloud, rain, drop, bolt, rainbow, flashlight, battery, bulb, leaf, C, SW, PSY, pine } = K;
const JACK = { skin: '#F2C29B', hair: '#3A2418', shirt: '#FFD23F', sleeve: '#FFD23F', pants: '#3B6FD6', shoe: '#E4572E', s: 1.5 };
const MAY = { skin: '#8D5A3B', hair: '#2A1A12', style: 'pony', shirt: '#E4572E', sleeve: '#E4572E', pants: '#3C3C4A', shoe: '#FFD23F', s: 1.5 };
// the far-off storm seen from a safe hill
const storm = (o = {}) => sky(o.top || '#7C8AA3', o.bot || '#C9D4E2') + hills(430, '#6E9A78', 6) + hills(480, '#86B58A', 9)
  + (o.noCloud ? '' : darkCloud(1080, 120, 2.2) + darkCloud(820, 90, 1.6, '#7C879C') + (o.noRain ? '' : rain(4, 46, 900, 1300, 190, 430)))
  + `<path d="M-10 590 Q330 500 700 560 T1345 560 L1345 700 L-10 700Z" fill="#8ED36B"/>` + [[60, 640], [300, 610], [520, 650], [780, 620], [1000, 650], [1240, 620]].map(([x, y]) => `<path d="M${x} ${y} l4 -11 l3 11 l4 -9 l2 9" fill="none" stroke="#6DBE55" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`).join('');
const crew = (x = 250, y = 520, r = 104, o = {}) => bubble(x, y, r) + E('rowan', x - r * 0.45, y + r * 0.66, 0.7, o.rowan || {}) + (o.no === 'burr' ? '' : E('burr', x + r * 0.48, y + r * 0.66, 0.7, o.burr || {})) + (o.no === 'maple' ? '' : E('maple', x + r * 0.06, y + r * 0.74, 0.7, o.maple || {})) + (o.no === 'pip' ? '' : E('pip', x - r * 0.02, y + r * 0.9, 0.62, o.pip || {}));
const puddle = (x, y, w = 70) => `<ellipse cx="${x}" cy="${y}" rx="${w}" ry="${w * 0.2}" fill="#7FC4EE"/><path d="M${x - w * 0.5} ${y - 2} q${w * 0.2} -5 ${w * 0.4} 0" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"/>`;

exports.coverFrom = [6, 'R'];
exports.spreads = [
  // 1 the day begins
  () => storm() + P(JACK, 800, 540, 'point', { look: [2, -1], mouth: 'o' }) + P(MAY, 690, 548, 'pointUp', { look: [2, -1] }) + crew(270, 500, 104, { burr: { look: [3, -1] }, maple: { look: [3, -1] }, pip: { look: [3, -1] }, rowan: { look: [3, 0] } }),
  // 2 wind
  () => storm() + E('maple', 980, 300, 1.6, { rot: 18, mouth: 'grin', ...UP }) + whirl(970, 280, 1.5) + sparks(980, 230, 80, 6, 3)
    + [[760, 330], [860, 420], [1140, 380], [1230, 300], [1100, 470]].map(([x, y], i) => leaf(x, y, 10, 60 + i * 50, i % 2 ? '#E09A3E' : '#5DB85B')).join('')
    + [0, 1, 2, 3].map(i => `<path d="M${720 + i * 20} ${250 + i * 70} q90 -24 180 0 t150 -6" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity=".75"/>`).join('')
    + P(MAY, 800, 545, 'stand', { hands: [[-21, -5], [14, -60]], style: 'long', mouth: 'grin' }) + P(JACK, 700, 548, 'up', { eyes: 'happy' })
    + [0, 1, 2, 3, 4, 5].map(i => `<path d="M${900 + i * 60} 600 q20 -26 44 -30" fill="none" stroke="#4E9E4A" stroke-width="5" stroke-linecap="round"/>`).join('') + crew(260, 500, 100, { no: 'maple' }),
  // 3 condensation
  () => storm({ noRain: true }) + `<g fill="#D7DEE9"><circle cx="840" cy="330" r="90"/><circle cx="980" cy="270" r="130"/><circle cx="1150" cy="310" r="110"/><circle cx="1260" cy="370" r="70"/><rect x="760" y="330" width="570" height="110" rx="55"/></g>`
    + [[860, 340], [950, 280], [1040, 380], [1130, 300], [1230, 380], [1000, 200]].map(([x, y], i) => drop(x, y, 1.4, true)).join('')
    + E('pip', 1090, 420, 0.9, { mouth: 'grin', ...UP }) + sparks(1090, 370, 60, 6, 5) + `<path d="M330 470 Q700 300 1040 390" fill="none" stroke="${PSY}" stroke-width="5" stroke-dasharray="4 12" stroke-linecap="round"/>`
    + P(JACK, 760, 545, 'pointUp') + crew(260, 500, 100, { no: 'pip', burr: { look: [3, -3] }, maple: { look: [3, -3] } }),
  // 4 water cycle
  () => storm({ noCloud: true, top: '#9FB2C9' }) + darkCloud(960, 150, 2, '#7C879C') + rain(8, 34, 860, 1080, 200, 400) + `<path d="M880 420 Q960 480 930 540 Q910 600 1020 640 L1345 640 L1345 600 Q1100 600 1060 540 Q1080 470 960 400Z" fill="#6EC6F0"/>` + `<ellipse cx="1220" cy="620" rx="130" ry="40" fill="#6EC6F0"/>`
    + sun(1270, 150, 34) + [0, 1, 2].map(i => `<path d="M${1190 + i * 36} 560 q-12 -30 0 -60 q12 -30 0 -60" fill="none" stroke="#5BB8F0" stroke-width="6" stroke-linecap="round"/>`).join('') + arrow(1226, 420, 1226, 370, '#5BB8F0', 9)
    + `<path d="M1220 320 Q1200 200 1090 160" fill="none" stroke="#3BA7F0" stroke-width="8" stroke-linecap="round"/>` + arrow(1100, 164, 1074, 154, '#3BA7F0', 8) + arrow(800, 230, 800, 330, '#3BA7F0', 9) + arrow(1000, 560, 1100, 600, '#3BA7F0', 9)
    + P(MAY, 740, 548, 'point') + crew(260, 500, 100),
  // 5 static
  () => storm() + P(MAY, 1000, 500, 'stand', { s: 2.6, style: null, hands: [[-21, -5], [30, -78]], eyes: 'wide', mouth: 'grin' })
    + lines(1000, 318, 9, 60, -90, 16, '#2A1A12', 5) + `<path d="M1060 282 q40 -30 50 10 q-30 20 -50 -10Z" fill="#3BA7F0"/><circle cx="1110" cy="270" r="12" fill="#fff"/>`
    + [[900, 250], [1110, 220], [960, 190], [1060, 330], [880, 330]].map(([x, y]) => `<path d="M${x} ${y} l8 -14 l-3 10 l9 -2 l-10 14 l3 -9Z" fill="#FFE14D"/>`).join('')
    + P(JACK, 780, 550, 'point', { look: [2, -2], mouth: 'o' }) + crew(260, 500, 100, { burr: { look: [3, -1], mouth: 'o' } }),
  // 6 lightning
  () => storm({ noRain: true, top: '#5D6A85' }) + slow(1060, 330, 190, 170) + bolt(1060, 320, 2.3) + crew(250, 510, 100, { no: 'burr', maple: { look: [3, -2], mouth: 'o' }, pip: { look: [3, -2] } })
    + rings(470, 480, 40, 3) + E('burr', 470, 600, 1.6, { eyes: 'closed', armL: [-27, -50], armR: [27, -50] }) + waves(520, 470, 860, 380, 5) + P(JACK, 760, 548, 'stand', { eyes: 'wide', mouth: 'o', look: [2, -2] }),
  // 7 speed of sound
  () => storm({ noRain: true }) + bolt(1220, 250, 1.3) + [0, 1, 2].map(i => `<line x1="${1170 - i * 4}" y1="${300 + i * 40}" x2="${880}" y2="${420 + i * 30}" stroke="#FFE14D" stroke-width="6" stroke-linecap="round" stroke-dasharray="20 12"/>`).join('')
    + [0, 1, 2, 3].map(i => `<path d="M${1130 - i * 56} ${200 + i * 6} q-40 70 0 140" fill="none" stroke="#5D6A85" stroke-width="8" stroke-linecap="round" opacity="${0.95 - i * 0.18}"/>`).join('')
    + mark(730, 420, '1', 50, '#E4572E') + mark(790, 400, '2', 50, '#E4572E') + mark(850, 420, '3', 50, '#E4572E')
    + P(JACK, 750, 550, 'stand', { hands: [[-21, -5], [22, -50]], look: [2, -2] }) + P(MAY, 870, 552, 'stand', { hands: [[-18, -66], [18, -66]], eyes: 'closed', mouth: 'grin' }) + crew(260, 500, 100, { burr: { mouth: 'o' } }),
  // 8 battery
  () => storm({ noCloud: true, top: '#3B3F73', bot: '#E8A07A' }) + sp(1240, 120, 1.4, '#FFF6C9') + flashlight(850, 500, 1.6, -8, 260) + P(JACK, 780, 548, 'hold', { hands: [[26, -30], [36, -22]] })
    + `<circle cx="1090" cy="300" r="120" fill="#FFF8E7"/>` + battery(1090, 300, 2.6) + `<path d="M900 470 L1010 380" stroke="#FFF8E7" stroke-width="5" stroke-dasharray="3 11" stroke-linecap="round"/>`
    + puddle(1150, 640) + puddle(940, 660, 50) + crew(260, 500, 100, { pip: { look: [3, -1] } }),
  // 9 circuit
  () => storm({ noCloud: true, top: '#3B3F73', bot: '#E8A07A' }) + `<rect x="730" y="150" width="560" height="430" rx="40" fill="#FFF8E7" stroke="${PSY}" stroke-width="7" stroke-dasharray="16 10"/>`
    + `<path d="M860 460 L860 250 L1150 250 L1150 300 M1150 400 L1150 460 L860 460" fill="none" stroke="#C97B2A" stroke-width="12" stroke-linejoin="round" stroke-linecap="round"/>` + battery(1000, 460, 2.2) + bulb(1150, 350, 2.2)
    + arrow(880, 420, 880, 300, '#FFC531', 7) + arrow(950, 232, 1080, 232, '#FFC531', 7) + arrow(1130, 478, 1080, 478, '#FFC531', 7)
    + E('pip', 1010, 246, 0.9, { mouth: 'grin', rot: 8, armL: [-34, -40], armR: [34, -30] }) + sparks(1010, 200, 50, 5, 2)
    + crew(260, 500, 100, { no: 'pip', burr: { look: [3, -1] }, maple: { look: [3, -1] } }),
  // 10 conductor
  () => storm({ noCloud: true, top: '#3B3F73', bot: '#E8A07A' }) + `<path d="M720 300 L980 300" stroke="#C9CED6" stroke-width="22" stroke-linecap="round"/>` + [0, 1, 2, 3].map(i => `<circle cx="${760 + i * 60}" cy="300" r="7" fill="#FFE14D"/>`).join('') + arrow(820, 256, 940, 256, '#FFC531', 8)
    + `<circle cx="1000" cy="300" r="30" fill="#5DB85B"/><path d="M986 300 l10 12 l20 -24" fill="none" stroke="#fff" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/>`
    + `<g transform="translate(1150 470)"><path d="M-60 -150 L-4 -150 L-4 -30 L40 -30 Q64 -30 64 0 L-60 0Z M40 -150 L96 -150 L96 -30 L140 -30 Q164 -30 164 0 L40 0Z" fill="#FFD23F" stroke="#E0A800" stroke-width="5" stroke-linejoin="round"/></g>`
    + [0, 1].map(i => `<circle cx="${1010 + i * 40}" cy="${520 + i * 10}" r="7" fill="#FFE14D"/>`).join('') + `<circle cx="1060" cy="560" r="30" fill="#E0362C"/><path d="M1046 546 l28 28 M1074 546 l-28 28" stroke="#fff" stroke-width="7" stroke-linecap="round"/>`
    + puddle(1180, 500, 150) + P(MAY, 780, 552, 'point', { mouth: 'grin' }) + crew(260, 500, 100),
  // 11 spectrum
  () => storm({ noCloud: true, top: '#8FD8F5', bot: '#E6F8FE' }) + rainbow(1020, 470, 300) + sun(730, 280, 40) + cloud(1220, 130)
    + `<circle cx="1020" cy="330" r="96" fill="#FFF8E7"/>` + drop(1020, 330, 3) + `<line x1="930" y1="300" x2="1000" y2="322" stroke="#fff" stroke-width="9" stroke-linecap="round"/><line x1="930" y1="300" x2="1000" y2="322" stroke="#C9CED6" stroke-width="3"/>`
    + ['#E0362C', '#FF8A1F', '#FFD23F', '#5DB85B', '#3BA7F0', '#7A5BD9'].map((c, i) => `<line x1="1034" y1="336" x2="1104" y2="${336 + (i - 2.5) * 12}" stroke="${c}" stroke-width="6" stroke-linecap="round"/>`).join('')
    + puddle(900, 640) + P(JACK, 780, 548, 'up', { mouth: 'grin' }) + P(MAY, 1200, 560, 'pointUp', { flip: true }) + crew(260, 500, 100, { maple: { mouth: 'grin' }, burr: { eyes: 'happy' } }),
  // 12 the day ends
  () => storm({ noCloud: true, top: '#3B3F73', bot: '#F2B28A' }) + sp(1260, 470, 1.5, '#FFF6C9') + pine(700, 560, 1) + puddle(900, 640, 80) + puddle(1150, 660, 60)
    + P(JACK, 1000, 560, 'walk', { s: 1.3 }) + P(MAY, 1100, 566, 'wave', { s: 1.3, mouth: 'grin' }) + flashlight(1040, 540, 0.9, 10, 150)
    + crew(270, 510, 104, { burr: { eyes: 'happy' }, maple: { eyes: 'happy', mouth: 'grin' }, pip: { mouth: 'grin' } }),
];
