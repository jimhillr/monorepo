// Drawing kit for the Psy-Ents series. Units: 100 per inch.
// A spread is two facing pages: 1325 x 675 with bleed (trim 1300 x 650). The gutter is at x = 662.5.
const L = require('./lib.js');
const { f, rng, limb, leaf, C } = L;
const SW = 1325, H = 675, PSY = '#A56BFF', SCI = '#E4572E';

// ---------- backdrops ----------
const sky = (top = '#8FD8F5', bot = '#E6F8FE') => `<defs><linearGradient id="sk" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${top}"/><stop offset="1" stop-color="${bot}"/></linearGradient></defs><rect width="${SW}" height="${H}" fill="url(#sk)"/>`;
function ground(y = 575, c = '#8ED36B', seed = 3, tuft = '#6DBE55') {
  const r = rng(seed); let d = `M-10 ${y}`;
  for (let x = 0; x <= SW + 70; x += 70) d += ` Q${x - 35} ${f(y - 8 - r() * 8)} ${x} ${f(y - 2 + r() * 6)}`;
  let g = `<path d="${d} L${SW + 20} 700 L-10 700Z" fill="${c}"/>`;
  if (tuft) for (let i = 0; i < 30; i++) { const x = r() * SW, yy = y + 22 + r() * (H - y - 30); g += `<path d="M${f(x)} ${f(yy)} l4 -11 l3 11 l4 -9 l2 9" fill="none" stroke="${tuft}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`; }
  return g;
}
function hills(y = 500, c = '#A9E08A', seed = 1) {
  const r = rng(seed); let d = `M-10 ${y}`;
  for (let x = 0; x < SW + 200; x += 190) d += ` Q${x + 95} ${f(y - 60 - r() * 70)} ${x + 190} ${f(y - 10 - r() * 25)}`;
  return `<path d="${d} L${SW + 200} 700 L-10 700Z" fill="${c}"/>`;
}
function rock(left, right, top, bottom, seed = 7, n = 18) {
  const r = rng(seed); let d = `M${left} ${bottom}`;
  for (let y = bottom - 45; y > top; y -= 45) d += ` L${f(left + (r() - 0.5) * 34)} ${y}`;
  d += ` L${left + 6} ${top} L${right} ${top} L${right} ${bottom}Z`;
  let g = `<path d="${d}" fill="${C.rock}"/>`;
  const x0 = left + 30, y0 = Math.max(top, 0);
  for (let i = 0; i < n; i++) {
    const x = x0 + r() * (right - x0 - 40), y = y0 + 30 + r() * (bottom - y0 - 60), w = 16 + r() * 34;
    g += r() < 0.5 ? `<path d="M${f(x)} ${f(y)} q${f(w / 2)} ${f(-8 - r() * 6)} ${f(w)} 0 q${f(-w / 2)} 7 ${f(-w)} 0Z" fill="${C.rockD}"/>` : `<path d="M${f(x)} ${f(y)} q${f(w / 2)} ${f(8 + r() * 5)} ${f(w)} 0 q${f(-w / 2)} -5 ${f(-w)} 0Z" fill="${C.rockL}"/>`;
  }
  for (let i = 0; i < n / 4; i++) { const x = x0 + r() * (right - x0 - 40), y = y0 + 40 + r() * (bottom - y0 - 140); g += `<path d="M${f(x)} ${f(y)} l${f(-6 + r() * 12)} 22 l${f(-8 + r() * 16)} 20" fill="none" stroke="${C.rockD}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`; }
  return g;
}
const stars = (seed = 5, n = 60, ymax = 420) => { const r = rng(seed); let g = ''; for (let i = 0; i < n; i++) g += `<circle cx="${f(r() * SW)}" cy="${f(r() * ymax)}" r="${f(1 + r() * 2.2)}" fill="#FFF6C9" opacity="${f(0.6 + r() * 0.4)}"/>`; return g; };
const snowfall = (seed = 9, n = 70) => { const r = rng(seed); let g = ''; for (let i = 0; i < n; i++) g += `<circle cx="${f(r() * SW)}" cy="${f(r() * H)}" r="${f(2 + r() * 2.5)}" fill="#fff" opacity=".9"/>`; return g; };
const rain = (seed = 4, n = 80, x0 = 0, x1 = SW, y0 = 0, y1 = H) => { const r = rng(seed); let g = ''; for (let i = 0; i < n; i++) { const x = x0 + r() * (x1 - x0), y = y0 + r() * (y1 - y0); g += `<line x1="${f(x)}" y1="${f(y)}" x2="${f(x - 5)}" y2="${f(y + 16)}" stroke="#5BB8F0" stroke-width="3" stroke-linecap="round" opacity=".8"/>`; } return g; };
const darkCloud = (x, y, s = 1, c = '#6E7A91') => `<g transform="translate(${x} ${y}) scale(${s})" fill="${c}"><circle cx="-50" cy="6" r="30"/><circle cx="-14" cy="-12" r="40"/><circle cx="34" cy="-4" r="34"/><circle cx="70" cy="10" r="24"/><rect x="-80" y="6" width="176" height="30" rx="15"/></g>`;
const water = (y, c = '#6EC6F0', x0 = -10, x1 = SW + 10) => `<path d="M${x0} ${y} L${x1} ${y} L${x1} 700 L${x0} 700Z" fill="${c}"/>` + [0, 1, 2, 3, 4, 5, 6, 7].map(i => `<path d="M${x0 + 60 + i * (x1 - x0) / 8} ${y + 14 + (i % 3) * 16} q14 -7 28 0" fill="none" stroke="#fff" stroke-width="3.5" stroke-linecap="round" opacity=".7"/>`).join('');
const snowGround = (y = 560, seed = 2) => ground(y, '#F4FAFF', seed, null) + `<path d="M0 ${y + 40} q200 -20 400 0 t500 0 t500 0" fill="none" stroke="#D5E8F7" stroke-width="5"/>`;
const snowPine = (x, y, s = 1) => L.pine(x, y, s, '#3E8F73') + `<g transform="translate(${x} ${y}) scale(${s})" fill="#fff"><path d="M0 -170 L16 -140 L-16 -140Z"/><path d="M-30 -112 q30 -14 60 0 q-30 8 -60 0Z"/><path d="M-40 -66 q40 -14 80 0 q-40 8 -80 0Z"/></g>`;
const bareTree = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" stroke="#8A5A36" stroke-linecap="round" fill="none"><path d="M0 0 L0 -120" stroke-width="20"/><path d="M0 -80 L-46 -140 M0 -100 L50 -150 M0 -118 L-20 -176 M0 -118 L24 -180" stroke-width="10"/></g>`;

// ---------- Psy-Ents ----------
const BARK = { twig: '#B8824F', fern: '#A8734A', pip: '#CB9A63', moss: '#8F6B48', burr: '#B5713E', reed: '#C7A06A', maple: '#A9683F', willow: '#9A7452', maeve: '#B08A66', rowan: '#85603F', kelp: '#9A8448' };
function ent(o) {
  const k = o.kind, big = k === 'willow' || k === 'maeve' || k === 'rowan';
  const h = big ? 112 : k === 'pip' ? 50 : k === 'reed' ? 70 : 62, w = big ? 27 : k === 'pip' ? 21 : k === 'reed' ? 20 : 23;
  const bark = BARK[k], D = C.barkD, s = o.s || 1, look = o.look || [0, 0];
  const ey = -h + (big ? 34 : 24), ex = big ? 11 : 9.5, er = big ? 8.5 : 8, aw = big ? 7 : 6, sh = -h * (big ? 0.55 : 0.48);
  const aL = o.armL || [-w - 12, sh + 22], aR = o.armR || [w + 12, sh + 22];
  let g = '';
  const arm = (sx, hand, sign) => { let a = limb(sx, sh, hand[0], hand[1], 5 * sign, D, aw); const ang = Math.atan2(hand[1] - sh, hand[0] - sx); for (const d of [-0.6, 0, 0.6]) a += `<line x1="${f(hand[0])}" y1="${f(hand[1])}" x2="${f(hand[0] + Math.cos(ang + d) * 7)}" y2="${f(hand[1] + Math.sin(ang + d) * 7)}" stroke="${D}" stroke-width="${aw * 0.5}" stroke-linecap="round"/>`; return a; };
  if (k === 'willow') for (const [dx, len, c] of [[-34, 78, '#8CC152'], [-24, 92, '#A6D468'], [24, 92, '#A6D468'], [34, 78, '#8CC152']]) g += `<path d="M0 ${-h - 6} Q${dx * 1.3} ${-h - 10} ${dx} ${-h + len}" fill="none" stroke="${c}" stroke-width="9" stroke-linecap="round"/>`;
  if (k === 'maeve') for (const [dx, len] of [[-33, 60], [33, 60]]) g += `<path d="M0 ${-h - 6} Q${dx * 1.4} ${-h - 6} ${dx} ${-h + len}" fill="none" stroke="#5FAF7A" stroke-width="12" stroke-linecap="round"/>`;
  if (k === 'kelp') for (const sg of [-1, 1]) g += `<path d="M${sg * 4} ${-h - 2} q${sg * 26} -8 ${sg * (w + 9)} 16 q${sg * 9} 13 ${sg * -1} 26 q${sg * -9} 12 ${sg * 3} 26" fill="none" stroke="${sg < 0 ? '#8FA63A' : '#A8B545'}" stroke-width="10" stroke-linecap="round"/><circle cx="${sg * (w + 11)} " cy="${-h + 16}" r="5.5" fill="#D9C85A"/>`;
  if (k === 'fern') g += leaf(-w + 4, -h + 12, 11, -115, '#1FA385') + leaf(w - 4, -h + 12, 11, 115, '#1FA385') + leaf(-w + 2, -h + 4, 11, -80, '#2FBF9B') + leaf(w - 2, -h + 4, 11, 80, '#2FBF9B');
  if (k === 'maple') g += `<ellipse cx="${-w - 6}" cy="${-h + 6}" rx="15" ry="6" fill="#F3D9A4" transform="rotate(-28 ${-w - 6} ${-h + 6})"/><ellipse cx="${w + 6}" cy="${-h + 6}" rx="15" ry="6" fill="#F3D9A4" transform="rotate(28 ${w + 6} ${-h + 6})"/>`;
  if (k === 'reed') g += `<path d="M-8 ${-h} q-6 -26 -16 -40 M8 ${-h} q6 -30 14 -46 M0 ${-h} l0 -40" stroke="#7FB04F" stroke-width="4" fill="none" stroke-linecap="round"/><rect x="-5" y="${-h - 62}" width="10" height="26" rx="5" fill="#7A4A2A"/><rect x="${11}" y="${-h - 66}" width="9" height="22" rx="4.5" fill="#7A4A2A" transform="rotate(14 15 ${-h - 55})"/>`;
  g += arm(-w + 3, aL, -1) + arm(w - 3, aR, 1);
  g += `<ellipse cx="${-w * 0.5}" cy="-3" rx="${w * 0.48}" ry="7" fill="${D}"/><ellipse cx="${w * 0.5}" cy="-3" rx="${w * 0.48}" ry="7" fill="${D}"/>`;
  g += `<rect x="${-w}" y="${-h}" width="${2 * w}" height="${h - 3}" rx="${w * 0.82}" fill="${bark}"/>`;
  g += `<path d="M${-w * 0.45} ${-h * 0.2} q${w * 0.45} 7 ${w * 0.9} 0 M${-w * 0.3} ${-h * 0.1} q${w * 0.3} 5 ${w * 0.6} 0" fill="none" stroke="${D}" stroke-width="2.5" stroke-linecap="round" opacity=".55"/>`;
  const dots = (arr) => arr.map(([x, y, r, c]) => `<circle cx="${x}" cy="${-h + y}" r="${r}" fill="${c}"/>`).join('');
  if (k === 'twig') g += `<path d="M2 ${-h} q4 -22 16 -30" fill="none" stroke="${D}" stroke-width="4" stroke-linecap="round"/>` + leaf(18, -h - 30, 7, 60, '#5CC244') + dots([[-14, 2, 12, '#5CC244'], [13, 2, 12, '#5CC244'], [0, -7, 15, '#7ED957'], [-8, 6, 9, '#7ED957'], [9, 7, 9, '#7ED957']]);
  else if (k === 'fern') g += leaf(0, -h + 6, 12, 0, '#2FBF9B') + leaf(-6, -h + 7, 10, -35, '#45D3AE') + leaf(6, -h + 7, 10, 35, '#45D3AE');
  else if (k === 'pip') g += leaf(0, -h + 7, 11, 0, '#FF9F3D') + leaf(-5, -h + 8, 10, -48, '#F2673A') + leaf(5, -h + 8, 10, 48, '#FFC145');
  else if (k === 'moss') g += `<path d="M${-w - 3} ${-h + 12} Q${-w - 4} ${-h - 16} 0 ${-h - 16} Q${w + 4} ${-h - 16} ${w + 3} ${-h + 12} Q${w * 0.5} ${-h + 2} 0 ${-h + 8} Q${-w * 0.5} ${-h + 2} ${-w - 3} ${-h + 12}Z" fill="#5E8C3A"/>` + dots([[-10, -8, 5, '#7BA84A'], [8, -10, 6, '#7BA84A'], [0, -2, 4, '#7BA84A']]) + `<rect x="9" y="${-h - 28}" width="5" height="12" rx="2" fill="#FFF3DC"/><path d="M3 ${-h - 26} a9 8 0 0 1 17 0Z" fill="#F0503C"/>`;
  else if (k === 'burr') { for (let i = 0; i < 9; i++) { const a = (-170 + i * 20) * Math.PI / 180; g += `<path d="M${f(Math.cos(a - 0.2) * 12)} ${f(-h + 2 + Math.sin(a - 0.2) * 10)} L${f(Math.cos(a) * 30)} ${f(-h + 2 + Math.sin(a) * 28)} L${f(Math.cos(a + 0.2) * 12)} ${f(-h + 2 + Math.sin(a + 0.2) * 10)}Z" fill="${i % 2 ? '#E09A3E' : '#C7772E'}"/>`; } g += `<ellipse cx="0" cy="${-h + 2}" rx="17" ry="12" fill="#D6893A"/>`; }
  else if (k === 'kelp') g += dots([[0, -5, 14, '#A8B545'], [-11, 3, 9, '#8FA63A'], [11, 3, 9, '#8FA63A'], [5, -15, 5, '#D9C85A'], [-7, -12, 4, '#D9C85A']]);
  else if (k === 'reed') g += dots([[0, 0, 9, '#9CCB5A'], [-9, 3, 7, '#7FB04F'], [9, 3, 7, '#7FB04F']]);
  else if (k === 'maple') g += leaf(0, -h + 8, 13, 0, '#E8452C') + leaf(-7, -h + 9, 12, -50, '#FF7A3D') + leaf(7, -h + 9, 12, 50, '#FF7A3D') + leaf(-10, -h + 12, 9, -90, '#E8452C') + leaf(10, -h + 12, 9, 90, '#E8452C');
  else if (k === 'willow') g += dots([[0, -4, 19, '#8CC152'], [-14, 3, 12, '#A6D468'], [14, 3, 12, '#A6D468']]);
  else if (k === 'maeve') g += dots([[0, -6, 21, '#5FAF7A'], [-15, 2, 12, '#74C48D'], [15, 2, 12, '#74C48D'], [-12, -12, 5, '#FF8FC0'], [10, -16, 5, '#FFD23F'], [0, -24, 5, '#FF8FC0'], [16, -2, 4, '#fff']]);
  else if (k === 'rowan') g += dots([[0, -4, 18, '#4E9E4A'], [-14, 3, 11, '#63B85C'], [14, 3, 11, '#63B85C'], [-9, -10, 4.5, '#E0362C'], [-2, -14, 4.5, '#E0362C'], [-6, -4, 4.5, '#E0362C'], [11, -8, 4.5, '#E0362C'], [15, -1, 4.5, '#E0362C']]);
  const eyes = o.eyes || 'open';
  for (const sx of [-ex, ex]) {
    if (eyes === 'closed') g += `<path d="M${sx - er * 0.8} ${ey} q${er * 0.8} ${er * 0.7} ${er * 1.6} 0" fill="none" stroke="${C.ink}" stroke-width="2.6" stroke-linecap="round"/>`;
    else if (eyes === 'happy') g += `<path d="M${sx - er * 0.8} ${ey + 2} q${er * 0.8} ${-er * 0.9} ${er * 1.6} 0" fill="none" stroke="${C.ink}" stroke-width="2.6" stroke-linecap="round"/>`;
    else { const R = eyes === 'wide' ? er * 1.15 : er; g += `<circle cx="${sx}" cy="${ey}" r="${f(R)}" fill="#fff"/><circle cx="${f(sx + look[0])}" cy="${f(ey + look[1])}" r="${f(R * 0.5)}" fill="${C.ink}"/><circle cx="${f(sx + look[0] + 1.4)}" cy="${f(ey + look[1] - 1.6)}" r="1.4" fill="#fff"/>`; }
  }
  if (k === 'willow') g += `<circle cx="${-ex}" cy="${ey}" r="${er + 3}" fill="none" stroke="#C44D7B" stroke-width="2.4"/><circle cx="${ex}" cy="${ey}" r="${er + 3}" fill="none" stroke="#C44D7B" stroke-width="2.4"/><line x1="${-ex + er + 3}" y1="${ey}" x2="${ex - er - 3}" y2="${ey}" stroke="#C44D7B" stroke-width="2.4"/>`;
  const my = ey + (big ? 17 : 14);
  g += `<circle cx="${-ex - 4}" cy="${my - 3}" r="4.5" fill="#FF8FA3" opacity=".6"/><circle cx="${ex + 4}" cy="${my - 3}" r="4.5" fill="#FF8FA3" opacity=".6"/>`;
  if (k === 'rowan') g += `<path d="M-13 ${my + 1} q6 -7 13 0 q7 -7 13 0 q-6 6 -13 1 q-7 5 -13 -1Z" fill="#E8DCC0"/>`;
  const m = o.mouth || 'smile';
  if (m === 'o') g += `<ellipse cx="0" cy="${my + 2}" rx="4" ry="5" fill="${C.ink}"/>`;
  else if (m === 'grin') g += `<path d="M-7 ${my - 1} Q0 ${my + 11} 7 ${my - 1}Z" fill="#7A2E2E"/>`;
  else if (k !== 'rowan') g += `<path d="M-6 ${my - 1} Q0 ${my + 5} 6 ${my - 1}" fill="none" stroke="${C.ink}" stroke-width="2.4" stroke-linecap="round"/>`;
  if (o.stick) g += `<line x1="${aR[0]}" y1="${aR[1] - 22}" x2="${aR[0] + 4}" y2="0" stroke="#6B4423" stroke-width="5" stroke-linecap="round"/>`;
  if (o.scarf) g += `<path d="M${-w} ${-h * 0.42} q${w} 9 ${2 * w} 0 l0 9 q${-w} 9 ${-2 * w} 0Z" fill="${o.scarf}"/><rect x="${w - 12}" y="${-h * 0.42 + 8}" width="9" height="18" rx="3" fill="${o.scarf}"/>`;
  return `<g transform="translate(${f(o.x)} ${f(o.y)}) rotate(${o.rot || 0}) scale(${o.flip ? -s : s} ${s})">${g}</g>`;
}
const UP = { armL: [-40, -62], armR: [40, -62] };
const E = (kind, x, y, s = 1, o = {}) => ent({ kind, x, y, s, ...o });

// ---------- People (origin at the hips) ----------
function person(o) {
  const A = !!o.adult, T = A ? 40 : 27, HR = A ? 16 : 18, s = o.s || 1, FY = A ? 46 : 32;
  const hands = o.hands || [[-21, -5], [21, -5]], feet = o.feet || [[-8, FY], [8, FY]], look = o.look || [0, 0];
  const hy = -T - HR - 6, skin = o.skin || '#F2C29B', hair = o.hair || '#6B4423';
  let g = '';
  if (o.style === 'pony') g += `<ellipse cx="${-HR - 2}" cy="${hy + 6}" rx="6" ry="12" fill="${hair}" transform="rotate(25 ${-HR - 2} ${hy + 6})"/>`;
  if (o.style === 'long') g += `<rect x="${-HR - 1}" y="${hy - 4}" width="${2 * HR + 2}" height="${HR + 14}" rx="8" fill="${hair}"/>`;
  if (o.style === 'buns') g += `<circle cx="${-HR + 1}" cy="${hy - HR + 4}" r="8" fill="${hair}"/><circle cx="${HR - 1}" cy="${hy - HR + 4}" r="8" fill="${hair}"/>`;
  feet.forEach((p, i) => { const sg = i ? 1 : -1; g += limb(sg * 7, 0, p[0], p[1], (o.knee == null ? 6 : o.knee) * sg, o.pants || '#3B6FD6', A ? 12 : 11); g += `<ellipse cx="${p[0] + sg * 2}" cy="${p[1] + 2}" rx="9" ry="6" fill="${o.shoe || '#444'}"/>`; });
  hands.forEach((p, i) => { const sg = i ? 1 : -1; g += limb(sg * 11, -T + 3, p[0], p[1], (o.elbow == null ? -5 : o.elbow) * sg, o.sleeve || skin, 8.5); g += `<circle cx="${p[0]}" cy="${p[1]}" r="5.5" fill="${o.mitt || skin}"/>`; });
  g += `<line x1="0" y1="-4" x2="0" y2="${-T + 4}" stroke="${o.shirt || '#3FA65B'}" stroke-width="${A ? 27 : 26}" stroke-linecap="round"/>`;
  if (o.harness) g += `<line x1="-12" y1="-3" x2="12" y2="-3" stroke="#3C3C4A" stroke-width="6" stroke-linecap="round"/><circle cx="0" cy="1" r="4" fill="none" stroke="#3C3C4A" stroke-width="2.5"/>`;
  g += `<circle cx="0" cy="${hy}" r="${HR}" fill="${skin}"/>`;
  const hat = o.hat;
  if (hat === 'helmet') g += `<path d="M${-HR - 2} ${hy - 2} A${HR + 2} ${HR + 2} 0 0 1 ${HR + 2} ${hy - 2} L${HR + 2} ${hy + 1} L${-HR - 2} ${hy + 1}Z" fill="${o.hatC || '#FF6B4A'}"/><rect x="-3" y="${hy - HR - 2}" width="6" height="${HR}" fill="#fff" opacity=".45"/>`;
  else if (hat === 'beanie') g += `<path d="M${-HR - 1} ${hy - 3} A${HR + 1} ${HR + 3} 0 0 1 ${HR + 1} ${hy - 3}Z" fill="${o.hatC || '#E4572E'}"/><rect x="${-HR - 2}" y="${hy - 7}" width="${2 * HR + 4}" height="8" rx="4" fill="#fff"/><circle cx="0" cy="${hy - HR - 5}" r="6" fill="#fff"/>`;
  else if (hat === 'sunhat') g += `<ellipse cx="0" cy="${hy - 8}" rx="${HR + 10}" ry="6" fill="${o.hatC || '#F3D27A'}"/><path d="M${-HR + 3} ${hy - 8} A${HR - 3} ${HR - 2} 0 0 1 ${HR - 3} ${hy - 8}Z" fill="${o.hatC || '#F3D27A'}"/>`;
  else if (o.style === 'curly') g += [[-12, -12], [0, -17], [12, -12], [-17, -3], [17, -3]].map(([x, y]) => `<circle cx="${x}" cy="${hy + y}" r="8" fill="${hair}"/>`).join('');
  else g += `<path d="M${-HR} ${hy - 3} A${HR} ${HR} 0 0 1 ${HR} ${hy - 3} Q0 ${hy - 12} ${-HR} ${hy - 3}Z" fill="${hair}"/>`;
  const eyes = o.eyes || 'open', eyy = hy + 4;
  for (const sx of [-6.5, 6.5]) {
    if (eyes === 'happy') g += `<path d="M${sx - 3} ${eyy + 1} q3 -4 6 0" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/>`;
    else if (eyes === 'closed') g += `<path d="M${sx - 3} ${eyy} q3 3 6 0" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/>`;
    else if (eyes === 'wide') g += `<circle cx="${sx}" cy="${eyy}" r="4" fill="#fff"/><circle cx="${sx + look[0]}" cy="${eyy + look[1]}" r="2" fill="${C.ink}"/>`;
    else g += `<circle cx="${sx + look[0]}" cy="${eyy + look[1]}" r="2.4" fill="${C.ink}"/>`;
  }
  g += `<circle cx="-10" cy="${eyy + 6}" r="3.5" fill="#FF8FA3" opacity=".5"/><circle cx="10" cy="${eyy + 6}" r="3.5" fill="#FF8FA3" opacity=".5"/>`;
  const m = o.mouth || 'smile', myy = eyy + 8;
  if (m === 'o') g += `<ellipse cx="0" cy="${myy}" rx="3" ry="3.8" fill="${C.ink}"/>`;
  else if (m === 'grin') g += `<path d="M-6 ${myy - 2} Q0 ${myy + 7} 6 ${myy - 2}Z" fill="#7A2E2E"/>`;
  else if (m === 'flat') g += `<path d="M-4 ${myy} q4 -2 8 1" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/>`;
  else if (m === 'sour') g += `<path d="M-5 ${myy + 1} q2.5 -4 5 0 q2.5 4 5 0" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/>`;
  else g += `<path d="M-5 ${myy - 2} Q0 ${myy + 4} 5 ${myy - 2}" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/>`;
  return `<g transform="translate(${f(o.x)} ${f(o.y)}) rotate(${o.rot || 0}) scale(${o.flip ? -s : s} ${s})">${g}</g>`;
}
// kid poses (hips origin)
const POSE = {
  stand: {}, wave: { hands: [[-21, -5], [24, -52]] }, up: { hands: [[-24, -56], [24, -56]] }, point: { hands: [[-21, -5], [34, -30]] },
  pointUp: { hands: [[-21, -5], [26, -58]] }, sit: { feet: [[-4, 6], [26, 6]], knee: -12 }, hold: { hands: [[-12, -18], [12, -18]] },
  walk: { feet: [[-14, 30], [12, 32]], hands: [[-18, -2], [20, -10]] }, crouch: { feet: [[-14, 18], [14, 18]], knee: 14, hands: [[-18, 6], [20, 6]] },
  climb: { hands: [[-20, -64], [22, -78]], feet: [[-19, 26], [20, 16]], knee: 12, elbow: -3 }, climb2: { hands: [[-22, -78], [20, -62]], feet: [[-20, 16], [18, 28]], knee: 12, elbow: -3 },
  hang: { hands: [[-8, -50], [28, -40]], feet: [[-4, 26], [24, 20]], knee: -12 }, star: { hands: [[-36, -48], [36, -30]], feet: [[-30, 22], [26, 30]], knee: 4, elbow: 0 },
  fall: { hands: [[-30, -56], [30, -60]], feet: [[-24, 26], [22, 30]] }, belay: { hands: [[16, -50], [18, -14]] },
};
const P = (who, x, y, pose = 'stand', o = {}) => person({ ...who, x, y, ...(POSE[pose] || {}), ...o });

// ---------- Pretend powers (always purple) ----------
const glow = (x, y, rx, ry) => `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${PSY}" opacity=".2"/><ellipse cx="${x}" cy="${y}" rx="${rx * 0.76}" ry="${ry * 0.76}" fill="${PSY}" opacity=".2"/>`;
const sp = (x, y, s = 1, c = '#fff') => L.sparkle(x, y, s, c);
const sparks = (x, y, r = 60, n = 5, seed = 1) => { const q = rng(seed); let g = ''; for (let i = 0; i < n; i++) { const a = q() * 6.28, d = r * (0.6 + q() * 0.5); g += sp(f(x + Math.cos(a) * d), f(y + Math.sin(a) * d), 0.6 + q() * 0.5, i % 2 ? '#fff' : '#D9C2FF'); } return g; };
const rings = (x, y, r = 30, n = 3) => L.rings(x, y, r, n, PSY);
const waves = (x1, y1, x2, y2, n = 5) => L.waves(x1, y1, x2, y2, n, PSY);
// see-through sight: a purple-rimmed window with something inside
const lens = (x, y, r, inner, bg = '#FFF8E7') => `<circle cx="${x}" cy="${y}" r="${r + 7}" fill="${PSY}" opacity=".3"/><circle cx="${x}" cy="${y}" r="${r}" fill="${bg}" stroke="${PSY}" stroke-width="6" stroke-dasharray="14 8" stroke-linecap="round"/><g transform="translate(${x} ${y})">${inner}</g>` + sp(x + r * 0.8, y - r * 0.8, 0.9) + sp(x - r * 0.9, y + r * 0.6, 0.7, '#D9C2FF');
// safe-bubble
const bubble = (x, y, r) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${PSY}" opacity=".16"/><circle cx="${x}" cy="${y}" r="${r}" fill="none" stroke="${PSY}" stroke-width="4" opacity=".7"/><path d="M${x - r * 0.62} ${y - r * 0.42} q${r * 0.16} ${-r * 0.3} ${r * 0.44} ${-r * 0.38}" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity=".85"/>`;
// time-peek: a purple cloud window with a small clock
const peek = (x, y, w, h, inner) => `<rect x="${x - w / 2 - 8}" y="${y - h / 2 - 8}" width="${w + 16}" height="${h + 16}" rx="${h * 0.3}" fill="${PSY}" opacity=".3"/><rect x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" rx="${h * 0.26}" fill="#FFF8E7" stroke="${PSY}" stroke-width="6" stroke-dasharray="14 8" stroke-linecap="round"/><g transform="translate(${x} ${y})">${inner}</g><g transform="translate(${x + w / 2 - 4} ${y - h / 2 + 4})"><circle r="15" fill="#fff" stroke="${PSY}" stroke-width="4"/><path d="M0 -8 L0 0 L6 4" fill="none" stroke="${PSY}" stroke-width="3" stroke-linecap="round"/></g>`;
// slow-time: purple haze with a little hourglass
const slow = (x, y, rx, ry) => glow(x, y, rx, ry) + `<g transform="translate(${x + rx * 0.72} ${y - ry * 0.72})"><path d="M-8 -11 L8 -11 L-8 11 L8 11Z" fill="#fff" stroke="${PSY}" stroke-width="3" stroke-linejoin="round"/></g>` + sp(x - rx * 0.8, y - ry * 0.5, 0.8) + sp(x + rx * 0.6, y + ry * 0.7, 0.7, '#D9C2FF');
// whirl-flight trail
const whirl = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" fill="none" stroke="${PSY}" stroke-width="4" stroke-linecap="round" opacity=".75"><path d="M-34 40 q34 14 68 0"/><path d="M-26 62 q26 12 52 0"/><path d="M-16 82 q16 9 32 0"/></g>`;
// thought-lifting cushion under a thing
const lift = (x, y, w = 60) => `<ellipse cx="${x}" cy="${y}" rx="${w / 2}" ry="${w / 6}" fill="${PSY}" opacity=".35"/>` + sp(x - w / 2, y - 8, 0.6) + sp(x + w / 2, y - 4, 0.6, '#D9C2FF');

// ---------- Creatures ----------
const fish = (x, y, s = 1, c = '#FF9F3D', flip) => `<g transform="translate(${x} ${y}) scale(${flip ? -s : s} ${s})"><path d="M-34 0 l-22 -16 l0 32Z" fill="${c}"/><ellipse rx="38" ry="20" fill="${c}"/><path d="M-4 -19 q10 -14 22 -4Z" fill="${c}"/><path d="M10 -12 q-8 12 0 24" fill="none" stroke="#C44D1E" stroke-width="3" stroke-linecap="round"/><circle cx="22" cy="-4" r="5" fill="#fff"/><circle cx="23" cy="-4" r="2.5" fill="${C.ink}"/><path d="M26 7 q5 3 9 -1" fill="none" stroke="${C.ink}" stroke-width="2" stroke-linecap="round"/></g>`;
const bee = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse cx="-6" cy="-16" rx="12" ry="8" fill="#fff" opacity=".85"/><ellipse cx="8" cy="-16" rx="12" ry="8" fill="#fff" opacity=".85"/><ellipse rx="20" ry="14" fill="#FFD23F"/><path d="M-6 -13 L-6 13 M4 -13 L4 13" stroke="${C.ink}" stroke-width="5"/><circle cx="16" cy="-3" r="2.4" fill="${C.ink}"/><circle cx="-2" cy="12" r="4" fill="#FFE98A"/><circle cx="8" cy="13" r="3" fill="#FFE98A"/></g>`;
const owl = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse rx="26" ry="32" fill="#9A7452"/><ellipse cy="8" rx="16" ry="20" fill="#E8D5B5"/><path d="M-22 -24 l6 -16 l8 12Z M22 -24 l-6 -16 l-8 12Z" fill="#9A7452"/><circle cx="-10" cy="-10" r="10" fill="#fff"/><circle cx="10" cy="-10" r="10" fill="#fff"/><circle cx="-10" cy="-10" r="5" fill="${C.ink}"/><circle cx="10" cy="-10" r="5" fill="${C.ink}"/><path d="M-4 -2 L4 -2 L0 6Z" fill="#FFB020"/></g>`;
const bat = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})" fill="#4A3F63"><path d="M0 0 q-14 -16 -30 -6 q6 2 6 10 q8 -6 12 4 q6 -6 12 -2 q6 -4 12 2 q4 -10 12 -4 q0 -8 6 -10 q-16 -10 -30 6Z"/><circle cy="-2" r="6"/></g>`;
const bird = (x, y, s = 1, c = '#3BA7F0', flip) => `<g transform="translate(${x} ${y}) scale(${flip ? -s : s} ${s})"><ellipse rx="22" ry="16" fill="${c}"/><circle cx="18" cy="-12" r="11" fill="${c}"/><path d="M27 -13 l13 3 l-13 4Z" fill="#FFB020"/><circle cx="21" cy="-14" r="2.4" fill="${C.ink}"/><path d="M-6 -4 q-20 -22 -30 -2 q14 10 30 2Z" fill="#00000022"/><path d="M-20 4 l-16 8 l14 2Z" fill="${c}"/></g>`;
const butterfly = (x, y, s = 1, c = '#FF7EB6') => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M0 0 q-34 -40 -40 -8 q0 18 40 8Z M0 0 q34 -40 40 -8 q0 18 -40 8Z" fill="${c}"/><path d="M0 2 q-26 22 -28 4 q4 -10 28 -4Z M0 2 q26 22 28 4 q-4 -10 -28 -4Z" fill="#FFD23F"/><circle cx="-24" cy="-10" r="5" fill="#fff"/><circle cx="24" cy="-10" r="5" fill="#fff"/><rect x="-3" y="-14" width="6" height="30" rx="3" fill="${C.ink}"/></g>`;
const worm = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-26 6 q8 -18 17 0 q8 16 17 0 q7 -14 14 -4" fill="none" stroke="#F08FA8" stroke-width="9" stroke-linecap="round"/><circle cx="20" cy="0" r="1.8" fill="${C.ink}"/></g>`;
const frog = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse rx="24" ry="16" fill="#5DB85B"/><circle cx="-11" cy="-14" r="8" fill="#5DB85B"/><circle cx="11" cy="-14" r="8" fill="#5DB85B"/><circle cx="-11" cy="-15" r="4" fill="#fff"/><circle cx="11" cy="-15" r="4" fill="#fff"/><circle cx="-11" cy="-15" r="2" fill="${C.ink}"/><circle cx="11" cy="-15" r="2" fill="${C.ink}"/><path d="M-9 2 q9 7 18 0" fill="none" stroke="${C.ink}" stroke-width="2.2" stroke-linecap="round"/></g>`;
const beetle = (x, y, s = 1, c = '#3D6FD9') => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-14 6 l-8 8 M0 8 l0 9 M14 6 l8 8" stroke="${C.ink}" stroke-width="3" stroke-linecap="round"/><ellipse rx="18" ry="13" fill="${c}"/><circle cx="20" cy="-2" r="7" fill="${C.ink}"/><line x1="0" y1="-13" x2="0" y2="13" stroke="${C.ink}" stroke-width="2"/></g>`;
const ladybug = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse rx="12" ry="10" fill="#E0362C"/><circle cx="12" cy="0" r="5" fill="${C.ink}"/><line x1="0" y1="-10" x2="0" y2="10" stroke="${C.ink}" stroke-width="1.6"/><circle cx="-5" cy="-4" r="2" fill="${C.ink}"/><circle cx="-4" cy="4" r="2" fill="${C.ink}"/><circle cx="4" cy="-3" r="2" fill="${C.ink}"/></g>`;
const fox = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-30 -6 q-34 -10 -30 -40 q20 4 34 30Z" fill="#E8742C"/><ellipse cx="-6" cy="-10" rx="30" ry="18" fill="#E8742C"/><rect x="-24" y="-2" width="8" height="18" rx="4" fill="#B5541C"/><rect x="6" y="-2" width="8" height="18" rx="4" fill="#B5541C"/><path d="M12 -44 l8 -18 l10 16Z M30 -44 l8 -16 l6 18Z" fill="#E8742C"/><path d="M8 -40 q20 -12 38 0 q-4 22 -19 26 q-15 -4 -19 -26Z" fill="#E8742C"/><path d="M18 -24 q9 10 18 0 q-4 10 -9 11 q-5 -1 -9 -11Z" fill="#fff"/><circle cx="20" cy="-32" r="2.6" fill="${C.ink}"/><circle cx="34" cy="-32" r="2.6" fill="${C.ink}"/><circle cx="27" cy="-17" r="3" fill="${C.ink}"/></g>`;
const snail = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-26 8 q30 8 52 0 q8 -4 6 -22" fill="none" stroke="#E9C58A" stroke-width="11" stroke-linecap="round"/><circle cx="-4" cy="-8" r="18" fill="#C98F52"/><path d="M-4 -8 m-10 0 a10 10 0 1 1 10 10 a6 6 0 1 1 -4 -10" fill="none" stroke="#8E5E36" stroke-width="3" stroke-linecap="round"/><circle cx="32" cy="-16" r="2.4" fill="${C.ink}"/></g>`;
const squirrel = (x, y, s = 1, flip) => `<g transform="translate(${x} ${y}) scale(${flip ? -s : s} ${s})"><path d="M-14 0 q-34 -6 -26 -44 q6 -18 22 -8 q-10 14 4 52Z" fill="#B5713E"/><ellipse cx="0" cy="-14" rx="15" ry="19" fill="#C98548"/><circle cx="8" cy="-40" r="13" fill="#C98548"/><path d="M0 -50 l2 -10 l7 7Z" fill="#C98548"/><circle cx="12" cy="-42" r="2.4" fill="${C.ink}"/><circle cx="20" cy="-37" r="2.2" fill="${C.ink}"/><ellipse cx="4" cy="-10" rx="8" ry="12" fill="#F1D9B5"/></g>`;
const bear = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse cx="0" cy="0" rx="74" ry="40" fill="#8A5A36"/><circle cx="62" cy="-10" r="32" fill="#8A5A36"/><circle cx="44" cy="-36" r="10" fill="#8A5A36"/><circle cx="82" cy="-34" r="10" fill="#8A5A36"/><ellipse cx="74" cy="0" rx="14" ry="10" fill="#D9B68C"/><circle cx="78" cy="-4" r="4" fill="${C.ink}"/><path d="M50 -14 q5 4 10 0" fill="none" stroke="${C.ink}" stroke-width="2.6" stroke-linecap="round"/><circle cx="74" cy="-16" r="4.5" fill="#fff"/><circle cx="75" cy="-16" r="2.4" fill="${C.ink}"/></g>`;
const hare = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse cx="-8" cy="-18" rx="30" ry="22" fill="#fff"/><ellipse cx="-30" cy="0" rx="20" ry="8" fill="#fff"/><ellipse cx="14" cy="2" rx="14" ry="7" fill="#fff"/><circle cx="20" cy="-40" r="15" fill="#fff"/><ellipse cx="14" cy="-66" rx="6" ry="18" fill="#fff" transform="rotate(-10 14 -66)"/><ellipse cx="26" cy="-66" rx="6" ry="18" fill="#fff" transform="rotate(12 26 -66)"/><ellipse cx="26" cy="-64" rx="2.5" ry="11" fill="#FFC9D6" transform="rotate(12 26 -64)"/><circle cx="25" cy="-42" r="2.6" fill="${C.ink}"/><circle cx="34" cy="-36" r="2.4" fill="#FF8FA3"/><circle cx="-38" cy="-20" r="8" fill="#fff"/></g>`;
const geese = (x, y, s = 1) => { let g = ''; for (const [dx, dy] of [[0, 0], [-34, 20], [34, 20], [-68, 40], [68, 40], [-102, 60], [102, 60]]) g += `<path d="M${dx - 14} ${dy + 4} q7 -12 14 -2 q7 -10 14 2" fill="none" stroke="#5A5A66" stroke-width="4" stroke-linecap="round"/>`; return `<g transform="translate(${x} ${y}) scale(${s})">${g}</g>`; };
const skater = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-10 0 L-40 -14 L-60 4 M-6 2 L-30 18 L-56 24 M10 0 L40 -14 L60 4 M6 2 L30 18 L56 24" fill="none" stroke="${C.ink}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/><ellipse rx="22" ry="7" fill="#5A4A3A"/>${[[-60, 4], [-56, 24], [60, 4], [56, 24]].map(([a, b]) => `<ellipse cx="${a}" cy="${b + 3}" rx="10" ry="3.5" fill="none" stroke="#fff" stroke-width="2.5"/>`).join('')}</g>`;

// ---------- Things ----------
const tent = (x, y, s = 1, c = '#FF8A3D') => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-90 0 L0 -110 L90 0Z" fill="${c}"/><path d="M0 -110 L-22 0 L22 0Z" fill="#7A3E1C"/><path d="M0 -110 L22 0 L44 0Z" fill="#FFB877"/></g>`;
const fire = (x, y, s = 1, out) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-34 6 L30 -8 M-30 -8 L34 6" stroke="#7A4A2A" stroke-width="12" stroke-linecap="round"/>${out ? `<path d="M-6 -16 q-10 -16 2 -30 q10 -14 -2 -30" fill="none" stroke="#C9CED6" stroke-width="5" stroke-linecap="round"/>` : `<path d="M0 -70 q30 30 18 54 q-6 14 -18 14 q-14 0 -20 -14 q-10 -22 20 -54Z" fill="#FF8A1F"/><path d="M0 -44 q16 20 9 32 q-4 8 -9 8 q-7 0 -10 -8 q-5 -12 10 -32Z" fill="#FFD23F"/>`}</g>`;
const moon = (x, y, r = 40, phase = 1) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#FFF6C9"/>` + (phase < 1 ? `<circle cx="${x + r * (0.4 + phase * 1.6)}" cy="${y}" r="${r}" fill="#1B2A52"/>` : `<circle cx="${x - r * 0.3}" cy="${y - r * 0.2}" r="${r * 0.18}" fill="#E8DDA6"/><circle cx="${x + r * 0.3}" cy="${y + r * 0.3}" r="${r * 0.13}" fill="#E8DDA6"/>`);
const earth = (x, y, r = 40) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#4BA3E3"/><path d="M${x - r * 0.6} ${y - r * 0.3} q${r * 0.3} ${-r * 0.5} ${r * 0.7} ${-r * 0.2} q${-r * 0.1} ${r * 0.5} ${-r * 0.5} ${r * 0.5}Z M${x} ${y + r * 0.2} q${r * 0.5} ${-r * 0.2} ${r * 0.6} ${r * 0.3} q${-r * 0.3} ${r * 0.4} ${-r * 0.6} ${-r * 0.3}Z" fill="#6CCB7F"/>`;
const satellite = (x, y, s = 1) => `<g transform="translate(${x} ${y}) rotate(-20) scale(${s})"><rect x="-62" y="-12" width="40" height="24" fill="#3B6FD6"/><rect x="22" y="-12" width="40" height="24" fill="#3B6FD6"/><path d="M-42 -12 l0 24 M42 -12 l0 24" stroke="#fff" stroke-width="2"/><rect x="-22" y="-18" width="44" height="36" rx="6" fill="#C9CED6"/><circle cy="24" r="8" fill="#FFC531"/></g>`;
const telescope = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M0 0 L-22 70 M0 0 L22 70 M0 0 L0 70" stroke="#5A5A66" stroke-width="6" stroke-linecap="round"/><g transform="rotate(-35)"><rect x="-50" y="-13" width="100" height="26" rx="6" fill="#E4572E"/><rect x="44" y="-17" width="16" height="34" rx="4" fill="#FFC531"/></g></g>`;
const bike = (x, y, s = 1, c = '#E4572E', lamp) => `<g transform="translate(${x} ${y}) scale(${s})"><g fill="none" stroke="#3C3C4A" stroke-width="6"><circle cx="-52" cy="0" r="34"/><circle cx="56" cy="0" r="34"/></g><g fill="none" stroke="#C9CED6" stroke-width="2"><path d="M-52 -34 L-52 34 M-86 0 L-18 0 M56 -34 L56 34 M22 0 L90 0"/></g><path d="M-52 0 L-10 -4 L-28 -52 L34 -52 L56 0 M-10 -4 L34 -52 M34 -52 L28 -74 L46 -76" fill="none" stroke="${c}" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/><rect x="-42" y="-62" width="30" height="9" rx="4.5" fill="#3C3C4A"/><circle cx="-10" cy="-4" r="9" fill="#FFC531"/>${lamp ? `<circle cx="52" cy="-64" r="8" fill="#FFE98A"/><path d="M60 -64 L130 -86 L130 -36Z" fill="#FFE98A" opacity=".5"/>` : ''}</g>`;
// a child riding a bike: hips sit on the saddle
const rider = (who, x, y, s = 1, o = {}) => bike(x, y, s, o.bikeC, o.lamp) + person({ ...who, x: x - 27 * s, y: y - 70 * s, s, hands: [[58, -14], [62, -8]], feet: [[14, 52], [22, 66]], knee: -10, hat: 'helmet', hatC: o.hatC, ...o });
const robot = (x, y, s = 1, o = {}) => `<g transform="translate(${x} ${y}) scale(${o.flip ? -s : s} ${s})"><circle cx="-22" cy="0" r="13" fill="#3C3C4A"/><circle cx="22" cy="0" r="13" fill="#3C3C4A"/><rect x="-36" y="-62" width="72" height="56" rx="14" fill="#5BC0DE"/><rect x="-24" y="-52" width="48" height="26" rx="8" fill="#1B2A52"/><circle cx="-10" cy="-39" r="5" fill="#7CFFB2"/><circle cx="10" cy="-39" r="5" fill="#7CFFB2"/><line x1="0" y1="-62" x2="0" y2="-80" stroke="#3C3C4A" stroke-width="4"/><circle cx="0" cy="-84" r="6" fill="#FF6B4A"/><circle cx="-14" cy="-16" r="4" fill="#FFC531"/><circle cx="0" cy="-16" r="4" fill="#FF6B4A"/><circle cx="14" cy="-16" r="4" fill="#fff"/></g>`;
const pot = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-46 -40 L46 -40 L38 10 Q0 22 -38 10Z" fill="#3C3C4A"/><ellipse cy="-40" rx="46" ry="10" fill="#E8A33D"/><circle cx="-16" cy="-42" r="5" fill="#5DB85B"/><circle cx="6" cy="-38" r="5" fill="#FF8A3D"/><circle cx="22" cy="-43" r="5" fill="#5DB85B"/><path d="M-46 -32 q-14 0 -14 12 M46 -32 q14 0 14 12" fill="none" stroke="#3C3C4A" stroke-width="6" stroke-linecap="round"/></g>`;
const jug = (x, y, s = 1, fizz) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-24 -70 L24 -70 L20 0 L-20 0Z" fill="#DFF3FB" stroke="#9CCFE5" stroke-width="3"/><path d="M-22 -44 L22 -44 L20 -2 L-20 -2Z" fill="#FFE98A"/><path d="M24 -56 q22 2 20 22 q-2 14 -22 12" fill="none" stroke="#9CCFE5" stroke-width="5"/>${fizz ? [[-10, -52, 6], [6, -60, 8], [-2, -78, 9], [14, -84, 6], [-14, -92, 7], [4, -102, 5], [0, -30, 4], [10, -20, 3]].map(([a, b, r]) => `<circle cx="${a}" cy="${b}" r="${r}" fill="#fff" stroke="#9CCFE5" stroke-width="2"/>`).join('') : ''}</g>`;
const lemon = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><ellipse rx="16" ry="12" fill="#FFE14D"/><ellipse rx="11" ry="7.5" fill="#FFF6B0"/><path d="M-11 0 L11 0 M0 -7.5 L0 7.5" stroke="#FFE14D" stroke-width="2"/></g>`;
const board = (x, y, w = 200, rot = 0, c = '#D9A86A') => `<g transform="translate(${x} ${y}) rotate(${rot})"><rect x="${-w / 2}" y="-11" width="${w}" height="22" rx="4" fill="${c}"/><path d="M${-w / 2 + 14} -3 q20 -5 40 0 M${w / 2 - 70} 4 q20 -5 44 0" fill="none" stroke="#B5844A" stroke-width="2" stroke-linecap="round"/></g>`;
const sled = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})"><path d="M-64 0 L56 0 q16 0 16 -18" fill="none" stroke="#7A4A2A" stroke-width="7" stroke-linecap="round"/><rect x="-58" y="-20" width="110" height="12" rx="5" fill="#E4572E"/><path d="M-40 -8 L-40 0 M30 -8 L30 0" stroke="#7A4A2A" stroke-width="6"/></g>`;
const flashlight = (x, y, s = 1, rot = 0, beam = 180) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})">${beam ? `<path d="M34 -10 L${34 + beam} ${-beam * 0.32} L${34 + beam} ${beam * 0.32} L34 10Z" fill="#FFE98A" opacity=".6"/>` : ''}<rect x="-40" y="-11" width="60" height="22" rx="6" fill="#3B6FD6"/><path d="M20 -16 L36 -20 L36 20 L20 16Z" fill="#C9CED6"/><rect x="-18" y="-15" width="14" height="6" rx="2" fill="#FFC531"/></g>`;
const battery = (x, y, s = 1, rot = 0) => `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})"><rect x="-34" y="-16" width="64" height="32" rx="6" fill="#3C3C4A"/><rect x="-34" y="-16" width="22" height="32" rx="6" fill="#FFC531"/><rect x="30" y="-7" width="8" height="14" rx="2" fill="#C9CED6"/><path d="M12 -6 L12 6 M6 0 L18 0" stroke="#fff" stroke-width="3" stroke-linecap="round"/></g>`;
const bulb = (x, y, s = 1, on = true) => `<g transform="translate(${x} ${y}) scale(${s})">${on ? `<circle r="34" fill="#FFE98A" opacity=".5"/>` : ''}<circle r="20" fill="${on ? '#FFE14D' : '#E6E6EC'}"/><rect x="-9" y="18" width="18" height="14" rx="3" fill="#8C8C96"/></g>`;
const bolt = (x, y, s = 1) => `<path transform="translate(${x} ${y}) scale(${s})" d="M10 -90 L-24 -10 L0 -10 L-16 70 L34 -30 L8 -30 L30 -90Z" fill="#FFE14D" stroke="#fff" stroke-width="5" stroke-linejoin="round"/>`;
const rainbow = (x, y, r = 200) => ['#E0362C', '#FF8A1F', '#FFD23F', '#5DB85B', '#3BA7F0', '#7A5BD9'].map((c, i) => `<path d="M${x - r + i * 13} ${y} A${r - i * 13} ${r - i * 13} 0 0 1 ${x + r - i * 13} ${y}" fill="none" stroke="${c}" stroke-width="13.5"/>`).join('');
const drop = (x, y, s = 1, face) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M0 -22 Q18 4 0 18 Q-18 4 0 -22Z" fill="#5BB8F0"/>${face ? `<circle cx="-5" cy="2" r="2" fill="${C.ink}"/><circle cx="5" cy="2" r="2" fill="${C.ink}"/><path d="M-4 8 q4 4 8 0" fill="none" stroke="${C.ink}" stroke-width="1.8" stroke-linecap="round"/>` : ''}</g>`;
const snowflake = (x, y, r = 60, c = '#fff', w = 7) => { let g = ''; for (let i = 0; i < 6; i++) g += `<g transform="rotate(${i * 60})"><path d="M0 0 L0 ${-r} M0 ${-r * 0.45} l${-r * 0.24} ${-r * 0.2} M0 ${-r * 0.45} l${r * 0.24} ${-r * 0.2} M0 ${-r * 0.75} l${-r * 0.17} ${-r * 0.14} M0 ${-r * 0.75} l${r * 0.17} ${-r * 0.14}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/></g>`; return `<g transform="translate(${x} ${y})">${g}</g>`; };
const thermo = (x, y, s = 1, level = 0.3) => `<g transform="translate(${x} ${y}) scale(${s})"><rect x="-13" y="-120" width="26" height="130" rx="13" fill="#fff" stroke="#C9CED6" stroke-width="4"/><circle cy="18" r="22" fill="#fff" stroke="#C9CED6" stroke-width="4"/><circle cy="18" r="14" fill="#E0362C"/><rect x="-5" y="${-110 + (1 - level) * 110}" width="10" height="${level * 110 + 16}" rx="5" fill="#E0362C"/>${[0, 1, 2, 3, 4].map(i => `<line x1="16" y1="${-100 + i * 22}" x2="26" y2="${-100 + i * 22}" stroke="#8C8C96" stroke-width="3"/>`).join('')}</g>`;
const can = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><rect x="-26" y="-44" width="52" height="46" rx="8" fill="#3BA7F0"/><path d="M26 -30 L58 -52 L62 -44 L26 -14Z" fill="#3BA7F0"/><path d="M-26 -34 q-22 2 -20 20 q2 12 20 8" fill="none" stroke="#2386D1" stroke-width="6"/></g>`;
const sprout = (x, y, s = 1, n = 2) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M0 0 q-4 -20 0 -${20 + n * 12}" fill="none" stroke="#4E9E4A" stroke-width="5" stroke-linecap="round"/>${Array.from({ length: n }, (_, i) => leaf(0, -14 - i * 14, 9, i % 2 ? 70 : -70, '#6CCB7F')).join('')}</g>`;
const bloom = (x, y, s = 1, c = '#FF7EB6') => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M0 0 L0 60" stroke="#4E9E4A" stroke-width="5"/>${leaf(0, 40, 10, 70, '#6CCB7F')}${[0, 60, 120, 180, 240, 300].map(a => `<ellipse cx="${f(Math.cos(a * Math.PI / 180) * 17)}" cy="${f(Math.sin(a * Math.PI / 180) * 17)}" rx="12" ry="12" fill="${c}"/>`).join('')}<circle r="11" fill="#FFD23F"/></g>`;
const bean = (x, y, s = 1, rot = 0) => `<path transform="translate(${x} ${y}) rotate(${rot}) scale(${s})" d="M-14 -6 q14 -14 28 0 q4 14 -8 14 q-8 -6 -14 0 q-10 0 -6 -14Z" fill="#B56A4A"/>`;
const ball = (x, y, r = 22) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#fff"/><path d="M${x} ${y} L${x} ${y - r} A${r} ${r} 0 0 1 ${f(x + r * 0.87)} ${f(y + r * 0.5)}Z" fill="#E0362C"/><path d="M${x} ${y} L${f(x - r * 0.87)} ${f(y + r * 0.5)} A${r} ${r} 0 0 1 ${x} ${y - r}Z" fill="#3BA7F0"/><path d="M${x} ${y} L${f(x + r * 0.87)} ${f(y + r * 0.5)} A${r} ${r} 0 0 1 ${f(x - r * 0.87)} ${f(y + r * 0.5)}Z" fill="#FFD23F"/>`;
const stone = (x, y, rx = 26, ry = 18) => `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="#A9A9B5"/><ellipse cx="${x - rx * 0.3}" cy="${y - ry * 0.3}" rx="${rx * 0.35}" ry="${ry * 0.3}" fill="#C7C7D1"/>`;
const log = (x, y, w = 120, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><rect x="${-w / 2}" y="-18" width="${w}" height="36" rx="18" fill="#8A5A36"/><ellipse cx="${w / 2 - 4}" cy="0" rx="10" ry="18" fill="#D9A86A"/><ellipse cx="${w / 2 - 4}" cy="0" rx="5" ry="9" fill="none" stroke="#8A5A36" stroke-width="2"/></g>`;
const signs = (x, y, items, gap = 70) => items.map((it, i) => `<g transform="translate(${x + i * gap} ${y})"><circle r="${gap * 0.42}" fill="#FFF8E7" opacity=".95"/>${it}</g>`).join('');
const arrow = L.arrow, lines = L.lines, mark = L.mark;

module.exports = { ...L, SW, H, PSY, SCI, sky, ground, hills, rock, stars, snowfall, rain, darkCloud, water, snowGround, snowPine, bareTree, ent, E, UP, person, P, POSE, glow, sp, sparks, rings, waves, lens, bubble, peek, slow, whirl, lift, fish, bee, owl, bat, bird, butterfly, worm, frog, beetle, ladybug, fox, snail, squirrel, bear, hare, geese, skater, tent, fire, moon, earth, satellite, telescope, bike, rider, robot, pot, jug, lemon, board, sled, flashlight, battery, bulb, bolt, rainbow, drop, snowflake, thermo, can, sprout, bloom, bean, ball, stone, log, signs, arrow, lines, mark, thought: L.bubble };
