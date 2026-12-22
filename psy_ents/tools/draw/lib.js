// Drawing kit for the Psy-Ents books. Units: 100 per inch. Page with bleed is 675 x 675.
const W = 675;
const C = {
  sky1: '#8FD8F5', sky2: '#E6F8FE', grass: '#8ED36B', grassD: '#6DBE55', hill: '#A9E08A',
  barkD: '#7E5230', rock: '#D6C6B3', rockD: '#B9A691', rockL: '#E8DCCD', rope: '#FF4F9A',
  psy: '#A56BFF', cream: '#FFF8E7', ink: '#3A2A22', sun: '#FFD84D',
};
const f = (n) => Math.round(n * 10) / 10;
function rng(seed) { let a = seed >>> 0; return () => { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }

function limb(x1, y1, x2, y2, bend, color, width) {
  const mx = (x1 + x2) / 2, my = (y1 + y2) / 2, dx = x2 - x1, dy = y2 - y1, L = Math.hypot(dx, dy) || 1;
  const cx = mx + (-dy / L) * bend, cy = my + (dx / L) * bend;
  return `<path d="M${f(x1)} ${f(y1)} Q${f(cx)} ${f(cy)} ${f(x2)} ${f(y2)}" fill="none" stroke="${color}" stroke-width="${width}" stroke-linecap="round"/>`;
}
function leaf(x, y, r, rot, fill) {
  return `<path transform="translate(${f(x)} ${f(y)}) rotate(${rot})" d="M0 0 Q${r} ${-r * 0.7} 0 ${-2.2 * r} Q${-r} ${-r * 0.7} 0 0Z" fill="${fill}"/>`;
}

// ---------- Psy-Ent ----------
function ent(o) {
  const k = o.kind, big = k === 'willow';
  const h = big ? 112 : k === 'pip' ? 50 : 62, w = big ? 27 : k === 'pip' ? 21 : 23;
  const bark = { twig: '#B8824F', fern: '#A8734A', pip: '#CB9A63', willow: '#9A7452' }[k];
  const s = o.s || 1, look = o.look || [0, 0];
  const ey = -h + (big ? 34 : 24), ex = big ? 11 : 9.5, er = big ? 8.5 : 8;
  const aw = big ? 7 : 6;
  const sh = -h * (big ? 0.55 : 0.48);
  const aL = o.armL || [-w - 12, sh + 22], aR = o.armR || [w + 12, sh + 22];
  let g = '';
  const arm = (sx, hand, sign) => {
    let a = limb(sx, sh, hand[0], hand[1], 5 * sign, C.barkD, aw);
    const ang = Math.atan2(hand[1] - sh, hand[0] - sx);
    for (const d of [-0.6, 0, 0.6]) a += `<line x1="${f(hand[0])}" y1="${f(hand[1])}" x2="${f(hand[0] + Math.cos(ang + d) * 7)}" y2="${f(hand[1] + Math.sin(ang + d) * 7)}" stroke="${C.barkD}" stroke-width="${aw * 0.5}" stroke-linecap="round"/>`;
    return a;
  };
  // hair behind (willow strands)
  if (big) {
    for (const [dx, len, c] of [[-34, 78, '#8CC152'], [-24, 92, '#A6D468'], [24, 92, '#A6D468'], [34, 78, '#8CC152']]) {
      g += `<path d="M0 ${-h - 6} Q${dx * 1.3} ${-h - 10} ${dx} ${-h + len}" fill="none" stroke="${c}" stroke-width="9" stroke-linecap="round"/>`;
    }
  }
  if (k === 'fern') {
    g += leaf(-w + 4, -h + 12, 11, -115, '#1FA385') + leaf(w - 4, -h + 12, 11, 115, '#1FA385');
    g += leaf(-w + 2, -h + 4, 11, -80, '#2FBF9B') + leaf(w - 2, -h + 4, 11, 80, '#2FBF9B');
  }
  g += arm(-w + 3, aL, -1) + arm(w - 3, aR, 1);
  // feet
  g += `<ellipse cx="${-w * 0.5}" cy="-3" rx="${w * 0.48}" ry="7" fill="${C.barkD}"/><ellipse cx="${w * 0.5}" cy="-3" rx="${w * 0.48}" ry="7" fill="${C.barkD}"/>`;
  // body
  g += `<rect x="${-w}" y="${-h}" width="${2 * w}" height="${h - 3}" rx="${w * 0.82}" fill="${bark}"/>`;
  g += `<path d="M${-w * 0.45} ${-h * 0.2} q${w * 0.45} 7 ${w * 0.9} 0" fill="none" stroke="${C.barkD}" stroke-width="2.5" stroke-linecap="round" opacity=".55"/>`;
  g += `<path d="M${-w * 0.3} ${-h * 0.1} q${w * 0.3} 5 ${w * 0.6} 0" fill="none" stroke="${C.barkD}" stroke-width="2.5" stroke-linecap="round" opacity=".55"/>`;
  // hair on top
  if (k === 'twig') {
    g += `<path d="M2 ${-h} q4 -22 16 -30" fill="none" stroke="${C.barkD}" stroke-width="4" stroke-linecap="round"/>` + leaf(18, -h - 30, 7, 60, '#5CC244');
    for (const [x, y, r, c] of [[-14, 2, 12, '#5CC244'], [13, 2, 12, '#5CC244'], [0, -7, 15, '#7ED957'], [-8, 6, 9, '#7ED957'], [9, 7, 9, '#7ED957']]) g += `<circle cx="${x}" cy="${-h + y}" r="${r}" fill="${c}"/>`;
  } else if (k === 'fern') {
    g += leaf(0, -h + 6, 12, 0, '#2FBF9B') + leaf(-6, -h + 7, 10, -35, '#45D3AE') + leaf(6, -h + 7, 10, 35, '#45D3AE');
  } else if (k === 'pip') {
    g += leaf(0, -h + 7, 11, 0, '#FF9F3D') + leaf(-5, -h + 8, 10, -48, '#F2673A') + leaf(5, -h + 8, 10, 48, '#FFC145');
  } else {
    g += `<circle cx="0" cy="${-h - 4}" r="19" fill="#8CC152"/><circle cx="-14" cy="${-h + 3}" r="12" fill="#A6D468"/><circle cx="14" cy="${-h + 3}" r="12" fill="#A6D468"/>`;
  }
  // face
  const eyes = o.eyes || 'open';
  for (const sx of [-ex, ex]) {
    if (eyes === 'closed') g += `<path d="M${sx - er * 0.8} ${ey} q${er * 0.8} ${er * 0.7} ${er * 1.6} 0" fill="none" stroke="${C.ink}" stroke-width="2.6" stroke-linecap="round"/>`;
    else if (eyes === 'happy') g += `<path d="M${sx - er * 0.8} ${ey + 2} q${er * 0.8} ${-er * 0.9} ${er * 1.6} 0" fill="none" stroke="${C.ink}" stroke-width="2.6" stroke-linecap="round"/>`;
    else {
      const R = eyes === 'wide' ? er * 1.15 : er;
      g += `<circle cx="${sx}" cy="${ey}" r="${f(R)}" fill="#fff"/><circle cx="${f(sx + look[0])}" cy="${f(ey + look[1])}" r="${f(R * 0.5)}" fill="${C.ink}"/><circle cx="${f(sx + look[0] + 1.4)}" cy="${f(ey + look[1] - 1.6)}" r="1.4" fill="#fff"/>`;
    }
  }
  if (big) g += `<circle cx="${-ex}" cy="${ey}" r="${er + 3}" fill="none" stroke="#C44D7B" stroke-width="2.4"/><circle cx="${ex}" cy="${ey}" r="${er + 3}" fill="none" stroke="#C44D7B" stroke-width="2.4"/><line x1="${-ex + er + 3}" y1="${ey}" x2="${ex - er - 3}" y2="${ey}" stroke="#C44D7B" stroke-width="2.4"/>`;
  const my = ey + (big ? 17 : 14);
  g += `<circle cx="${-ex - 4}" cy="${my - 3}" r="4.5" fill="#FF8FA3" opacity=".6"/><circle cx="${ex + 4}" cy="${my - 3}" r="4.5" fill="#FF8FA3" opacity=".6"/>`;
  const m = o.mouth || 'smile';
  if (m === 'o') g += `<ellipse cx="0" cy="${my + 1}" rx="4" ry="5" fill="${C.ink}"/>`;
  else if (m === 'grin') g += `<path d="M-7 ${my - 2} Q0 ${my + 10} 7 ${my - 2}Z" fill="#7A2E2E"/>`;
  else g += `<path d="M-6 ${my - 1} Q0 ${my + 5} 6 ${my - 1}" fill="none" stroke="${C.ink}" stroke-width="2.4" stroke-linecap="round"/>`;
  if (o.stick) g += `<line x1="${aR[0]}" y1="${aR[1] - 22}" x2="${aR[0] + 4}" y2="0" stroke="#6B4423" stroke-width="5" stroke-linecap="round"/>`;
  return `<g transform="translate(${f(o.x)} ${f(o.y)}) rotate(${o.rot || 0}) scale(${o.flip ? -s : s} ${s})">${g}</g>`;
}
const ARMS_UP = { armL: [-40, -62], armR: [40, -62] };

// ---------- Human climber ----------
function human(o) {
  const s = o.s || 1, hands = o.hands || [[-22, -6], [22, -6]], feet = o.feet || [[-9, 46], [9, 46]];
  const look = o.look || [0, 0];
  let g = '';
  if (o.pony) g += `<ellipse cx="-17" cy="-58" rx="6" ry="11" fill="${o.hair}" transform="rotate(25 -17 -58)"/>`;
  feet.forEach((p, i) => {
    const sg = i ? 1 : -1;
    g += limb(sg * 7, 0, p[0], p[1], (o.knee == null ? 7 : o.knee) * sg, o.pants, 12);
    g += `<ellipse cx="${p[0] + sg * 2}" cy="${p[1] + 2}" rx="9" ry="6" fill="${o.shoe || '#444'}"/>`;
  });
  hands.forEach((p, i) => {
    const sg = i ? 1 : -1;
    g += limb(sg * 11, -37, p[0], p[1], (o.elbow == null ? -6 : o.elbow) * sg, o.skin, 8.5);
    g += `<circle cx="${p[0]}" cy="${p[1]}" r="5.5" fill="${o.skin}"/>`;
  });
  g += `<line x1="0" y1="-4" x2="0" y2="-36" stroke="${o.shirt}" stroke-width="27" stroke-linecap="round"/>`;
  g += `<line x1="-12" y1="-3" x2="12" y2="-3" stroke="#3C3C4A" stroke-width="6" stroke-linecap="round"/><circle cx="0" cy="1" r="4" fill="none" stroke="#3C3C4A" stroke-width="2.5"/>`;
  if (o.chalk) g += `<rect x="-22" y="-2" width="11" height="13" rx="4" fill="#FFB347"/>`;
  g += `<circle cx="0" cy="-64" r="16" fill="${o.skin}"/>`;
  g += `<path d="M-18 -66 A18 18 0 0 1 18 -66 L18 -63 L-18 -63Z" fill="${o.helmet}"/><path d="M-3 -84 L3 -84 L3 -65 L-3 -65Z" fill="#fff" opacity=".45"/>`;
  const eyes = o.eyes || 'open';
  for (const sx of [-6, 6]) {
    if (eyes === 'happy') g += `<path d="M${sx - 3} -58 q3 -4 6 0" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/>`;
    else if (eyes === 'wide') g += `<circle cx="${sx}" cy="-59" r="4" fill="#fff"/><circle cx="${sx + look[0]}" cy="${-59 + look[1]}" r="2" fill="${C.ink}"/>`;
    else g += `<circle cx="${sx + look[0]}" cy="${-59 + look[1]}" r="2.3" fill="${C.ink}"/>`;
  }
  const m = o.mouth || 'smile';
  if (m === 'o') g += `<ellipse cx="0" cy="-52" rx="3" ry="3.6" fill="${C.ink}"/>`;
  else if (m === 'grin') g += `<path d="M-6 -54 Q0 -46 6 -54Z" fill="#7A2E2E"/>`;
  else if (m === 'flat') g += `<path d="M-4 -52 q4 -2 8 1" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/>`;
  else g += `<path d="M-5 -54 Q0 -49 5 -54" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/>`;
  return `<g transform="translate(${f(o.x)} ${f(o.y)}) rotate(${o.rot || 0}) scale(${o.flip ? -s : s} ${s})">${g}</g>`;
}
const KATE = { shirt: '#8E5BD9', pants: '#1FA7A0', helmet: '#FF6B4A', skin: '#B9774A', hair: '#3A2418', pony: true, chalk: true, shoe: '#F2C230' };
const BEN = { shirt: '#3FA65B', pants: '#3B6FD6', helmet: '#FFC531', skin: '#F2C29B', hair: '#8A5A2B', shoe: '#555' };
const kate = (o) => human({ ...KATE, ...o });
const ben = (o) => human({ ...BEN, ...o });
const CLIMB = { hands: [[-20, -84], [22, -98]], feet: [[-19, 30], [20, 20]], knee: 12, elbow: -3 };
const CLIMB2 = { hands: [[-22, -98], [20, -82]], feet: [[-20, 20], [18, 32]], knee: 12, elbow: -3 };
const SIT = { hands: [[-10, -70], [26, -30]], feet: [[-4, 34], [26, 26]], knee: -14 };

// ---------- Scenery ----------
function sky(top = C.sky1, bot = C.sky2, id = 'sk') {
  return `<defs><linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${top}"/><stop offset="1" stop-color="${bot}"/></linearGradient></defs><rect width="${W}" height="${W}" fill="url(#${id})"/>`;
}
const sun = (x, y, r = 34, c = C.sun) => `<circle cx="${x}" cy="${y}" r="${r * 1.5}" fill="${c}" opacity=".3"/><circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/>`;
const cloud = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" fill="#fff" opacity=".92"><circle cx="-24" cy="4" r="18"/><circle cx="0" cy="-6" r="24"/><circle cx="26" cy="4" r="17"/><rect x="-40" y="4" width="82" height="18" rx="9"/></g>`;
function ground(y = 575, c = C.grass, seed = 3) {
  const r = rng(seed); let d = `M-10 ${y}`;
  for (let x = 0; x <= 700; x += 70) d += ` Q${x - 35} ${f(y - 8 - r() * 8)} ${x} ${f(y - 2 + r() * 6)}`;
  let g = `<path d="${d} L700 700 L-10 700Z" fill="${c}"/>`;
  for (let i = 0; i < 16; i++) { const x = r() * W, yy = y + 22 + r() * 80; g += `<path d="M${f(x)} ${f(yy)} l4 -11 l3 11 l4 -9 l2 9" fill="none" stroke="${C.grassD}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`; }
  return g;
}
const hills = (y = 520, c = C.hill) => `<path d="M-10 ${y} Q120 ${y - 90} 260 ${y - 20} Q400 ${y - 110} 540 ${y - 30} Q620 ${y - 70} 700 ${y - 20} L700 700 L-10 700Z" fill="${c}"/>`;
function tree(x, y, s = 1, c1 = '#4FB36B', c2 = '#6CCB7F') {
  return `<g transform="translate(${x} ${y}) scale(${s})"><rect x="-13" y="-110" width="26" height="112" rx="8" fill="#8A5A36"/><circle cx="-34" cy="-120" r="38" fill="${c1}"/><circle cx="34" cy="-120" r="38" fill="${c1}"/><circle cx="0" cy="-158" r="48" fill="${c2}"/><circle cx="0" cy="-112" r="34" fill="${c2}"/></g>`;
}
const pine = (x, y, s = 1, c = '#3E9E6A') => `<g transform="translate(${x} ${y}) scale(${s})"><rect x="-7" y="-30" width="14" height="32" fill="#8A5A36"/><path d="M0 -170 L38 -100 L-38 -100Z M0 -130 L48 -55 L-48 -55Z M0 -90 L58 -18 L-58 -18Z" fill="${c}"/></g>`;
const bush = (x, y, s = 1, c = '#58B86A') => `<g transform="translate(${x} ${y}) scale(${s})" fill="${c}"><circle cx="-26" cy="-14" r="22"/><circle cx="0" cy="-26" r="28"/><circle cx="28" cy="-14" r="22"/><rect x="-46" y="-16" width="94" height="20" rx="8"/></g>`;
const flower = (x, y, c = '#FF7EB6') => `<g transform="translate(${x} ${y})"><line x1="0" y1="0" x2="0" y2="14" stroke="#4E9E4A" stroke-width="2.5"/>${[0, 72, 144, 216, 288].map(a => `<circle cx="${f(Math.cos(a * Math.PI / 180) * 5)}" cy="${f(Math.sin(a * Math.PI / 180) * 5)}" r="4" fill="${c}"/>`).join('')}<circle r="3" fill="#FFE066"/></g>`;
const mushroom = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><rect x="-5" y="-14" width="10" height="16" rx="4" fill="#FFF3DC"/><path d="M-17 -12 A17 15 0 0 1 17 -12Z" fill="#F0503C"/><circle cx="-7" cy="-18" r="3" fill="#fff"/><circle cx="6" cy="-20" r="2.5" fill="#fff"/></g>`;
function acorn(x, y, s = 1, rot = 0) {
  return `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})"><ellipse cx="0" cy="4" rx="9" ry="11" fill="#D99A4E"/><path d="M-11 0 A11 9 0 0 1 11 0Z" fill="#7E5230"/><rect x="-1.5" y="-13" width="3" height="6" rx="1.5" fill="#7E5230"/></g>`;
}
function wall(o = {}) {
  const left = o.left == null ? 380 : o.left, top = o.top == null ? -20 : o.top, bottom = o.bottom || 600, seed = o.seed || 7;
  const r = rng(seed); let d = `M${left} ${bottom}`;
  for (let y = bottom - 45; y > top; y -= 45) d += ` L${f(left + (r() - 0.5) * 34 + (o.lean || 0) * (bottom - y))} ${y}`;
  const tl = left + (o.lean || 0) * (bottom - top);
  d += ` L${f(tl + 6)} ${top} Q${f((tl + 700) / 2)} ${top - (o.flat ? 0 : 14)} 700 ${top + 6} L700 ${bottom}Z`;
  let g = `<path d="${d}" fill="${C.rock}"/>`;
  const x0 = Math.max(left + 30, 0);
  for (let i = 0; i < (o.n || 16); i++) {
    const x = x0 + r() * (680 - x0), y = Math.max(top, 0) + 30 + r() * (bottom - Math.max(top, 0) - 60), w = 16 + r() * 34;
    g += r() < 0.5 ? `<path d="M${f(x)} ${f(y)} q${f(w / 2)} ${f(-8 - r() * 6)} ${f(w)} 0 q${f(-w / 2)} 7 ${f(-w)} 0Z" fill="${C.rockD}"/>`
      : `<path d="M${f(x)} ${f(y)} q${f(w / 2)} ${f(8 + r() * 5)} ${f(w)} 0 q${f(-w / 2)} -5 ${f(-w)} 0Z" fill="${C.rockL}"/>`;
  }
  for (let i = 0; i < 5; i++) { const x = x0 + r() * (660 - x0), y = Math.max(top, 0) + 40 + r() * (bottom - Math.max(top, 0) - 140); g += `<path d="M${f(x)} ${f(y)} l${f(-6 + r() * 12)} 22 l${f(-8 + r() * 16)} 20 l${f(-5 + r() * 10)} 18" fill="none" stroke="${C.rockD}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`; }
  return g;
}
// quickdraw: bolt at (x,y); the rope runs through the ring at (x, y+24)
const qd = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><line x1="0" y1="2" x2="0" y2="18" stroke="#2F7BEA" stroke-width="5" stroke-linecap="round"/><circle r="4.5" fill="#8C8C96"/><ellipse cx="0" cy="24" rx="5.5" ry="7.5" fill="none" stroke="#7B7B86" stroke-width="3"/></g>`;
const rope = (d, w = 4.5) => `<path d="${d}" fill="none" stroke="${C.rope}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/><path d="${d}" fill="none" stroke="#fff" stroke-width="${w * 0.3}" stroke-dasharray="3 7" stroke-linecap="round" opacity=".7"/>`;
const vine = (d, w = 6) => `<path d="${d}" fill="none" stroke="#4E9E4A" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;

// ---------- Effects ----------
function rings(x, y, r = 30, n = 3, c = C.psy) {
  let g = ''; for (let i = 0; i < n; i++) g += `<circle cx="${x}" cy="${y}" r="${r + i * 13}" fill="none" stroke="${c}" stroke-width="4" opacity="${f(0.75 - i * 0.2)}" stroke-dasharray="${14 + i * 4} 9" stroke-linecap="round"/>`;
  return g;
}
function waves(x1, y1, x2, y2, n = 5, c = C.psy) {
  let g = ''; const ang = Math.atan2(y2 - y1, x2 - x1) * 180 / Math.PI;
  for (let i = 1; i <= n; i++) { const t = i / (n + 1), x = x1 + (x2 - x1) * t, y = y1 + (y2 - y1) * t, r = 10 + i * 3; g += `<path transform="translate(${f(x)} ${f(y)}) rotate(${f(ang)})" d="M0 ${-r} Q${r * 0.7} 0 0 ${r}" fill="none" stroke="${c}" stroke-width="4" stroke-linecap="round" opacity="${f(0.85 - t * 0.35)}"/>`; }
  return g;
}
const sparkle = (x, y, s = 1, c = '#FFE066') => `<path transform="translate(${x} ${y}) scale(${s})" d="M0 -10 Q1.5 -1.5 10 0 Q1.5 1.5 0 10 Q-1.5 1.5 -10 0 Q-1.5 -1.5 0 -10Z" fill="${c}"/>`;
const glow = (x, y, rx, ry, c = C.psy) => `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${c}" opacity=".22"/><ellipse cx="${x}" cy="${y}" rx="${rx * 0.78}" ry="${ry * 0.78}" fill="${c}" opacity=".2"/>`;
function bubble(x, y, rx, ry, tx, ty, inner = '') {
  const dx = tx - x, dy = ty - y, L = Math.hypot(dx, dy);
  let g = `<g fill="#fff">`;
  for (const [t, r] of [[0.92, 4], [0.8, 6], [0.66, 8]]) { const k = t; g += `<circle cx="${f(x + dx * k)}" cy="${f(y + dy * k)}" r="${r}"/>`; }
  g += `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}"/><circle cx="${x - rx * 0.6}" cy="${y - ry * 0.55}" r="${ry * 0.5}"/><circle cx="${x + rx * 0.55}" cy="${y - ry * 0.6}" r="${ry * 0.55}"/><circle cx="${x}" cy="${y - ry * 0.8}" r="${ry * 0.55}"/><circle cx="${x - rx * 0.55}" cy="${y + ry * 0.55}" r="${ry * 0.45}"/><circle cx="${x + rx * 0.6}" cy="${y + ry * 0.5}" r="${ry * 0.5}"/></g>`;
  return g + `<g transform="translate(${x} ${y})">${inner}</g>`;
}
function arrow(x1, y1, x2, y2, c = '#FF8A1F', w = 9) {
  const a = Math.atan2(y2 - y1, x2 - x1), hx = x2 - Math.cos(a) * w * 1.6, hy = y2 - Math.sin(a) * w * 1.6;
  const p = (ang, d) => `${f(x2 + Math.cos(a + ang) * d)} ${f(y2 + Math.sin(a + ang) * d)}`;
  return `<line x1="${x1}" y1="${y1}" x2="${f(hx)}" y2="${f(hy)}" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/><path d="M${f(x2 + Math.cos(a) * w * 0.6)} ${f(y2 + Math.sin(a) * w * 0.6)} L${p(2.5, w * 2.3)} L${p(-2.5, w * 2.3)}Z" fill="${c}" stroke="${c}" stroke-width="3" stroke-linejoin="round"/>`;
}
const mark = (x, y, ch, size = 44, c = C.psy) => `<text x="${x}" y="${y}" font-family="Fredoka" font-weight="700" font-size="${size}" fill="${c}" text-anchor="middle">${ch}</text>`;
const lines = (x, y, n = 3, len = 18, ang = -90, spread = 30, c = '#fff', w = 4) => { let g = ''; for (let i = 0; i < n; i++) { const a = (ang + (i - (n - 1) / 2) * spread) * Math.PI / 180; g += `<line x1="${f(x + Math.cos(a) * 8)}" y1="${f(y + Math.sin(a) * 8)}" x2="${f(x + Math.cos(a) * (8 + len))}" y2="${f(y + Math.sin(a) * (8 + len))}" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/>`; } return g; };
const pulleyIcon = (s = 1) => `<g transform="scale(${s})"><line x1="0" y1="-30" x2="0" y2="-14" stroke="#7B7B86" stroke-width="4"/><circle cx="0" cy="-4" r="13" fill="#FFC531" stroke="#7B7B86" stroke-width="3"/><circle cx="0" cy="-4" r="3" fill="#7B7B86"/><path d="M-13 -4 L-13 22 M13 -4 L13 14" stroke="${C.rope}" stroke-width="3.5" fill="none" stroke-linecap="round"/><rect x="5" y="14" width="16" height="13" rx="3" fill="#B8824F"/></g>`;

module.exports = { W, C, f, rng, limb, leaf, ent, ARMS_UP, human, kate, ben, CLIMB, CLIMB2, SIT, sky, sun, cloud, ground, hills, tree, pine, bush, flower, mushroom, acorn, wall, qd, rope, vine, rings, waves, sparkle, glow, bubble, arrow, mark, lines, pulleyIcon };
