// Version 2 figures: ents drawn as small trees, and people with jointed limbs and real proportions.
const S = require('./kit4.js');
const { f, rng, shade, mix, INK, lin, smooth, leafP, shadow, canopy } = S;
const C_INK = '#2E211B';
const wrap = (o, g, sh) => `<g transform="translate(${f(o.x)} ${f(o.y)}) rotate(${o.rot || 0}) scale(${o.flip ? -(o.s || 1) : (o.s || 1)} ${o.s || 1})">${sh || ''}<g filter="url(#ink)">${g}</g></g>`;
const BARK = { twig: '#B98A5A', fern: '#8C7458', pip: '#EFE6D2', moss: '#8A7660', burr: '#A8623C', reed: '#C9B37A', maple: '#A9785E', kelp: '#8F8A52', willow: '#A08A68', maeve: '#B89478', rowan: '#8A6C54' };
const PAL = {
  twig: ['#3E9440', '#5CB84A', '#9BDB62'], fern: ['#1C8A72', '#2FBF9B', '#7BE0C0'], pip: ['#D2602A', '#F2913A', '#FFCF57'], moss: ['#2F6B3A', '#4B8F45', '#86BD5E'], burr: ['#5E7A2E', '#86A53C', '#BCD460'],
  reed: ['#5E9440', '#8FBF57', '#C2E07A'], maple: ['#B5361E', '#E0562B', '#FF9A3D'], kelp: ['#6E7A2A', '#9AA83E', '#CFD46A'], willow: ['#6E9E3A', '#9CC452', '#CDE57A'], maeve: ['#D9749C', '#F5A3C0', '#FFDCE8'], rowan: ['#2F7A3C', '#4EA052', '#8ACB6C'],
};
function ent(o) {
  const k = o.kind, big = k === 'willow' || k === 'maeve' || k === 'rowan';
  const h = big ? 104 : k === 'pip' ? 46 : 58, w = big ? 22 : k === 'pip' ? 17 : 19;
  const bark = BARK[k], D = shade(bark, 0.6), L = mix(bark, '#FFF8E4', 0.45), pal = PAL[k], look = o.look || [0, 0];
  const R = [[0.5 * w, -1.02 * h], [0.95 * w, -0.9 * h], [1.06 * w, -0.72 * h], [0.96 * w, -0.5 * h], [0.8 * w, -0.33 * h], [0.82 * w, -0.16 * h], [1.0 * w, -7], [1.5 * w, -2], [1.95 * w, 3], [1.2 * w, 4.5], [0.85 * w, 0.5], [0.5 * w, 5], [0.15 * w, 2.5]];
  const pts = [...R, ...R.slice().reverse().map(([x, y]) => [-x, y])];
  const [gf, gd] = lin([[0, L], [0.4, bark], [1, D]]);
  const sy = -0.46 * h, aw = big ? 6 : 5;
  const aL = o.armL || [-w - 15, sy + 20], aR = o.armR || [w + 15, sy + 20];
  let g = '';
  const arm = (sx, hand, sg) => {
    const mx = (sx + hand[0]) / 2, my = (sy + hand[1]) / 2, dx = hand[0] - sx, dy = hand[1] - sy, len = Math.hypot(dx, dy) || 1, ex = mx + (-dy / len) * 7 * sg, ey = my + (dx / len) * 7 * sg;
    let a = `<path d="M${f(sx)} ${f(sy)} Q${f(ex)} ${f(ey)} ${f(hand[0])} ${f(hand[1])}" fill="none" stroke="${D}" stroke-width="${aw}" stroke-linecap="round"/><path d="M${f(sx)} ${f(sy - 0.8)} Q${f(ex)} ${f(ey - 0.8)} ${f(hand[0])} ${f(hand[1] - 0.6)}" fill="none" stroke="${bark}" stroke-width="${aw * 0.42}" stroke-linecap="round"/>`;
    const ang = Math.atan2(hand[1] - ey, hand[0] - ex);
    for (const d of [-0.75, 0, 0.75]) a += `<line x1="${f(hand[0])}" y1="${f(hand[1])}" x2="${f(hand[0] + Math.cos(ang + d) * 8)}" y2="${f(hand[1] + Math.sin(ang + d) * 8)}" stroke="${D}" stroke-width="${aw * 0.5}" stroke-linecap="round"/>`;
    // a side twig with leaves at the elbow
    const ta = ang - sg * 1.3; a += `<line x1="${f(ex)}" y1="${f(ey)}" x2="${f(ex + Math.cos(ta) * 9)}" y2="${f(ey + Math.sin(ta) * 9)}" stroke="${D}" stroke-width="2" stroke-linecap="round"/>` + leafP(ex + Math.cos(ta) * 9, ey + Math.sin(ta) * 9, 4.6, ta * 57.3 + 90, pal[1]) + leafP(ex + Math.cos(ta) * 5, ey + Math.sin(ta) * 5, 3.6, ta * 57.3 + 90 + sg * 70, pal[2]);
    return a;
  };
  const strands = (n, len, cols, spread) => { let s = ''; const r = rng(31); for (let i = 0; i < n; i++) { const t = i / (n - 1) - 0.5, x1 = t * spread * 0.7, xe = t * spread * 1.5 + (r() - 0.5) * 6, ye = -h + len * (0.7 + r() * 0.35) - Math.abs(t) * 10, c = cols[i % cols.length]; s += `<path d="M${f(x1)} ${f(-h - 16)} Q${f(xe * 1.05)} ${f(-h - 26)} ${f(xe)} ${f(ye)}" fill="none" stroke="${shade(c, 0.8)}" stroke-width="2" stroke-linecap="round"/>`; for (let q = 0.4; q <= 1; q += 0.12) { const px = x1 + (xe - x1) * (0.55 + q * 0.45), py = -h - 16 + (ye + h + 16) * q; s += leafP(px, py, 3.6, t < 0 ? -155 : 155, c, false) + leafP(px, py, 3.6, t < 0 ? 165 : -165, shade(c, 1.12), false); } } return s; };
  // things that hang behind the trunk
  if (k === 'willow') g += strands(11, 86, pal, 46);
  if (k === 'kelp') { const r = rng(5); for (let i = 0; i < 6; i++) { const sg = i % 2 ? 1 : -1, x0 = sg * (4 + i * 2), amp = 9 + r() * 5, len = 50 + r() * 22; let d = `M${f(x0)} ${-h - 10}`; for (let q = 1; q <= 4; q++) d += ` q${f(sg * amp * (q % 2 ? 1 : -0.4) + sg * 5)} ${f(len / 8)} ${f(sg * 3)} ${f(len / 4)}`; g += `<path d="${d}" fill="none" stroke="${pal[i % 3]}" stroke-width="${f(6 + r() * 3)}" stroke-linecap="round" stroke-linejoin="round"/>`; } }
  if (k === 'fern') { const r = rng(9); for (let i = 0; i < 9; i++) { const a = (-172 + i * 20.5) * Math.PI / 180, Ln = 40 + r() * 8, ex = Math.cos(a) * Ln, ey = -h - 4 + Math.sin(a) * Ln + Math.abs(Math.cos(a)) * 16, mx = Math.cos(a) * Ln * 0.55, my = -h - 4 + Math.sin(a) * Ln * 0.95; g += `<path d="M0 ${-h + 2} Q${f(mx)} ${f(my)} ${f(ex)} ${f(ey)}" fill="none" stroke="${pal[0]}" stroke-width="2.2" stroke-linecap="round"/>`; for (let t = 0.22; t < 1.01; t += 0.13) { const px = 2 * (1 - t) * t * mx + t * t * ex, py = (1 - t) * (1 - t) * (-h + 2) + 2 * (1 - t) * t * my + t * t * ey, tx = 2 * (1 - t) * mx + 2 * t * (ex - mx), ty = 2 * (1 - t) * (my + h - 2) + 2 * t * (ey - my), ang = Math.atan2(ty, tx) * 57.3 + 90, q = 5.2 * (1.15 - t * 0.7); g += leafP(px, py, q, ang + 68, pal[1], false) + leafP(px, py, q, ang - 68, pal[2], false); } } }
  if (k === 'reed') { for (const [dx, hh, lean] of [[-10, 50, -16], [-4, 66, -6], [3, 72, 5], [9, 56, 16], [-14, 36, -24], [14, 40, 24]]) g += `<path d="M${dx - 3} ${-h + 4} Q${f(dx + lean * 0.3)} ${f(-h - hh * 0.6)} ${f(dx + lean)} ${f(-h - hh)} Q${f(dx + lean * 0.5 + 3)} ${f(-h - hh * 0.5)} ${dx + 3} ${-h + 4}Z" fill="${pal[Math.abs(dx) % 3]}"/>`; for (const [dx, hh] of [[-5, 78], [6, 88], [0, 64]]) g += `<path d="M${dx * 0.4} ${-h} L${dx} ${-h - hh}" stroke="${pal[0]}" stroke-width="2.4"/><rect x="${dx - 4.5}" y="${-h - hh - 4}" width="9" height="24" rx="4.5" fill="#7A4A2A"/><path d="M${dx} ${-h - hh - 4} l0 -8" stroke="#7A4A2A" stroke-width="1.6"/>`; }
  g += arm(-0.86 * w, aL, -1) + arm(0.86 * w, aR, 1);
  // trunk
  g += gd + `<path d="${smooth(pts)}" fill="${gf}"/>`;
  g += `<ellipse cx="${f(-w * 0.1)}" cy="${f(-h * 0.22)}" rx="${f(w * 0.4)}" ry="${f(h * 0.13)}" fill="${L}" opacity=".5"/>`;
  const bs = `fill="none" stroke="${D}" stroke-linecap="round" opacity=".7"`;
  g += `<path d="M${f(-w * 0.72)} ${f(-h * 0.44)} q-3 ${f(h * 0.14)} 2 ${f(h * 0.3)}" stroke-width="1.6" ${bs}/><path d="M${f(w * 0.7)} ${f(-h * 0.42)} q3 ${f(h * 0.12)} -1 ${f(h * 0.28)}" stroke-width="1.8" ${bs}/><path d="M${f(-w * 0.3)} ${f(-h * 0.13)} q2 ${f(h * 0.04)} -1 ${f(h * 0.09)}" stroke-width="1.4" ${bs}/><path d="M${f(w * 0.36)} ${f(-h * 0.2)} q-2 ${f(h * 0.06)} 2 ${f(h * 0.14)}" stroke-width="1.4" ${bs}/><path d="M${f(-w * 1.0)} -4 q${f(w * 0.3)} -5 ${f(w * 0.5)} -12 M${f(w * 1.05)} -4 q${f(-w * 0.3)} -5 ${f(-w * 0.45)} -11" stroke-width="1.5" ${bs}/>`;
  g += `<path d="M${f(w * 0.3)} ${f(-h * 0.28)} a3.6 3.2 0 1 1 -1 -2.6 a1.7 1.5 0 1 0 0.5 1.5" stroke-width="1.5" ${bs}/>`;
  if (k === 'pip') g += [[-0.6, 0.4], [0.5, 0.32], [-0.35, 0.17], [0.6, 0.5], [-0.75, 0.25], [0.15, 0.1]].map(([a, b], i) => `<path d="M${f(w * a - 4)} ${f(-h * b)} q4 ${i % 2 ? 1.5 : -1.5} 8 0" stroke="#4A3B2E" stroke-width="2.2" stroke-linecap="round" fill="none" opacity=".8"/>`).join('');
  if (k === 'moss') g += [[-0.75, 0.36, 6], [0.7, 0.2, 5], [-0.95, 0.07, 6], [0.5, 0.45, 4]].map(([a, b, q]) => `<circle cx="${f(w * a)}" cy="${f(-h * b)}" r="${q}" fill="#6FA34A"/><circle cx="${f(w * a - 1.5)}" cy="${f(-h * b - 1.5)}" r="${q * 0.5}" fill="#9CCB6A"/>`).join('');
  // crown
  const cy = -h - 15;
  if (k === 'twig') g += `<path d="M6 ${-h - 30} q4 -18 16 -26" fill="none" stroke="${D}" stroke-width="3" stroke-linecap="round"/>` + leafP(22, -h - 56, 7, 55, pal[2]) + leafP(14, -h - 46, 5.5, -40, pal[1]) + canopy(0, cy - 3, 30, 23, pal, 11);
  else if (k === 'pip') g += canopy(0, cy + 2, 24, 18, pal, 12) + leafP(-20, cy + 16, 5, -140, pal[2]) + leafP(22, cy + 14, 5, 150, pal[0]);
  else if (k === 'moss') g += canopy(0, cy - 1, 29, 21, pal, 13) + `<g transform="translate(15 ${cy - 17})"><path d="M-3 0 Q-4 -7 -2 -11 L2 -11 Q4 -7 3 0Z" fill="#FFF3DC"/><path d="M-10 -10 Q-9 -21 0 -21 Q9 -21 10 -10 Q0 -7 -10 -10Z" fill="#E5483A"/><circle cx="-4" cy="-15" r="1.8" fill="#fff"/><circle cx="3" cy="-17" r="1.5" fill="#fff"/></g>`;
  else if (k === 'burr') g += canopy(0, cy - 2, 29, 22, pal, 14) + [[-22, cy + 6], [20, cy + 9], [3, cy - 22]].map(([x, y]) => { let s = ''; for (let i = 0; i < 12; i++) { const a = i * 30 * Math.PI / 180; s += `<line x1="${x}" y1="${y}" x2="${f(x + Math.cos(a) * 9)}" y2="${f(y + Math.sin(a) * 9)}" stroke="#B9832E" stroke-width="1.6" stroke-linecap="round"/>`; } return s + `<circle cx="${x}" cy="${y}" r="5.5" fill="#D9A441"/>`; }).join('');
  else if (k === 'maple') g += [-1, 1].map(sg => `<g transform="translate(${sg * 30} ${cy + 12}) rotate(${sg * 35})"><ellipse cx="0" cy="-9" rx="5" ry="12" fill="#F0DDAE"/><path d="M0 2 L0 -18" stroke="#C9A866" stroke-width="1"/><circle cx="0" cy="3" r="3.4" fill="#C98A4A"/></g>`).join('') + canopy(0, cy - 3, 30, 22, pal, 15);
  else if (k === 'kelp') g += canopy(0, cy + 4, 20, 13, pal, 16, { leaves: 0 }) + [[-12, cy - 4], [10, cy - 7], [0, cy - 12]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="4.2" fill="#E3DA7A"/><circle cx="${x - 1.2}" cy="${y - 1.2}" r="1.4" fill="#fff" opacity=".8"/>`).join('');
  else if (k === 'willow') g += canopy(0, cy - 2, 27, 18, pal, 17) + strands(5, 40, pal, 30);
  else if (k === 'maeve') g += canopy(0, cy - 5, 33, 25, pal, 18, { leaves: 6 }) + [[-16, cy - 12, '#fff'], [12, cy - 18, '#FFF1B8'], [0, cy - 2, '#fff'], [22, cy - 1, '#FFE3EE'], [-24, cy + 4, '#FFF1B8'], [-4, cy - 26, '#FFE3EE'], [8, cy + 10, '#fff']].map(([x, y, c]) => [0, 72, 144, 216, 288].map(a => `<circle cx="${f(x + Math.cos(a / 57.3) * 3.6)}" cy="${f(y + Math.sin(a / 57.3) * 3.6)}" r="2.9" fill="${c}"/>`).join('') + `<circle cx="${x}" cy="${y}" r="2.1" fill="#F2A93B"/>`).join('') + leafP(-30, cy + 10, 5, -120, '#6CBF6A') + leafP(31, cy + 8, 5, 125, '#6CBF6A');
  else if (k === 'rowan') g += canopy(0, cy - 5, 33, 25, pal, 19) + [[-14, cy - 8], [13, cy - 14], [2, cy + 8], [-24, cy + 8]].map(([x, y]) => [[0, 0], [5, 3], [-4, 4], [1, 7]].map(([a, b]) => `<circle cx="${x + a}" cy="${y + b}" r="3.6" fill="#D9342B"/><circle cx="${x + a - 1}" cy="${y + b - 1.1}" r="1" fill="#fff" opacity=".85"/>`).join('')).join('');
  // face
  const ey = -h * (big ? 0.72 : 0.68), ex = w * 0.42, er = big ? 6.4 : 6.8, eyes = o.eyes || 'open';
  for (const sx of [-ex, ex]) {
    const sg = Math.sign(sx);
    if (eyes === 'closed') g += `<path d="M${f(sx - er * 0.85)} ${f(ey)} q${f(er * 0.85)} ${f(er * 0.7)} ${f(er * 1.7)} 0" fill="none" stroke="${C_INK}" stroke-width="2.2" stroke-linecap="round"/>`;
    else if (eyes === 'happy') g += `<path d="M${f(sx - er * 0.85)} ${f(ey + 2)} q${f(er * 0.85)} ${f(-er)} ${f(er * 1.7)} 0" fill="none" stroke="${C_INK}" stroke-width="2.2" stroke-linecap="round"/>`;
    else { const Rr = eyes === 'wide' ? er * 1.12 : er; g += `<ellipse cx="${f(sx)}" cy="${f(ey)}" rx="${f(Rr * 0.9)}" ry="${f(Rr)}" fill="#FFFDF6"/><circle cx="${f(sx + look[0])}" cy="${f(ey + look[1] + 0.6)}" r="${f(Rr * 0.56)}" fill="#6B4526"/><circle cx="${f(sx + look[0])}" cy="${f(ey + look[1] + 0.6)}" r="${f(Rr * 0.32)}" fill="${C_INK}"/><circle cx="${f(sx + look[0] + 1.5)}" cy="${f(ey + look[1] - 1.4)}" r="1.5" fill="#fff"/><path d="M${f(sx - Rr * 0.9)} ${f(ey - Rr * 0.35)} Q${f(sx)} ${f(ey - Rr * 1.3)} ${f(sx + Rr * 0.9)} ${f(ey - Rr * 0.35)}" fill="none" stroke="${D}" stroke-width="1.6" stroke-linecap="round"/>`; }
    g += `<path d="M${f(sx - sg * er * 0.8)} ${f(ey - er - (eyes === 'wide' ? 5 : 3.4))} q${f(sg * er * 0.8)} ${eyes === 'wide' ? -3.5 : -2.5} ${f(sg * er * 1.6)} ${eyes === 'wide' ? -0.5 : 1.2}" fill="none" stroke="${D}" stroke-width="2.2" stroke-linecap="round"/>`;
  }
  if (k === 'willow') g += `<circle cx="${f(-ex)}" cy="${f(ey)}" r="${er + 2.4}" fill="none" stroke="#C44D7B" stroke-width="2"/><circle cx="${f(ex)}" cy="${f(ey)}" r="${er + 2.4}" fill="none" stroke="#C44D7B" stroke-width="2"/><line x1="${f(-ex + er + 2.4)}" y1="${f(ey)}" x2="${f(ex - er - 2.4)}" y2="${f(ey)}" stroke="#C44D7B" stroke-width="2"/>`;
  const my = ey + er + 5.5;
  g += `<ellipse cx="0" cy="${f(ey + er * 0.75)}" rx="2.8" ry="2.1" fill="${D}" opacity=".8"/>`;
  g += `<circle cx="${f(-ex - 4)}" cy="${f(my - 1.5)}" r="4" fill="#FF8FA3" opacity=".5"/><circle cx="${f(ex + 4)}" cy="${f(my - 1.5)}" r="4" fill="#FF8FA3" opacity=".5"/>`;
  if (k === 'rowan') g += `<path d="M-13 ${f(my + 1)} q6.5 -7 13 0 q6.5 -7 13 0 q-6.5 6.5 -13 1 q-6.5 5.5 -13 -1Z" fill="#EFE8D0"/>`;
  const m = o.mouth || 'smile';
  if (m === 'o') g += `<ellipse cx="0" cy="${f(my + 2.5)}" rx="3.2" ry="4.2" fill="#5A2424"/>`;
  else if (m === 'grin') g += `<path d="M-6.5 ${f(my)} Q0 ${f(my + 10)} 6.5 ${f(my)}Z" fill="#6E2A2A"/><path d="M-3 ${f(my + 5.6)} q3 -1.8 6 0" stroke="#F08A8A" stroke-width="1.8" fill="none"/>`;
  else if (k !== 'rowan') g += `<path d="M-5.5 ${f(my)} Q0 ${f(my + 5.5)} 5.5 ${f(my)}" fill="none" stroke="${C_INK}" stroke-width="2" stroke-linecap="round"/>`;
  if (o.scarf) g += `<path d="M${f(-w * 0.9)} ${f(-h * 0.42)} q${w} 8 ${f(2 * w * 0.9)} 0 l0 8 q${-w} 8 ${f(-2 * w * 0.9)} 0Z" fill="${o.scarf}"/><rect x="${f(w * 0.3)}" y="${f(-h * 0.42 + 8)}" width="8" height="17" rx="3" fill="${o.scarf}"/>`;
  return wrap(o, g, o.noShadow ? '' : shadow(4, 3, w * 2.1, 6, 0.24));
}
const E = (kind, x, y, s = 1, o = {}) => ent({ kind, x, y, s, ...o });

// ---------- people ----------
function ik(ax, ay, tx, ty, l1, l2, dir) {
  let dx = tx - ax, dy = ty - ay, d = Math.hypot(dx, dy) || 0.001; const max = l1 + l2 - 0.4;
  if (d > max) { tx = ax + dx / d * max; ty = ay + dy / d * max; d = max; dx = tx - ax; dy = ty - ay; }
  const a = Math.acos(Math.max(-1, Math.min(1, (l1 * l1 + d * d - l2 * l2) / (2 * l1 * d)))), b = Math.atan2(dy, dx);
  const c1 = [ax + Math.cos(b + a) * l1, ay + Math.sin(b + a) * l1], c2 = [ax + Math.cos(b - a) * l1, ay + Math.sin(b - a) * l1];
  // dir: 'low' picks the lower joint (elbows), a number picks the side the joint leans to (knees)
  const j = dir === 'low' ? (ty > ay + (l1 + l2) * 0.45 ? (Math.abs(c1[0]) > Math.abs(c2[0]) ? c1 : c2) : (c1[1] > c2[1] ? c1 : c2)) : ((c1[0] - c2[0]) * dir > 0 ? c1 : c2);
  return [j, [tx, ty]];
}
const dims = (A) => A ? { hrx: 10.5, hry: 12, T: 36, sw: 12, hw: 8, ua: 19, fa: 18, th: 23, sh: 23, aw: 7.6, lw: 10.5 } : { hrx: 11.5, hry: 12.5, T: 23, sw: 9.5, hw: 6.8, ua: 14.5, fa: 14, th: 15, sh: 16, aw: 6.6, lw: 8.8 };
function person(o) {
  const A = !!o.adult, d = dims(A), { hrx, hry, T, sw, hw } = d, L = d.th + d.sh;
  const skin = o.skin || '#F2C29B', hair = o.hair || '#6B4423', shirt = o.shirt || '#3FA65B', pants = o.pants || '#3B6FD6', shoe = o.shoe || '#4A4A55';
  const skD = shade(skin, 0.8), hairD = shade(hair, 0.68), shD = shade(shirt, 0.75), look = o.look || [0, 0];
  const hands = o.hands || [[-sw - 3, -T + d.ua + d.fa - 1.6], [sw + 3, -T + d.ua + d.fa - 1.6]], feet = o.feet || [[-hw + 0.8, L - 0.5], [hw - 0.8, L - 0.5]];
  const hy = -T - 5 - hry, seg = (a, b, w, c) => `<line x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/>`;
  let back = '', g = '';
  // hair behind the head
  if (o.style === 'pony') back += `<path d="M${-hrx + 2} ${hy - 6} q-15 2 -13 22 q1 6 5 8 q-1 -12 9 -20Z" fill="${hair}"/><circle cx="${-hrx + 1}" cy="${hy - 3}" r="2.4" fill="${o.tie || '#E4572E'}"/>`;
  if (o.style === 'long') back += `<path d="M${-hrx - 2} ${hy - 2} Q${-hrx - 6} ${hy + hry + 14} ${-hrx + 4} ${hy + hry + 16} L${hrx - 4} ${hy + hry + 16} Q${hrx + 6} ${hy + hry + 14} ${hrx + 2} ${hy - 2}Z" fill="${hair}"/>`;
  if (o.style === 'bob') back += `<path d="M${-hrx - 2} ${hy - 2} Q${-hrx - 4} ${hy + hry + 2} ${-hrx + 3} ${hy + hry + 3} L${hrx - 3} ${hy + hry + 3} Q${hrx + 4} ${hy + hry + 2} ${hrx + 2} ${hy - 2}Z" fill="${hair}"/>`;
  if (o.style === 'buns') back += `<circle cx="${-hrx + 2}" cy="${hy - hry + 2}" r="6" fill="${hair}"/><circle cx="${hrx - 2}" cy="${hy - hry + 2}" r="6" fill="${hair}"/>`;
  if (o.style === 'braids') for (const sg of [-1, 1]) back += [0, 1, 2].map(i => `<ellipse cx="${sg * (hrx + 1.5)}" cy="${hy + 7 + i * 7}" rx="3.8" ry="4.4" fill="${hair}"/>`).join('') + `<circle cx="${sg * (hrx + 1.5)}" cy="${hy + 28}" r="2.6" fill="${o.tie || '#E4572E'}"/>`;
  // legs
  feet.forEach((p, i) => {
    const sg = i ? 1 : -1, dir = (o.kneeDir == null ? sg : o.kneeDir), [kn, ft] = ik(sg * hw * 0.62, 0, p[0], p[1], d.th, d.sh, dir), fd = o.face || sg;
    g += seg([sg * hw * 0.62, 0], kn, d.lw, pants) + (o.shorts ? seg(kn, ft, d.lw - 1.8, skin) + (o.bare ? '' : seg([ft[0], ft[1] - 4], ft, d.lw - 1.4, o.sock || '#fff')) : seg(kn, ft, d.lw - 0.8, pants));
    if (o.bare) { g += `<g transform="translate(${f(ft[0])} ${f(ft[1])}) scale(${fd} 1)"><path d="M-4.6 3.6 Q-5.4 -3 -1 -3.4 Q3 -2.6 6.4 -0.6 Q9.8 0.6 9.4 3.6Z" fill="${skin}"/><path d="M6 0.4 l0.4 1.8 M7.8 1 l0.2 1.4" stroke="${shade(skin, 0.7)}" stroke-width="0.9" stroke-linecap="round"/></g>`; return; }
    g += `<g transform="translate(${f(ft[0])} ${f(ft[1])}) scale(${fd} 1)"><path d="M-5 3.6 Q-6 -3.6 0 -3.6 Q4 -3.6 8 0 Q10.6 1.4 10.4 3.6Z" fill="${shoe}"/><path d="M-5 3.8 L10.4 3.8" stroke="#FFFDF4" stroke-width="2" stroke-linecap="round"/><path d="M1 -2.6 l3 2.2" stroke="#FFFDF4" stroke-width="1" opacity=".8"/></g>`;
  });
  // torso
  const [tf, td] = lin([[0, mix(shirt, '#fff', 0.18)], [0.55, shirt], [1, shD]]);
  g += `<rect x="-3.2" y="${-T - 7}" width="6.4" height="9" fill="${skD}"/>`;
  g += td + `<path d="M${-sw} ${-T + 3} Q${-sw} ${-T - 2.5} ${-sw + 4.5} ${-T - 3} L${sw - 4.5} ${-T - 3} Q${sw} ${-T - 2.5} ${sw} ${-T + 3} L${hw + 1.6} 1.5 Q0 4.5 ${-hw - 1.6} 1.5Z" fill="${tf}"/>`;
  g += `<path d="M-4.2 ${-T - 3} Q0 ${-T + 3} 4.2 ${-T - 3}Z" fill="${skin}"/><path d="M-4.6 ${-T - 3} Q0 ${-T + 3.6} 4.6 ${-T - 3}" fill="none" stroke="${shD}" stroke-width="1.4"/>`;
  if (o.stripe) g += [0.38, 0.62, 0.86].map(t => `<path d="M${f(-sw + (sw - hw) * t * 0.9)} ${f(-T + T * t)} q${f(sw * 0.9)} 2.4 ${f((sw - (sw - hw) * t * 0.9) * 2)} 0" fill="none" stroke="${o.stripe}" stroke-width="2.6"/>`).join('');
  else if (o.logo) g += `<circle cx="0" cy="${f(-T * 0.52)}" r="4.2" fill="${o.logo}"/>`;
  else g += `<rect x="${f(sw * 0.2)}" y="${f(-T * 0.68)}" width="4.6" height="4.6" rx="1" fill="none" stroke="${shD}" stroke-width="1.1"/>`;
  g += `<path d="M${-hw - 1.6} 0.5 Q0 3.6 ${hw + 1.6} 0.5 L${hw + 1.4} 3.2 Q0 6.4 ${-hw - 1.4} 3.2Z" fill="${shade(pants, 0.82)}"/>`;
  if (o.harness) g += `<path d="M${-hw - 1.6} -1.6 Q0 1.6 ${hw + 1.6} -1.6" fill="none" stroke="#3C3C4A" stroke-width="3.4" stroke-linecap="round"/><circle cx="0" cy="1.6" r="2.8" fill="none" stroke="#3C3C4A" stroke-width="1.8"/>`;
  // a small chalk bag clipped to the harness belt, the way climbers really carry chalk (nit log 2026-12-22)
  if (o.chalk) g += `<g transform="translate(${-hw - 1.2} 1.2) rotate(10) scale(0.8)"><path d="M0 -1.5 L0 1" stroke="#3C3C4A" stroke-width="1.4"/><path d="M-3.6 1 Q-5.6 7 -3 10 Q0 12 3 10 Q5.6 7 3.6 1Z" fill="${o.chalk === true ? "#2F8FD8" : o.chalk}"/><path d="M-3.9 1 Q0 3 3.9 1" fill="none" stroke="#1B5E96" stroke-width="1.5" stroke-linecap="round"/><path d="M-4.2 6 Q0 7.6 4.2 6" fill="none" stroke="#9AD0F5" stroke-width="0.9"/></g>`;
  if (o.vest) g += `<path d="M${-sw + 0.5} ${-T} L${-sw + 0.5} ${-T * 0.25} Q0 ${-T * 0.15} ${sw - 0.5} ${-T * 0.25} L${sw - 0.5} ${-T} L4.5 ${-T - 3} L0 ${-T + 5} L-4.5 ${-T - 3}Z" fill="${o.vest}"/><path d="M0 ${-T + 5} L0 ${-T * 0.2}" stroke="${shade(o.vest, 0.7)}" stroke-width="1.4"/><path d="M${-sw + 1} ${-T * 0.55} l${2 * sw - 2} 0" stroke="#fff" stroke-width="2" opacity=".85"/>`;
  // arms
  hands.forEach((p, i) => {
    const sg = i ? 1 : -1, sx = sg * (sw - 1.2), sy = -T + 1, [el, hd] = ik(sx, sy, p[0], p[1], d.ua, d.fa, o.elbowDir == null ? 'low' : o.elbowDir * sg);
    const slv = o.sleeve || shirt;
    g += seg([sx, sy], el, d.aw, o.long || o.sleeve ? slv : skin) + seg(el, hd, d.aw - 1.2, o.long || o.sleeve ? slv : skin);
    if (!(o.long || o.sleeve)) g += seg([sx, sy], [sx + (el[0] - sx) * 0.6, sy + (el[1] - sy) * 0.6], d.aw + 1.4, shirt);
    const ang = Math.atan2(hd[1] - el[1], hd[0] - el[0]), hx = hd[0] + Math.cos(ang) * 2.4, hyy = hd[1] + Math.sin(ang) * 2.4;
    g += `<circle cx="${f(hx)}" cy="${f(hyy)}" r="${f(d.aw * 0.56)}" fill="${o.mitt || skin}"/><circle cx="${f(hx + Math.cos(ang - sg * 1.3) * 3.4)}" cy="${f(hyy + Math.sin(ang - sg * 1.3) * 3.4)}" r="1.7" fill="${o.mitt || skin}"/>`;
  });
  // head
  g += `<circle cx="${-hrx + 0.6}" cy="${hy + 2.5}" r="2.8" fill="${skin}"/><circle cx="${hrx - 0.6}" cy="${hy + 2.5}" r="2.8" fill="${skin}"/>`;
  g += `<path d="M${-hrx} ${hy - 1} Q${-hrx} ${hy - hry} 0 ${hy - hry} Q${hrx} ${hy - hry} ${hrx} ${hy - 1} Q${hrx} ${hy + hry * 0.72} ${hrx * 0.45} ${hy + hry * 0.94} Q0 ${hy + hry * 1.06} ${-hrx * 0.45} ${hy + hry * 0.94} Q${-hrx} ${hy + hry * 0.72} ${-hrx} ${hy - 1}Z" fill="${skin}"/>`;
  const cap = `<path d="M${-hrx - 0.8} ${hy + 0.5} Q${-hrx - 1.6} ${hy - hry - 2.4} 0 ${hy - hry - 2.4} Q${hrx + 1.6} ${hy - hry - 2.4} ${hrx + 0.8} ${hy + 0.5} Q${hrx * 0.86} ${hy - hry * 0.5} ${hrx * 0.25} ${hy - hry * 0.52} Q${-hrx * 0.45} ${hy - hry * 0.36} ${-hrx - 0.8} ${hy + 0.5}Z" fill="${hair}"/><path d="M${-hrx * 0.4} ${hy - hry - 0.5} q3 4 2 8 M${hrx * 0.25} ${hy - hry - 1.4} q3 3.4 1.4 7 M${hrx * 0.7} ${hy - hry + 1.6} q1.6 3 0 5.6" fill="none" stroke="${hairD}" stroke-width="1.1" stroke-linecap="round"/>`;
  const hat = o.hat;
  if (hat === 'helmet') { const hc = o.hatC || '#FF6B4A'; g += `<path d="M${-hrx - 1.6} ${hy - 1.5} Q${-hrx - 2} ${hy - hry - 4.4} 0 ${hy - hry - 4.4} Q${hrx + 2} ${hy - hry - 4.4} ${hrx + 1.6} ${hy - 1.5}Z" fill="${hc}"/><path d="M${-hrx - 1.6} ${hy - 1.5} l${2 * hrx + 3.2} 0" stroke="${shade(hc, 0.72)}" stroke-width="2"/><path d="M-3.4 ${hy - hry - 3.6} q3.4 -1.4 6.8 0 l-0.8 ${hry - 2} l-5.2 0Z" fill="#fff" opacity=".4"/><path d="M${-hrx + 1.6} ${hy - 0.5} Q${-hrx + 2} ${hy + hry - 1} -2 ${hy + hry + 0.4}" fill="none" stroke="#3C3C4A" stroke-width="1.2"/>`; }
  else if (hat === 'beanie') { const hc = o.hatC || '#E4572E'; g += `<path d="M${-hrx - 1} ${hy - 3} Q${-hrx - 1} ${hy - hry - 6} 0 ${hy - hry - 6} Q${hrx + 1} ${hy - hry - 6} ${hrx + 1} ${hy - 3}Z" fill="${hc}"/><rect x="${-hrx - 1.8}" y="${hy - 6}" width="${2 * hrx + 3.6}" height="6" rx="3" fill="${mix(hc, '#fff', 0.75)}"/><circle cx="0" cy="${hy - hry - 7.4}" r="4.4" fill="${mix(hc, '#fff', 0.75)}"/>`; }
  else if (hat === 'sunhat') { const hc = o.hatC || '#F3D27A'; g += cap + `<ellipse cx="0" cy="${hy - hry * 0.52}" rx="${hrx + 9}" ry="4.6" fill="${hc}"/><path d="M${-hrx + 1.6} ${hy - hry * 0.52} Q${-hrx + 2} ${hy - hry - 5} 0 ${hy - hry - 5} Q${hrx - 2} ${hy - hry - 5} ${hrx - 1.6} ${hy - hry * 0.52}Z" fill="${hc}"/><path d="M${-hrx + 1.6} ${hy - hry * 0.6} q${hrx - 1.6} 3 ${2 * hrx - 3.2} 0" fill="none" stroke="${o.band || '#E4572E'}" stroke-width="2.4"/>`; }
  else if (o.style === 'curly') g += [[-9, -9], [-3, -13], [4, -13], [10, -9], [-12, -2], [12, -2], [0, -9]].map(([x, y]) => `<circle cx="${x}" cy="${hy + y - 1}" r="5.6" fill="${hair}"/>`).join('') + [[-8, -10], [2, -14], [9, -9]].map(([x, y]) => `<path d="M${x - 2} ${hy + y} a2.2 2.2 0 1 1 3.6 1.4" fill="none" stroke="${hairD}" stroke-width="1"/>`).join('');
  else if (o.style === 'bald') g += `<path d="M${-hrx - 0.6} ${hy + 1} q-1 -7 2.4 -9 q-1 5 -0.4 9Z M${hrx + 0.6} ${hy + 1} q1 -7 -2.4 -9 q1 5 0.4 9Z" fill="${hair}"/>`;
  else g += cap;
  if (o.beard) g += `<path d="M${-hrx + 0.6} ${hy + 3} Q${-hrx + 1} ${hy + hry + 2.4} 0 ${hy + hry + 3} Q${hrx - 1} ${hy + hry + 2.4} ${hrx - 0.6} ${hy + 3} Q${hrx * 0.5} ${hy + hry * 0.45} 0 ${hy + hry * 0.5} Q${-hrx * 0.5} ${hy + hry * 0.45} ${-hrx + 0.6} ${hy + 3}Z" fill="${o.beard}"/>`;
  const eyes = o.eyes || 'open', eyy = hy + 2.2, exx = hrx * 0.42;
  for (const sx of [-exx, exx]) {
    if (eyes === 'happy') g += `<path d="M${f(sx - 2.4)} ${f(eyy + 0.8)} q2.4 -3.4 4.8 0" fill="none" stroke="${C_INK}" stroke-width="1.6" stroke-linecap="round"/>`;
    else if (eyes === 'closed') g += `<path d="M${f(sx - 2.4)} ${f(eyy)} q2.4 2.4 4.8 0" fill="none" stroke="${C_INK}" stroke-width="1.6" stroke-linecap="round"/>`;
    else { const Rr = eyes === 'wide' ? 3.1 : 2.5; g += `<ellipse cx="${f(sx)}" cy="${f(eyy)}" rx="${Rr * 0.86}" ry="${Rr}" fill="#fff"/><circle cx="${f(sx + look[0] * 0.5)}" cy="${f(eyy + look[1] * 0.5 + 0.2)}" r="${f(Rr * 0.64)}" fill="${C_INK}"/><circle cx="${f(sx + look[0] * 0.5 + 0.7)}" cy="${f(eyy + look[1] * 0.5 - 0.7)}" r="0.6" fill="#fff"/>`; }
    g += `<path d="M${f(sx - 2.6)} ${f(eyy - (eyes === 'wide' ? 5.6 : 4.6))} q2.6 -1.4 5.2 0" fill="none" stroke="${hairD}" stroke-width="1.2" stroke-linecap="round"/>`;
  }
  if (o.glasses) g += `<circle cx="${f(-exx)}" cy="${f(eyy)}" r="4" fill="none" stroke="${o.glasses}" stroke-width="1.1"/><circle cx="${f(exx)}" cy="${f(eyy)}" r="4" fill="none" stroke="${o.glasses}" stroke-width="1.1"/><path d="M${f(-exx + 4)} ${f(eyy)} L${f(exx - 4)} ${f(eyy)}" stroke="${o.glasses}" stroke-width="1.1"/>`;
  g += `<path d="M-0.8 ${f(eyy + 2.6)} q1.2 1.8 2.6 0.2" fill="none" stroke="${skD}" stroke-width="1.3" stroke-linecap="round"/>`;
  g += `<circle cx="${f(-hrx * 0.66)}" cy="${f(eyy + 4.6)}" r="2.6" fill="#FF8FA3" opacity=".45"/><circle cx="${f(hrx * 0.66)}" cy="${f(eyy + 4.6)}" r="2.6" fill="#FF8FA3" opacity=".45"/>`;
  if (o.freckles) g += [[-7, 3.6], [-5.4, 5], [5.6, 3.6], [7.2, 5]].map(([x, y]) => `<circle cx="${x}" cy="${f(eyy + y)}" r=".6" fill="${shade(skin, 0.6)}"/>`).join('');
  const m = o.mouth || 'smile', myy = eyy + 6.6;
  if (m === 'o') g += `<ellipse cx="0.4" cy="${f(myy)}" rx="1.9" ry="2.5" fill="#5A2424"/>`;
  else if (m === 'grin') g += `<path d="M-4 ${f(myy - 1.4)} Q0.4 ${f(myy + 5)} 4.8 ${f(myy - 1.4)}Z" fill="#6E2A2A"/><path d="M-2.8 ${f(myy - 0.6)} l6.4 0" stroke="#fff" stroke-width="1.3"/>`;
  else if (m === 'flat') g += `<path d="M-2.6 ${f(myy)} q3 -1 6 0.4" fill="none" stroke="${C_INK}" stroke-width="1.4" stroke-linecap="round"/>`;
  else if (m === 'sour') g += `<path d="M-3.4 ${f(myy + 0.6)} q1.8 -2.8 3.6 0 q1.8 2.8 3.6 0" fill="none" stroke="${C_INK}" stroke-width="1.4" stroke-linecap="round"/>`;
  else g += `<path d="M-3.4 ${f(myy - 1.2)} Q0.4 ${f(myy + 3)} 4.2 ${f(myy - 1.2)}" fill="none" stroke="${C_INK}" stroke-width="1.5" stroke-linecap="round"/>`;
  return wrap(o, back + g, o.noShadow ? '' : shadow(2, feet[0][1] + 5, 18, 4, 0.22));
}
const POSE = {
  stand: () => ({}),
  wave: (d) => ({ hands: [null, [d.sw + 12, -d.T - 16]] }), up: (d) => ({ hands: [[-d.sw - 8, -d.T - 20], [d.sw + 8, -d.T - 20]] }),
  point: (d) => ({ hands: [null, [d.sw + 22, -d.T + 5]] }), pointUp: (d) => ({ hands: [null, [d.sw + 15, -d.T - 17]] }),
  hold: (d) => ({ hands: [[-5, -d.T + 15], [5, -d.T + 15]] }),
  walk: (d) => ({ feet: [[-9, d.th + d.sh - 3], [9, d.th + d.sh - 1]], hands: [[-d.sw - 8, -d.T + 19], [d.sw + 9, -d.T + 16]], face: 1 }),
  sit: (d) => ({ feet: [[6, 9], [22, 9]], kneeDir: -1, face: 1 }), crouch: (d) => ({ feet: [[-9, 16], [9, 16]], hands: [[-d.sw - 4, 6], [d.sw + 4, 6]] }),
  climb: (d) => ({ hands: [[-d.sw - 11, -d.T - 24], [d.sw + 12, -d.T - 28]], feet: [[-11, d.th + d.sh - 13], [10, d.th + d.sh - 4]] }),
  climb2: (d) => ({ hands: [[-d.sw - 12, -d.T - 28], [d.sw + 11, -d.T - 23]], feet: [[-10, d.th + d.sh - 4], [11, d.th + d.sh - 14]] }),
  belay: (d) => ({ hands: [[d.sw + 2, -d.T + 16], [d.sw + 8, -d.T - 4]] }),
  push: (d) => ({ hands: [[d.sw + 14, -d.T - 8], [d.sw + 16, -d.T + 2]], feet: [[-10, d.th + d.sh - 2], [6, d.th + d.sh - 1]], face: 1 }),
  cheer: (d) => ({ hands: [[-d.sw - 12, -d.T - 15], [d.sw + 12, -d.T - 15]], mouth: 'grin' }),
};
const P = (who, x, y, pose = 'stand', o = {}) => { const d = dims(!!who.adult), ps = (POSE[pose] || POSE.stand)(d), def = [[-d.sw - 3, -d.T + d.ua + d.fa - 1.6], [d.sw + 3, -d.T + d.ua + d.fa - 1.6]]; if (ps.hands) ps.hands = ps.hands.map((h, i) => h || def[i]); return person({ ...who, x, y, ...ps, ...o }); };
const otter = (x, y, s = 1, o = {}) => wrap({ x, y, s, flip: o.flip, rot: o.rot }, `<path d="M-12 -2 q-26 8 -42 -6 q16 -1 30 -10Z" fill="#6E4A30"/><ellipse cx="0" cy="-22" rx="16" ry="25" fill="#8A5E3E"/><ellipse cx="0" cy="-17" rx="10" ry="17" fill="#EAD6B4"/><circle cx="0" cy="-51" r="14.5" fill="#8A5E3E"/><circle cx="-11.5" cy="-61.5" r="4.2" fill="#6E4A30"/><circle cx="11.5" cy="-61.5" r="4.2" fill="#6E4A30"/><ellipse cx="0" cy="-46.5" rx="9.5" ry="6.8" fill="#EAD6B4"/><ellipse cx="0" cy="-49.5" rx="3" ry="2.2" fill="${C_INK}"/><circle cx="-6" cy="-54.5" r="2" fill="${C_INK}"/><circle cx="6" cy="-54.5" r="2" fill="${C_INK}"/><circle cx="-5.4" cy="-55.1" r=".6" fill="#fff"/><circle cx="6.6" cy="-55.1" r=".6" fill="#fff"/><path d="M-4 -44.6 q4 3 8 0" fill="none" stroke="${C_INK}" stroke-width="1.3" stroke-linecap="round"/><path d="M-9 -47 l-8 -2 M-9 -45 l-8 1 M9 -47 l8 -2 M9 -45 l8 1" stroke="${C_INK}" stroke-width=".7"/><ellipse cx="-10" cy="-25" rx="3.8" ry="8" fill="#6E4A30" transform="rotate(22 -10 -25)"/><ellipse cx="10" cy="-25" rx="3.8" ry="8" fill="#6E4A30" transform="rotate(-22 10 -25)"/><ellipse cx="-8" cy="1" rx="8" ry="4.2" fill="#6E4A30"/><ellipse cx="8" cy="1" rx="8" ry="4.2" fill="#6E4A30"/>`, shadow(0, 4, 20, 4));
module.exports = { ...S, ent, E, person, P, POSE, dims, ik, otter, BARK, PAL };
