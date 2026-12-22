// Book 6: The Psy-Ents Go Biking!
const K = require('./kit.js');
const { sky, ground, hills, E, P, UP, cloud, sun, tree, arrow, lines, mark, sp, sparks, rings, waves, lens, bubble, slow, bike, rider, squirrel, snail, bird, leaf, C, SW, PSY, rng } = K;
const FINN = { skin: '#F2C29B', hair: '#C9822B', shirt: '#3BA7F0', sleeve: '#3BA7F0', pants: '#3C3C4A', hatC: '#3B6FD6', bikeC: '#3B6FD6' };
const BEA = { skin: '#B9774A', hair: '#2A1A12', shirt: '#FF5DA2', sleeve: '#FF5DA2', pants: '#8E5BD9', hatC: '#FFC531', bikeC: '#E4572E' };
const atree = (x, y, s = 1, i = 0) => tree(x, y, s, ['#F2993D', '#E0703A', '#D9B13B'][i % 3], ['#F7B84E', '#F28C4A', '#EDCB55'][i % 3]);
const leaves = (seed = 3, n = 14) => { const r = rng(seed); let g = ''; for (let i = 0; i < n; i++) g += leaf(650 + r() * 660, 120 + r() * 420, 8 + r() * 4, r() * 360, ['#F2993D', '#E0703A', '#EDCB55'][i % 3]); return g; };
const trail = (o = {}) => sky(o.top, o.bot) + (o.sky || cloud(800, 110) + sun(1220, 130, 34)) + hills(470, o.hill || '#C9D67A', 3) + atree(50, 540, 1.2, 0) + atree(640, 520, 0.9, 1) + atree(1290, 540, 1.3, 2) + ground(548, o.g || '#8ED36B')
  + `<path d="M-20 640 Q330 600 700 628 T1345 610" fill="none" stroke="#EBD6A4" stroke-width="70" stroke-linecap="round"/>` + (o.noLeaves ? '' : leaves(o.seed || 3, 10));
// the bubble seat on a rear rack
const seat = (x, y, r = 54, o = {}) => bubble(x, y, r) + E('rowan', x - r * 0.42, y + r * 0.66, 0.36) + E('twig', x + r * 0.46, y + r * 0.66, 0.4, o.twig || {}) + E('moss', x + r * 0.04, y + r * 0.74, 0.4, o.moss || {}) + E('burr', x - r * 0.04, y + r * 0.9, 0.36, o.burr || {});
const bigSeat = (x, y, r = 100, o = {}) => bubble(x, y, r) + E('rowan', x - r * 0.45, y + r * 0.66, 0.68, o.rowan || {}) + (o.no === 'twig' ? '' : E('twig', x + r * 0.48, y + r * 0.66, 0.7, o.twig || {})) + (o.no === 'moss' ? '' : E('moss', x + r * 0.05, y + r * 0.74, 0.7, o.moss || {})) + (o.no === 'burr' ? '' : E('burr', x - r * 0.02, y + r * 0.92, 0.62, o.burr || {}));
const gear = (x, y, r, n, c = '#8C8C96', rot = 0) => { let g = `<g transform="translate(${x} ${y}) rotate(${rot})">`; for (let i = 0; i < n; i++) g += `<rect x="-7" y="${-r - 12}" width="14" height="20" rx="3" fill="${c}" transform="rotate(${i * 360 / n})"/>`; return g + `<circle r="${r}" fill="${c}"/><circle r="${r * 0.55}" fill="#FFF8E7"/><circle r="${r * 0.16}" fill="${c}"/></g>`; };

exports.coverFrom = [1, 'R'];
exports.spreads = [
  // 1 the day begins
  () => trail() + rider(FINN, 1150, 570, 1.25, FINN) + seat(835, 470) + rider(BEA, 900, 580, 1.25, BEA) + bigSeat(300, 500, 100, { twig: { mouth: 'grin' }, burr: { mouth: 'grin' } }),
  // 2 wheel and axle
  () => trail({ noLeaves: true }) + `<circle cx="1000" cy="400" r="200" fill="none" stroke="#3C3C4A" stroke-width="26"/><circle cx="1000" cy="400" r="184" fill="none" stroke="#C9CED6" stroke-width="6"/>` + Array.from({ length: 12 }, (_, i) => `<line x1="1000" y1="400" x2="${1000 + Math.cos(i * Math.PI / 6) * 184}" y2="${400 + Math.sin(i * Math.PI / 6) * 184}" stroke="#C9CED6" stroke-width="4"/>`).join('')
    + `<line x1="900" y1="400" x2="1100" y2="400" stroke="#E4572E" stroke-width="20" stroke-linecap="round"/><circle cx="1000" cy="400" r="26" fill="#FFC531" stroke="#E4572E" stroke-width="6"/>`
    + `<path d="M1150 190 A250 250 0 0 1 1250 400" fill="none" stroke="#FF8A1F" stroke-width="10" stroke-linecap="round"/>` + arrow(1248, 380, 1250, 420)
    + bigSeat(300, 500, 100, { twig: { look: [3, -1] }, moss: { look: [3, -1] }, burr: { look: [3, -1] } }),
  // 3 gear
  () => trail({ noLeaves: true }) + slow(1000, 390, 330, 230) + `<path d="M800 300 L1170 356 M800 480 L1170 424" stroke="#3C3C4A" stroke-width="14" stroke-linecap="round" stroke-dasharray="6 20"/>` + gear(800, 390, 90, 16, '#8C8C96', 8) + gear(1170, 390, 34, 8, '#8C8C96', 0)
    + `<path d="M700 300 A130 130 0 0 1 880 280" fill="none" stroke="#FF8A1F" stroke-width="9" stroke-linecap="round"/>` + arrow(866, 274, 890, 286) + `<path d="M1130 330 A60 60 0 0 1 1210 336" fill="none" stroke="#FF8A1F" stroke-width="8" stroke-linecap="round"/>` + arrow(1204, 330, 1218, 346, '#FF8A1F', 7)
    + bigSeat(250, 510, 96, { no: 'burr' }) + rings(450, 480, 40, 3) + E('burr', 450, 600, 1.6, { eyes: 'closed', armL: [-27, -50], armR: [27, -50] }),
  // 4 energy
  () => sky() + cloud(800, 110) + hills(470, '#C9D67A', 3) + `<path d="M-10 640 L640 640 L1345 380 L1345 700 L-10 700Z" fill="#8ED36B"/><path d="M620 624 L1345 356" stroke="#EBD6A4" stroke-width="56" stroke-linecap="round"/><path d="M-10 624 L620 624" stroke="#EBD6A4" stroke-width="56"/>`
    + `<g transform="rotate(-20.3 1000 480)">${rider(BEA, 1000, 440, 1.35, { ...BEA, mouth: 'o' })}</g>` + `<path d="M860 330 q-10 -16 0 -30 M880 320 q-10 -16 0 -30" fill="none" stroke="#5BB8F0" stroke-width="5" stroke-linecap="round"/>`
    + K.thought(790, 210, 78, 54, 930, 300, `<ellipse cx="-24" cy="4" rx="26" ry="18" fill="#fff" stroke="#E8DCC0" stroke-width="3"/><circle cx="-24" cy="4" r="10" fill="#FFC531"/><rect x="10" y="-16" width="36" height="34" rx="8" fill="#D9A86A"/>`)
    + bird(1200, 150, 1.2, '#E0564A') + sp(1080, 230, 1.3, '#FFE14D') + sp(1130, 280, 1, '#FFE14D') + bigSeat(280, 480, 96, { twig: { look: [3, -2] }, moss: { look: [3, -2] }, burr: { look: [3, -2], mouth: 'o' } }),
  // 5 heart
  () => { const heart = `<path d="M0 44 Q-70 -6 -40 -40 Q-14 -60 0 -28 Q14 -60 40 -40 Q70 -6 0 44Z" fill="#E0362C"/><path d="M-66 0 l16 0 l8 -16 l10 30 l8 -14 l14 0" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" stroke-linejoin="round" transform="translate(26 -4) scale(.9)"/>`;
    return trail() + rider(BEA, 1010, 560, 2, { ...BEA, mouth: 'grin' }) + lens(960, 370, 76, heart) + lines(960, 370, 4, 18, 180, 26, '#E0362C', 5) + mark(1080, 300, '♥', 40, '#E0362C') + mark(1120, 250, '♥', 28, '#E0362C')
      + bigSeat(250, 510, 96, { no: 'moss' }) + E('moss', 450, 600, 1.6, { eyes: 'wide', look: [4, -2], mouth: 'o', armR: [44, -60] }) + waves(510, 500, 860, 400, 5); },
  // 6 acceleration
  () => sky() + cloud(760, 110) + hills(470, '#C9D67A', 3) + `<path d="M-10 420 L700 420 L1345 640 L1345 700 L-10 700Z" fill="#8ED36B"/><path d="M660 436 L1345 668" stroke="#EBD6A4" stroke-width="56" stroke-linecap="round"/><path d="M-10 436 L660 436" stroke="#EBD6A4" stroke-width="56"/>`
    + `<g transform="rotate(18.7 900 470)">${rider(BEA, 900, 430, 1.2, { ...BEA, mouth: 'grin' })}</g><g transform="rotate(18.7 1160 560)">${rider(FINN, 1160, 518, 1.2, { ...FINN, mouth: 'o' })}</g>`
    + [0, 1, 2].map(i => `<line x1="${760 - i * 10}" y1="${380 + i * 26}" x2="${800 - i * 10 + 0}" y2="${394 + i * 26}" stroke="#fff" stroke-width="6" stroke-linecap="round"/>`).join('') + [0, 1, 2].map(i => `<line x1="${960 - i * 12}" y1="${440 + i * 28}" x2="${1050 - i * 12}" y2="${470 + i * 28}" stroke="#fff" stroke-width="7" stroke-linecap="round"/>`).join('')
    + arrow(1000, 330, 1200, 398, '#FF8A1F', 12) + bigSeat(250, 322, 80, { twig: { mouth: 'o', eyes: 'wide' }, burr: { mouth: 'grin' }, moss: { mouth: 'o' } }),
  // 7 speed
  () => trail({ sky: cloud(1240, 250, 0.8) + `<path d="M700 150 L1180 90" stroke="#fff" stroke-width="10" stroke-linecap="round" opacity=".8"/><path d="M1180 90 l40 -14 l-10 20 l24 6 l-50 4Z" fill="#C9CED6"/>` })
    + `<circle cx="1000" cy="330" r="150" fill="#FFF8E7" stroke="#3C3C4A" stroke-width="12"/>` + Array.from({ length: 9 }, (_, i) => { const a = (200 + i * 17.5) * Math.PI / 180 * 1; const ang = Math.PI * (1 + i / 8); return `<line x1="${1000 + Math.cos(ang) * 120}" y1="${330 + Math.sin(ang) * 120}" x2="${1000 + Math.cos(ang) * 138}" y2="${330 + Math.sin(ang) * 138}" stroke="#3C3C4A" stroke-width="6" stroke-linecap="round"/>`; }).join('')
    + `<line x1="1000" y1="330" x2="1060" y2="240" stroke="#E4572E" stroke-width="10" stroke-linecap="round"/><circle cx="1000" cy="330" r="14" fill="#3C3C4A"/>` + mark(1000, 420, '10', 60, '#3C3C4A') + snail(1240, 640, 1.6) + rider(FINN, 780, 572, 1.1, FINN)
    + bigSeat(280, 500, 96, { twig: { look: [3, -1] } }),
  // 8 inertia
  () => trail() + bike(900, 580, 1.4, '#E4572E') + bike(1160, 590, 1.4, '#3B6FD6') + `<line x1="900" y1="560" x2="880" y2="640" stroke="#3C3C4A" stroke-width="6" stroke-linecap="round"/><line x1="1160" y1="570" x2="1140" y2="650" stroke="#3C3C4A" stroke-width="6" stroke-linecap="round"/>`
    + E('burr', 760, 640, 1.2, { rot: 24, armL: [30, -40], armR: [36, -30], eyes: 'closed', mouth: 'o' }) + lines(740, 540, 3, 14, -120, 30, '#5BB8F0', 4)
    + P({ ...FINN, s: 1.4 }, 1010, 470, 'sit', { hat: 'helmet' }) + P({ ...BEA, s: 1.4 }, 1260, 480, 'sit', { hat: 'helmet', flip: true, mouth: 'grin' }) + K.log(1020, 520, 160) + K.log(1250, 530, 150)
    + bigSeat(280, 510, 96, { no: 'burr', twig: { mouth: 'grin' }, moss: { eyes: 'happy' } }),
  // 9 brain
  () => trail() + rider(FINN, 880, 570, 1.5, { ...FINN, eyes: 'wide', mouth: 'o' }) + squirrel(1200, 620, 1.6, true) + mark(1130, 500, '!', 60, '#E4572E')
    + `<path d="M846 386 Q900 420 934 462" fill="none" stroke="#FFC531" stroke-width="7" stroke-dasharray="4 12" stroke-linecap="round"/>` + `<path d="M820 372 q10 -22 34 -18 q22 -6 28 16 q8 20 -14 24 q-24 12 -42 -4Z" fill="#FF8FA3" stroke="#E0564A" stroke-width="3"/>`
    + bigSeat(250, 520, 96, { no: 'twig' }) + rings(450, 470, 40, 3) + E('twig', 450, 600, 1.6, { eyes: 'closed', armL: [-27, -50], armR: [27, -50] }) + waves(500, 450, 790, 380, 5),
  // 10 lever
  () => trail({ noLeaves: true }) + `<path d="M720 330 L1010 330" stroke="#3C3C4A" stroke-width="30" stroke-linecap="round"/><path d="M800 350 L990 430" stroke="#C9CED6" stroke-width="18" stroke-linecap="round"/><circle cx="800" cy="350" r="14" fill="#E4572E"/>`
    + `<path d="M830 300 q60 -30 110 0 q20 60 -10 120 q-60 20 -100 -10Z" fill="${FINN.skin}"/>` + arrow(940, 470, 930, 420, '#FF8A1F', 10) + `<path d="M800 356 Q900 520 1120 500" fill="none" stroke="#3C3C4A" stroke-width="6"/>`
    + `<circle cx="1280" cy="560" r="170" fill="none" stroke="#3C3C4A" stroke-width="24"/><rect x="1098" y="470" width="34" height="60" rx="8" fill="#E4572E"/>` + lines(1116, 500, 3, 16, 180, 30, '#FFC531', 5) + squirrel(760, 640, 1.3) + mark(700, 560, '♥', 34, '#E4572E')
    + bigSeat(280, 500, 96, { burr: { mouth: 'grin' } }),
  // 11 generator
  () => trail({ top: '#3B3F73', bot: '#F2B28A', hill: '#8FA05A', g: '#6FAE58', sky: sp(760, 120, 1.3, '#FFF6C9') + sp(1100, 90, 1, '#FFF6C9'), noLeaves: true }) + seat(835, 460) + rider(BEA, 920, 570, 1.5, { ...BEA, lamp: true, mouth: 'grin' })
    + `<rect x="982" y="498" width="16" height="34" rx="6" fill="#FFC531" stroke="#3C3C4A" stroke-width="3"/><path d="M990 498 Q990 440 996 474" fill="none" stroke="#FFC531" stroke-width="4"/>` + `<circle cx="990" cy="516" r="34" fill="none" stroke="#FF8A1F" stroke-width="5" stroke-dasharray="6 8"/>`
    + bigSeat(280, 500, 96, { twig: { look: [3, 0] }, moss: { look: [3, 0] } }),
  // 12 the day ends
  () => trail({ top: '#FF9E6B', bot: '#FFE7B0', sky: sun(240, 400, 54, '#FFC531') }) + rider(FINN, 1180, 590, 0.9, FINN) + rider(BEA, 980, 596, 0.9, BEA)
    + bigSeat(280, 510, 100, { twig: { eyes: 'happy', mouth: 'grin' }, moss: { eyes: 'happy' }, burr: { mouth: 'grin' } }),
];
