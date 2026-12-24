// Book 1: The Psy-Ents Go Climbing!
const K = require('./kit.js');
const { sky, ground, hills, rock, E, P, UP, cloud, sun, tree, pine, bush, flower, mushroom, acorn, qd, rope, arrow, lines, mark, glow, sp, sparks, rings, waves, lens, peek, C, fish } = K;
const KATE = { skin: '#B9774A', hair: '#3A2418', style: 'pony', shirt: '#8E5BD9', pants: '#1FA7A0', shoe: '#F2C230', hat: 'helmet', hatC: '#FF6B4A', harness: true, s: 1.45 };
const BEN = { adult: true, shirt: '#3FA65B', pants: '#3B6FD6', hat: 'helmet', hatC: '#FFC531', harness: true, s: 1.3 };
const BOLTS = [[1010, 490], [996, 410], [1016, 330], [1002, 250], [1012, 170]];
const G = 592, LOOK = { eyes: 'wide', look: [3, -3] };

function crag(o) {
  const top = o.top == null ? -20 : o.top;
  let g = sky() + (o.sky == null ? cloud(760, 110, 0.9) + cloud(380, 330, 0.8) : o.sky) + rock(830, 1345, top, 600, 7, 26) + ground(578);
  const bolts = o.anchor ? [...BOLTS, [1010, top + 26]] : BOLTS;
  bolts.forEach((b, i) => { g += i < o.clipped ? qd(b[0], b[1]) : `<circle cx="${b[0]}" cy="${b[1]}" r="4.5" fill="#8C8C96"/>`; });
  const b = { x: 770, y: 580, look: [1.5, -1.5], ...(o.ben || {}) }, k = o.kate;
  g += rope(`M${b.x - 34} ${b.y + 14} q10 -12 22 -2 q10 8 20 -2 q-16 14 -34 6 M${b.x - 8} ${b.y + 8} Q${b.x - 6} ${b.y - 4} ${b.x + 3} ${b.y + 1}`, 4);
  let d = `M${b.x + 3} ${b.y + 1} L${b.x + 22} ${b.y - 65}`;
  for (let i = 0; i < o.clipped; i++) d += ` L${bolts[i][0]} ${bolts[i][1] + 24}`;
  d += o.ropeEnd || ` L${k[0]} ${k[1] + 1}`;
  g += P(BEN, b.x, b.y, 'belay', b) + rope(d) + (o.mid || '') + P(KATE, k[0], k[1], k[2] || 'climb', k[3] || {});
  return g + (o.front || '');
}
const friends = (o = {}) => E('willow', 95, 612, 1.3, { look: [3, -3], ...(o.willow || {}) }) + E('twig', 215, 616, 1.4, { ...(o.all || {}), ...(o.twig || {}) }) + E('fern', 325, 620, 1.4, { ...(o.all || {}), ...(o.fern || {}) }) + E('moss', 435, 624, 1.4, { ...(o.all || {}), ...(o.moss || {}) });
const shell = (s = 1) => `<g transform="scale(${s})"><path d="M0 0 m-2 0 a2 2 0 1 1 4 2 a6 6 0 1 1 -10 -4 a12 12 0 1 1 20 8 a20 20 0 1 1 -34 -12 a30 30 0 1 1 52 18" fill="none" stroke="#B5844A" stroke-width="7" stroke-linecap="round"/></g>`;

exports.cover = () => `<g>` + sky('#7FD3F7', '#DFF6FE') + sun(90, 330, 28) + rock(405, 700, -20, 600, 11, 14) + ground(572) + `</g>`
  + qd(505, 520) + qd(492, 440) + rope(`M470 610 L505 544 L492 464 L512 382`) + P(KATE, 512, 380, 'climb', { mouth: 'grin', s: 1.35 })
  + bush(455, 612, 1.1) + rings(200, 480, 34, 2)
  + E('willow', 88, 592, 1.4, { look: [3, -3] }) + E('twig', 200, 600, 1.45, { ...LOOK, mouth: 'grin', armR: [40, -64] }) + E('fern', 292, 606, 1.45, { ...LOOK, mouth: 'o' }) + E('moss', 378, 612, 1.45, { ...LOOK, mouth: 'grin', armL: [-36, -56] })
  + sp(250, 420, 1.1, '#FFE066') + sp(150, 440, 0.8) + sp(330, 470, 0.8, K.PSY);

exports.spreads = [
  // 1 the day begins
  () => sky() + sun(1180, 120, 34) + cloud(820, 110) + cloud(1050, 220, 0.7) + hills(480) + pine(700, 520, 1.1) + pine(1250, 540, 1.3, '#4AAE78') + tree(60, 560, 1.3) + pine(560, 530, 0.9) + ground(552)
    + `<path d="M-20 668 Q300 590 640 622 T1345 580" fill="none" stroke="#EBD6A4" stroke-width="60" stroke-linecap="round"/>`
    + E('moss', 760, 636, 1.4, { look: [3, 0], mouth: 'grin', armL: [-30, -44] }) + E('fern', 880, 626, 1.4, { look: [3, 0], armR: [34, -36] }) + E('twig', 1000, 620, 1.4, { look: [3, 0], mouth: 'grin', armL: [-34, -40] })
    + E('willow', 1140, 612, 1.45, { look: [3, 0], armR: [42, -52], stick: true })
    + flower(180, 610) + flower(420, 640, '#FFD23F') + flower(300, 600, '#fff') + mushroom(520, 636, 1.3) + mushroom(120, 650, 1) + bush(330, 560, 1.1),
  // 2 force
  () => crag({ clipped: 2, kate: [1006, 356], mid: arrow(950, 400, 950, 450) + arrow(1070, 400, 1070, 450) + arrow(1076, 230, 1076, 290, '#3BA7F0'), front: friends({ all: LOOK, twig: { mouth: 'o' }, moss: { armR: [36, -56] } }) }),
  // 3 gravity
  () => crag({ clipped: 2, kate: [1006, 350, 'climb2'], sky: cloud(760, 110, 0.9),
    front: tree(560, 612, 1.65) + acorn(520, 330, 1.3) + acorn(600, 300, 1.3, 10) + arrow(330, 290, 330, 420, '#3BA7F0', 13)
      + lines(440, 440, 3, 24, -90, 22, '#fff', 4) + acorn(440, 474, 1.5, 12)
      + E('willow', 110, 612, 1.4, { look: [3, 0], armR: [48, -96], mouth: 'grin' }) + E('twig', 230, 618, 1.3, { look: [3, -1] })
      + E('moss', 420, 624, 1.5, { eyes: 'wide', look: [0, -3], mouth: 'o', armL: [-34, -40], armR: [34, -40] }) + acorn(452, 506, 1.5, 35) + lines(440, 516, 5, 14, -100, 40, '#FFD23F', 5) + sp(478, 480, 0.9, '#FFE066') }),
  // 4 friction
  () => { const hold = (x, y, w = 56) => `<path d="M${x - w / 2} ${y} q${w / 2} -14 ${w} 0 q${-w / 2} 10 ${-w} 0Z" fill="${C.rockD}"/>`;
    return sky() + cloud(300, 320, 0.8) + rock(700, 1345, -20, 720, 21, 40) + ground(590)
      + hold(962, 262) + hold(1046, 232) + hold(958, 598, 62) + hold(1046, 574, 62) + qd(880, 560, 1.5) + rope(`M860 700 L880 596 L1002 500`, 6)
      + P(KATE, 1002, 498, 'climb', { s: 2.2, look: [1, -1.5] })
      + lines(952, 240, 3, 12, -120, 30, '#fff', 4) + lines(1058, 210, 3, 12, -60, 30, '#fff', 4) + lines(934, 590, 3, 12, 180, 30, '#fff', 4) + lines(1076, 568, 3, 12, 0, 30, '#fff', 4)
      + waves(300, 500, 820, 300, 7) + rings(240, 520, 44, 3)
      + E('moss', 90, 618, 1.2) + E('twig', 240, 624, 1.8, { eyes: 'closed', armL: [-27, -50], armR: [27, -50] }) + E('fern', 400, 620, 1.2, { look: [3, -3] }) + E('willow', 540, 614, 1.2, { look: [-3, 0] }); },
  // 5 balance
  () => crag({ clipped: 3, kate: [1012, 300, 'star'], mid: `<line x1="1012" y1="200" x2="1012" y2="380" stroke="#3BA7F0" stroke-width="5" stroke-dasharray="4 12" stroke-linecap="round"/>`,
    front: E('willow', 95, 612, 1.3, { eyes: 'happy', mouth: 'grin' }) + E('twig', 220, 612, 1.4, { rot: -10, armL: [-44, -44], armR: [44, -50], look: [3, -3] }) + E('fern', 335, 618, 1.4, { rot: 12, armL: [-44, -50], armR: [44, -44], mouth: 'o', eyes: 'wide' }) + E('moss', 450, 622, 1.4, { rot: -6, armL: [-44, -48], armR: [44, -48], mouth: 'grin' }) + lines(378, 520, 2, 14, -30, 40, '#fff', 4) }),
  // 6 muscle
  () => { const arm = `<path d="M-52 34 Q0 20 54 -30" fill="none" stroke="#FFF3DC" stroke-width="16" stroke-linecap="round"/><path d="M-44 22 Q-4 -34 46 -36 Q10 0 -44 22Z" fill="#E0564A"/><path d="M-30 10 Q0 -14 30 -26" fill="none" stroke="#F08A80" stroke-width="3" stroke-linecap="round"/>`;
    return sky() + cloud(300, 330, 0.8) + rock(700, 1345, -20, 720, 23, 40) + ground(590) + qd(880, 560, 1.5) + rope(`M860 700 L880 596 L1002 500`, 6)
      + P(KATE, 1002, 498, 'climb2', { s: 2.2, look: [-1, -1.5], mouth: 'grin' })
      + lens(840, 300, 84, arm) + waves(330, 500, 740, 330, 6)
      + E('twig', 90, 618, 1.2, { look: [3, -3] }) + E('moss', 250, 624, 1.8, { eyes: 'wide', look: [4, -3], armR: [44, -60], mouth: 'o' }) + E('fern', 410, 620, 1.2, { look: [3, -3], armL: [-30, -56], armR: [30, -56] }) + E('willow', 545, 614, 1.2, { look: [3, -2] }); },
  // 7 momentum
  () => crag({ clipped: 3, ropeEnd: ` Q1040 440 968 376`, kate: [968, 374, 'fall', { rot: -16, eyes: 'wide', mouth: 'o' }], ben: { mouth: 'o' },
    mid: `<path d="M1000 232 q20 -12 40 0 q-20 9 -40 0Z" fill="${C.rockD}"/>` + lines(968, 276, 3, 24, -90, 20, '#fff', 4) + lines(940, 290, 2, 18, -90, 20, '#fff', 4),
    front: friends({ all: { ...LOOK, mouth: 'o', ...UP }, willow: { mouth: 'o' } }) + mark(520, 470, '!', 64, '#FF6B4A') }),
  // 8 elastic
  () => crag({ clipped: 3, ropeEnd: ` l-6 9 l12 9 l-12 9 l12 9 l-12 9 l12 9 l-12 9 l6 9 L990 440`, kate: [990, 440, 'hang', { eyes: 'wide', mouth: 'flat' }],
    mid: glow(990, 414, 84, 100) + sparks(990, 414, 100, 6, 3) + mark(1070, 340, '?', 46, K.PSY),
    front: `<path d="M330 520 Q600 330 900 380 L912 450 Q620 420 400 560Z" fill="${K.PSY}" opacity=".15"/>` + waves(420, 500, 880, 400, 6) + rings(325, 530, 40, 3)
      + E('willow', 95, 612, 1.35, { eyes: 'happy', mouth: 'grin', armR: [50, -94] }) + E('twig', 215, 616, 1.3, { look: [3, -3], mouth: 'o' }) + E('fern', 325, 620, 1.5, { eyes: 'closed', armL: [-22, -72], armR: [40, -64] }) + E('moss', 445, 624, 1.3, { look: [3, -3] }) }),
  // 9 tension
  () => crag({ clipped: 3, kate: [1036, 440, 'hang', { mouth: 'grin', eyes: 'happy' }], ben: { rot: -12, y: 576 },
    mid: arrow(1090, 380, 1090, 460) + arrow(812, 560, 846, 500),
    front: E('willow', 95, 612, 1.3, { look: [3, -3] }) + rings(245, 510, 40, 2) + E('twig', 245, 620, 1.7, { look: [3, -3], mouth: 'grin', armR: [44, -70] }) + E('fern', 390, 620, 1.3, { look: [3, -3] }) + E('moss', 500, 624, 1.3, { look: [3, -3] }) }),
  // 10 pulley
  () => crag({ top: 70, anchor: true, clipped: 6, sky: sun(760, 130, 30) + cloud(420, 330, 0.8), kate: [1052, 250, 'hang', { mouth: 'grin', eyes: 'happy', hands: [[-8, -50], [32, -66]] }],
    mid: `<path d="M962 170 Q956 62 1010 56 Q1068 62 1070 130" fill="none" stroke="#FF8A1F" stroke-width="9" stroke-linecap="round"/>` + arrow(1070, 116, 1070, 156) + arrow(900, 470, 870, 540),
    front: K.thought(380, 370, 70, 52, 250, 490, K.pulleyIcon(1.6)) + E('willow', 95, 612, 1.3, { look: [3, -3], mouth: 'grin' }) + E('twig', 215, 616, 1.5, { look: [3, -3], mouth: 'grin', armR: [42, -72] }) + E('fern', 340, 620, 1.3, { look: [3, -3], ...UP }) + E('moss', 450, 624, 1.3, { look: [3, -3] }) }),
  // 11 fossil
  () => sky() + rock(700, 1345, -20, 720, 29, 40) + ground(590)
    + lens(900, 210, 110, shell(1.5), '#E8DCCD') + waves(300, 520, 780, 270, 6)
    + peek(1080, 480, 320, 200, `<rect x="-150" y="-90" width="300" height="180" rx="50" fill="#6EC6F0"/><path d="M-150 50 q75 -20 150 0 t150 0 l0 40 l-300 0Z" fill="#EBD6A4"/>` + fish(-70, -30, 0.8, '#FF9F3D') + `<g transform="translate(60 40)">${shell(0.8)}</g>` + `<path d="M-110 60 q-8 -40 4 -70 M-90 60 q6 -30 -2 -50" stroke="#3E9E6A" stroke-width="6" fill="none" stroke-linecap="round"/>`)
    + E('twig', 90, 618, 1.2, { look: [3, -3] }) + E('fern', 200, 620, 1.2, { look: [3, -3], mouth: 'o' }) + E('moss', 340, 624, 1.8, { eyes: 'wide', look: [4, -3], armR: [44, -60], mouth: 'grin' }) + E('willow', 520, 616, 1.5, { eyes: 'closed', armL: [-30, -84], armR: [30, -84] }) + rings(520, 470, 44, 2),
  // 12 the day ends
  () => sky('#FF9E6B', '#FFE7B0') + sun(200, 440, 58, '#FFC531') + hills(500, '#9FD27F') + rock(1040, 1345, 300, 600, 5, 8) + ground(570, '#86C866')
    + `<path d="M-20 660 Q300 600 700 626 T1345 600" fill="none" stroke="#EBD6A4" stroke-width="50" stroke-linecap="round"/>`
    + P(BEN, 1130, 560, 'walk', { s: 1, hat: null, hair: '#8A5A2B', harness: false }) + `<rect x="1098" y="514" width="24" height="40" rx="8" fill="#E4572E"/>`
    + P(KATE, 1210, 574, 'wave', { s: 1.05, hat: null, harness: false }) + `<rect x="1182" y="536" width="20" height="32" rx="7" fill="#FFC531"/>`
    + E('willow', 110, 622, 1.3, { look: [3, 0], armR: [46, -90], mouth: 'grin' }) + E('twig', 240, 626, 1.3, { eyes: 'happy', mouth: 'grin', armR: [40, -64] }) + E('fern', 350, 630, 1.3, { eyes: 'happy' }) + E('moss', 460, 634, 1.3, { eyes: 'happy', mouth: 'grin', armR: [34, -56] }),
];
