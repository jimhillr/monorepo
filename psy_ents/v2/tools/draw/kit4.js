// Version 2 art kit (second try): ents as small trees, people with real proportions, scenery with depth and light.
const K = require('../../../v1/tools/draw/kit.js');
const f = (n) => Math.round(n * 10) / 10;
function rng(seed) { let a = seed >>> 0; return () => { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
let uid = 0; const nid = (p) => p + (++uid);
const rgb = (h) => { const n = parseInt(h.slice(1), 16); return [n >> 16, (n >> 8) & 255, n & 255]; };
const hex = (c) => '#' + c.map(v => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')).join('');
const shade = (h, k) => hex(rgb(h).map(v => v * k));
const mix = (a, b, t) => { const x = rgb(a), y = rgb(b); return hex(x.map((v, i) => v + (y[i] - v) * t)); };
const INK = '#3B2A1E';
// gradients written inline; returns [fillRef, defs]
const lin = (stops, x1 = 0, y1 = 0, x2 = 1, y2 = 0) => { const i = nid('g'); return [`url(#${i})`, `<defs><linearGradient id="${i}" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">${stops.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a == null ? '' : ` stop-opacity="${a}"`}/>`).join('')}</linearGradient></defs>`]; };
const rad = (stops, cx = 0.5, cy = 0.5, r = 0.5) => { const i = nid('g'); return [`url(#${i})`, `<defs><radialGradient id="${i}" cx="${cx}" cy="${cy}" r="${r}">${stops.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a == null ? '' : ` stop-opacity="${a}"`}/>`).join('')}</radialGradient></defs>`]; };
const DEFS = `<defs>
<filter id="b1"><feGaussianBlur stdDeviation="1"/></filter><filter id="b2"><feGaussianBlur stdDeviation="2.2"/></filter><filter id="b5" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="5"/></filter><filter id="b12" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="12"/></filter><filter id="b30" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="30"/></filter>
<filter id="ink" x="-20%" y="-20%" width="140%" height="140%"><feMorphology in="SourceAlpha" operator="dilate" radius="1" result="d"/><feFlood flood-color="${INK}" flood-opacity=".78"/><feComposite in2="d" operator="in" result="o"/><feMerge><feMergeNode in="o"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<filter id="inkg" x="-20%" y="-20%" width="140%" height="140%"><feMorphology in="SourceAlpha" operator="dilate" radius="1" result="d"/><feFlood flood-color="#1F4A2A" flood-opacity=".6"/><feComposite in2="d" operator="in" result="o"/><feMerge><feMergeNode in="o"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<filter id="wc" x="-20" y="-20" width="1365" height="715" filterUnits="userSpaceOnUse" primitiveUnits="userSpaceOnUse">
<feTurbulence type="fractalNoise" baseFrequency="0.04" numOctaves="2" seed="4" result="n1"/>
<feDisplacementMap in="SourceGraphic" in2="n1" scale="3.2" xChannelSelector="R" yChannelSelector="G" result="wob"/>
<feTurbulence type="fractalNoise" baseFrequency="0.011" numOctaves="4" seed="11" result="n2"/>
<feColorMatrix in="n2" type="matrix" values="0 0 0 0 1  0 0 0 0 0.98  0 0 0 0 0.88  0.55 0 0 0 -0.2" result="blot"/>
<feComposite in="blot" in2="wob" operator="in" result="blot2"/>
<feColorMatrix in="n2" type="matrix" values="0 0 0 0 0.2  0 0 0 0 0.22  0 0 0 0 0.35  0 -0.45 0 0 0.22" result="dk"/>
<feComposite in="dk" in2="wob" operator="in" result="dk2"/>
<feTurbulence type="fractalNoise" baseFrequency="0.75" numOctaves="2" seed="2" result="n3"/>
<feColorMatrix in="n3" type="matrix" values="0 0 0 0 0.3  0 0 0 0 0.22  0 0 0 0 0.12  0 0 0 0.42 -0.15" result="grain"/>
<feComposite in="grain" in2="wob" operator="in" result="grain2"/>
<feMerge><feMergeNode in="wob"/><feMergeNode in="blot2"/><feMergeNode in="dk2"/><feMergeNode in="grain2"/></feMerge>
</filter></defs>`;
const paint = (body, o = {}) => { const [vg, vd] = rad([[0.55, '#2A1E3A', 0], [1, '#2A1E3A', o.vig == null ? 0.3 : o.vig]], 0.5, 0.48, 0.75); return DEFS + `<g filter="url(#wc)"><rect x="-20" y="-20" width="1365" height="715" fill="#FBF6EA"/><g transform="translate(-10 -5) scale(1.0151)">${body}${vd}<rect x="-20" y="-20" width="1365" height="715" fill="${vg}"/></g></g>`; };

// smooth closed or open path through points (Catmull-Rom)
function smooth(p, closed = true) {
  const n = p.length, P = (i) => closed ? p[(i + n) % n] : p[Math.max(0, Math.min(n - 1, i))];
  let d = `M${f(p[0][0])} ${f(p[0][1])}`;
  for (let i = 0; i < (closed ? n : n - 1); i++) { const a = P(i - 1), b = P(i), c = P(i + 1), e = P(i + 2); d += ` C${f(b[0] + (c[0] - a[0]) / 6)} ${f(b[1] + (c[1] - a[1]) / 6)} ${f(c[0] - (e[0] - b[0]) / 6)} ${f(c[1] - (e[1] - b[1]) / 6)} ${f(c[0])} ${f(c[1])}`; }
  return d + (closed ? 'Z' : '');
}
const leafP = (x, y, r, rot, fill, vein = true) => `<g transform="translate(${f(x)} ${f(y)}) rotate(${f(rot)})"><path d="M0 0 Q${f(r)} ${f(-r * 0.8)} 0 ${f(-2.3 * r)} Q${f(-r)} ${f(-r * 0.8)} 0 0Z" fill="${fill}"/>${vein ? `<path d="M0 -1 L0 ${f(-1.9 * r)}" stroke="${shade(fill, 0.7)}" stroke-width="${f(Math.max(0.6, r * 0.13))}" fill="none"/>` : ''}</g>`;
const shadow = (x, y, rx, ry = rx * 0.22, a = 0.22) => `<ellipse cx="${f(x)}" cy="${f(y)}" rx="${f(rx)}" ry="${f(ry)}" fill="#1E2A3A" opacity="${a}" filter="url(#b5)"/>`;

// ---------- foliage ----------
function canopy(cx, cy, rx, ry, pal, seed = 1, o = {}) {
  const [dk, md, lt] = pal, r = rng(seed), m = Math.min(rx, ry), n = o.n || Math.round(9 + rx * ry / 190), pts = [];
  for (let i = 0; i < n; i++) { const a = r() * 6.283, d = Math.sqrt(r()) * 0.7; pts.push([cx + Math.cos(a) * rx * d, cy + Math.sin(a) * ry * d, (0.36 + r() * 0.2) * m]); }
  const rim = Math.round(9 + (rx + ry) / 14);
  for (let i = 0; i < rim; i++) { const a = i / rim * 6.283 + r() * 0.35; pts.push([cx + Math.cos(a) * rx * 0.8, cy + Math.sin(a) * ry * 0.8, (0.26 + r() * 0.1) * m]); }
  let base = '', mid = '', hi = '', fl = '';
  for (const [x, y, q] of pts) {
    base += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(q)}"/>`;
    mid += `<circle cx="${f(x - q * 0.14)}" cy="${f(y - q * 0.17)}" r="${f(q * 0.84)}"/>`;
    if ((x - cx) / rx + (y - cy) / ry < 0.25 && r() < 0.8) hi += `<circle cx="${f(x - q * 0.28)}" cy="${f(y - q * 0.32)}" r="${f(q * 0.46)}"/>`;
  }
  const nl = o.leaves == null ? Math.round(10 + rx * ry / 110) : o.leaves;
  for (let i = 0; i < nl; i++) { const a = r() * 6.283, d = 0.25 + r() * 0.78, x = cx + Math.cos(a) * rx * d, y = cy + Math.sin(a) * ry * d, up = (x - cx) / rx + (y - cy) / ry < 0; fl += leafP(x, y, m * (0.07 + r() * 0.05) + 1.6, (a * 57.3) + 90 + (r() - 0.5) * 80, d > 0.85 ? md : up ? mix(lt, '#FFFFD0', 0.25) : shade(dk, 0.9), false); }
  return `<g fill="${dk}" filter="url(#inkg)">${base}</g><g fill="${md}">${mid}</g><g fill="${lt}" opacity=".8">${hi}</g>${fl}` + (o.extra || '');
}
function trunk(x, y, w, h, c, seed = 1, o = {}) {
  const r = rng(seed), D = shade(c, 0.62), L = mix(c, '#FFF2D0', 0.35), [gf, gd] = lin([[0, L], [0.45, c], [1, D]]);
  const pts = [[-w * 0.36, -h], [w * 0.36, -h], [w * 0.42, -h * 0.5], [w * 0.55, -h * 0.14], [w * 1.25, -2], [w * 0.5, 3], [0, 0], [-w * 0.5, 3], [-w * 1.25, -2], [-w * 0.55, -h * 0.14], [-w * 0.42, -h * 0.5]].map(([a, b]) => [x + a, y + b]);
  let g = gd + `<path d="${smooth(pts)}" fill="${gf}" filter="url(#ink)"/>`;
  for (let i = 0; i < (o.lines || 6); i++) { const bx = x + (r() - 0.5) * w * 0.6, by = y - h * (0.1 + r() * 0.75), len = h * (0.08 + r() * 0.14); g += `<path d="M${f(bx)} ${f(by)} q${f((r() - 0.5) * 5)} ${f(len / 2)} ${f((r() - 0.5) * 3)} ${f(len)}" fill="none" stroke="${D}" stroke-width="${f(1 + r())}" stroke-linecap="round" opacity=".6"/>`; }
  return g;
}
function tree(x, y, s = 1, pal = ['#2F7A3C', '#4EA052', '#8FD06A'], seed = 3, o = {}) {
  const h = (o.h || 150) * s, w = (o.w || 20) * s, r = rng(seed), bc = o.bark || '#8A6244', D = shade(bc, 0.62);
  let g = shadow(x + 14 * s, y + 2, 70 * s, 12 * s, 0.2);
  for (const sg of [-1, 1]) g += `<path d="M${f(x + sg * w * 0.2)} ${f(y - h * 0.72)} Q${f(x + sg * w * 1.6)} ${f(y - h * 0.9)} ${f(x + sg * w * 2.6)} ${f(y - h * 1.12)}" fill="none" stroke="${D}" stroke-width="${f(w * 0.42)}" stroke-linecap="round"/>`;
  g += trunk(x, y, w, h, bc, seed, { lines: 9 });
  const R = (o.r || 78) * s;
  g += canopy(x - R * 0.55, y - h - R * 0.1, R * 0.7, R * 0.6, pal, seed + 1) + canopy(x + R * 0.6, y - h - R * 0.2, R * 0.68, R * 0.58, pal, seed + 2) + canopy(x, y - h - R * 0.62, R * 0.85, R * 0.68, pal, seed + 3);
  if (o.fruit) for (let i = 0; i < 9; i++) g += `<circle cx="${f(x + (r() - 0.5) * R * 2)}" cy="${f(y - h - R * 0.3 + (r() - 0.5) * R * 0.9)}" r="${f(4.5 * s)}" fill="${o.fruit}" filter="url(#ink)"/>`;
  return g;
}
function pineT(x, y, s = 1, c = '#2F7D5B', seed = 1) {
  let g = shadow(x + 8 * s, y + 2, 40 * s, 8 * s, 0.18) + `<rect x="${f(x - 6 * s)}" y="${f(y - 30 * s)}" width="${f(12 * s)}" height="${f(32 * s)}" fill="#7A5236" filter="url(#ink)"/>`;
  for (let i = 0; i < 4; i++) { const yy = y - (24 + i * 34) * s, ww = (58 - i * 11) * s, hh = 60 * s, cc = shade(c, 0.85 + i * 0.07); g += `<path d="M${f(x)} ${f(yy - hh)} L${f(x + ww)} ${f(yy)} Q${f(x + ww * 0.5)} ${f(yy + 8 * s)} ${f(x)} ${f(yy + 2 * s)} Q${f(x - ww * 0.5)} ${f(yy + 8 * s)} ${f(x - ww)} ${f(yy)}Z" fill="${cc}" filter="url(#inkg)"/><path d="M${f(x)} ${f(yy - hh)} L${f(x - ww)} ${f(yy)} Q${f(x - ww * 0.5)} ${f(yy + 6 * s)} ${f(x - ww * 0.15)} ${f(yy + 2 * s)}Z" fill="${mix(cc, '#D9F2B0', 0.3)}" opacity=".7"/>`; }
  return g;
}
const bushB = (x, y, s = 1, pal = ['#2F7A3C', '#4EA052', '#8FD06A'], seed = 5, o = {}) => shadow(x, y + 2, 46 * s, 8 * s, 0.18) + canopy(x, y - 22 * s, 44 * s, 26 * s, pal, seed, o);
function grassTuft(x, y, s = 1, seed = 1, c = '#4E9E4A') { const r = rng(seed); let g = ''; for (let i = 0; i < 7; i++) { const dx = (i - 3) * 3.4 * s, hgt = (12 + r() * 16) * s, lean = (i - 3) * 2.6 * s + (r() - 0.5) * 6; g += `<path d="M${f(x + dx - 1.6 * s)} ${f(y)} Q${f(x + dx + lean * 0.4)} ${f(y - hgt * 0.6)} ${f(x + dx + lean)} ${f(y - hgt)} Q${f(x + dx + lean * 0.5 + 2 * s)} ${f(y - hgt * 0.5)} ${f(x + dx + 1.6 * s)} ${f(y)}Z" fill="${shade(c, 0.8 + r() * 0.45)}"/>`; } return g; }
const flowerF = (x, y, s = 1, c = '#FF7EB6', seed = 1) => { const r = rng(seed), hgt = (14 + r() * 12) * s, lean = (r() - 0.5) * 8; let g = `<path d="M${f(x)} ${f(y)} Q${f(x + lean)} ${f(y - hgt * 0.5)} ${f(x + lean)} ${f(y - hgt)}" stroke="#3F8A45" stroke-width="${f(1.6 * s)}" fill="none"/>` + leafP(x + lean * 0.4, y - hgt * 0.35, 3 * s, 60, '#4E9E4A', false); for (let i = 0; i < 5; i++) { const a = i * 72 * Math.PI / 180; g += `<ellipse cx="${f(x + lean + Math.cos(a) * 3.6 * s)}" cy="${f(y - hgt + Math.sin(a) * 3.6 * s)}" rx="${f(3 * s)}" ry="${f(2.3 * s)}" transform="rotate(${i * 72} ${f(x + lean + Math.cos(a) * 3.6 * s)} ${f(y - hgt + Math.sin(a) * 3.6 * s)})" fill="${c}"/>`; } return g + `<circle cx="${f(x + lean)}" cy="${f(y - hgt)}" r="${f(2.2 * s)}" fill="#FFD23F"/>`; };
const fernF = (x, y, s = 1, seed = 1, c = '#3F9A5A') => { const r = rng(seed); let g = ''; for (let i = 0; i < 5; i++) { const a = (-150 + i * 30 + (r() - 0.5) * 10) * Math.PI / 180, L = (34 + r() * 14) * s, ex = x + Math.cos(a) * L, ey = y + Math.sin(a) * L - 6 * s, mx = x + Math.cos(a) * L * 0.5, my = y + Math.sin(a) * L * 0.75 - 10 * s; g += `<path d="M${f(x)} ${f(y)} Q${f(mx)} ${f(my)} ${f(ex)} ${f(ey)}" stroke="${shade(c, 0.75)}" stroke-width="${f(1.5 * s)}" fill="none"/>`; for (let t = 0.25; t < 1; t += 0.14) { const px = (1 - t) * (1 - t) * x + 2 * (1 - t) * t * mx + t * t * ex, py = (1 - t) * (1 - t) * y + 2 * (1 - t) * t * my + t * t * ey, ang = a * 57.3 + 90; g += leafP(px, py, 3.4 * s * (1.1 - t * 0.6), ang + 70, c, false) + leafP(px, py, 3.4 * s * (1.1 - t * 0.6), ang - 70, shade(c, 1.15), false); } } return g; };
const mushroomM = (x, y, s = 1, c = '#E5483A') => `<g transform="translate(${f(x)} ${f(y)}) scale(${s})" filter="url(#ink)"><path d="M-4 0 Q-5 -9 -3 -14 L3 -14 Q5 -9 4 0Z" fill="#FFF3DC"/><path d="M-13 -13 Q-12 -27 0 -27 Q12 -27 13 -13 Q0 -9 -13 -13Z" fill="${c}"/><circle cx="-5" cy="-20" r="2.2" fill="#fff"/><circle cx="4" cy="-22" r="1.8" fill="#fff"/><circle cx="7" cy="-16" r="1.4" fill="#fff"/></g>`;
const boulder = (x, y, rx = 50, ry = 30, seed = 1, c = '#A8A29A') => { const r = rng(seed), n = 9, pts = []; for (let i = 0; i < n; i++) { const a = Math.PI + i / (n - 1) * Math.PI; pts.push([x + Math.cos(a) * rx * (0.88 + r() * 0.2), y + Math.sin(a) * ry * (0.85 + r() * 0.3)]); } pts.push([x + rx * 0.9, y + 4], [x - rx * 0.9, y + 4]); const [gf, gd] = lin([[0, mix(c, '#fff', 0.45)], [0.5, c], [1, shade(c, 0.62)]], 0.2, 0, 0.8, 1); return shadow(x + 6, y + 4, rx * 1.05, ry * 0.3) + gd + `<path d="${smooth(pts)}" fill="${gf}" filter="url(#ink)"/><path d="M${f(x - rx * 0.3)} ${f(y - ry * 0.4)} q${f(rx * 0.2)} ${f(ry * 0.2)} ${f(rx * 0.1)} ${f(ry * 0.5)} M${f(x + rx * 0.25)} ${f(y - ry * 0.6)} q${f(-rx * 0.1)} ${f(ry * 0.3)} ${f(rx * 0.15)} ${f(ry * 0.5)}" fill="none" stroke="${shade(c, 0.6)}" stroke-width="1.3" stroke-linecap="round" opacity=".6"/><ellipse cx="${f(x - rx * 0.45)}" cy="${f(y - ry * 0.15)}" rx="${f(rx * 0.16)}" ry="${f(ry * 0.12)}" fill="#7DAF58" opacity=".75"/>`; };

// ---------- sky and land ----------
const skyS = (stops = [[0, '#6FC3EE'], [0.55, '#B9E6F7'], [1, '#FDF3D6']]) => { const [gf, gd] = lin(stops, 0, 0, 0, 1); return gd + `<rect x="-20" y="-20" width="1365" height="715" fill="${gf}"/>`; };
const sunS = (x, y, r = 34) => { const [gf, gd] = rad([[0, '#FFF6C0', 0.95], [0.25, '#FFE680', 0.6], [1, '#FFE680', 0]]); let rays = ''; for (let i = 0; i < 12; i++) { const a = i * 30 * Math.PI / 180; rays += `<path d="M${f(x + Math.cos(a) * r * 1.5)} ${f(y + Math.sin(a) * r * 1.5)} L${f(x + Math.cos(a) * r * (i % 2 ? 2.3 : 2.9))} ${f(y + Math.sin(a) * r * (i % 2 ? 2.3 : 2.9))}" stroke="#FFE680" stroke-width="5" stroke-linecap="round" opacity=".55"/>`; } return gd + `<circle cx="${x}" cy="${y}" r="${r * 5}" fill="${gf}"/>${rays}<circle cx="${x}" cy="${y}" r="${r}" fill="#FFD84D"/><circle cx="${x - r * 0.25}" cy="${y - r * 0.25}" r="${r * 0.6}" fill="#FFEB8A" opacity=".8"/>`; };
const cloudC = (x, y, s = 1, seed = 1) => { const r = rng(seed); let a = '', b = ''; for (let i = 0; i < 7; i++) { const dx = (i - 3) * 20 * s + (r() - 0.5) * 8, rr = (18 + r() * 14 - Math.abs(i - 3) * 3) * s; a += `<circle cx="${f(x + dx)}" cy="${f(y - rr * 0.35)}" r="${f(rr)}"/>`; b += `<circle cx="${f(x + dx)}" cy="${f(y + 2 * s)}" r="${f(rr * 0.8)}"/>`; } return `<g filter="url(#b2)"><g fill="#C9DCEB" opacity=".9">${b}</g><g fill="#FFFFFF">${a}</g></g>`; };
function ridge(y, amp, c, seed, o = {}) { const r = rng(seed), pts = [[-30, 700], [-30, y]]; for (let x = -30; x <= 1360; x += o.step || 90) pts.push([x, y - r() * amp]); pts.push([1360, y], [1360, 700]); const d = `M-30 700 L` + pts.slice(1, -1).map(p => `${f(p[0])} ${f(p[1])}`).join(o.sharp ? ' L' : ' L'); const body = o.sharp ? `<path d="${d} L1360 700Z" fill="${c}"/>` : `<path d="${smooth(pts.slice(1, -1), false)} L1360 700 L-30 700Z" fill="${c}"/>`; return o.blur ? `<g filter="url(#${o.blur})">${body}</g>` : body; }
function forestBand(y, c, seed, n = 26, s = 1) { const r = rng(seed); let g = ''; for (let i = 0; i < n; i++) { const x = -20 + i * (1370 / n) + (r() - 0.5) * 30, hh = (40 + r() * 40) * s; g += r() < 0.5 ? `<path d="M${f(x)} ${f(y - hh)} L${f(x + hh * 0.36)} ${f(y + 4)} L${f(x - hh * 0.36)} ${f(y + 4)}Z" fill="${shade(c, 0.9 + r() * 0.2)}"/>` : `<ellipse cx="${f(x)}" cy="${f(y - hh * 0.5)}" rx="${f(hh * 0.42)}" ry="${f(hh * 0.55)}" fill="${shade(c, 0.9 + r() * 0.25)}"/>`; } return `<g filter="url(#b1)">${g}</g>`; }
function meadow(y, o = {}) {
  const c = o.c || '#7CC65A', seed = o.seed || 3, r = rng(seed), [gf, gd] = lin([[0, mix(c, '#E8F5A8', 0.35)], [0.35, c], [1, shade(c, 0.72)]], 0, 0, 0, 1);
  const pts = []; for (let x = -30; x <= 1360; x += 110) pts.push([x, y + (r() - 0.5) * 14]);
  let g = gd + `<path d="${smooth(pts, false)} L1360 710 L-30 710Z" fill="${gf}"/>`;
  // soft light and dark patches
  for (let i = 0; i < 7; i++) g += `<ellipse cx="${f(r() * 1325)}" cy="${f(y + 30 + r() * (675 - y - 30))}" rx="${f(80 + r() * 120)}" ry="${f(10 + r() * 16)}" fill="${i % 2 ? '#F4F7A8' : '#2F6B3A'}" opacity=".16" filter="url(#b12)"/>`;
  const rows = o.rows || 5;
  for (let j = 0; j < rows; j++) { const yy = y + 6 + (675 - y) * (j / rows) * 0.95, sc = 0.55 + j * 0.2, cnt = Math.round((o.dens || 26) / (0.7 + j * 0.25)); for (let i = 0; i < cnt; i++) { const x = r() * 1345 - 10, k = r(); g += grassTuft(x, yy + r() * 26, sc * (0.7 + r() * 0.6), Math.floor(r() * 1e6), mix(c, '#2F7A3C', 0.25 + j * 0.08)); if (k < (o.flowers == null ? 0.16 : o.flowers)) g += flowerF(x + 12, yy + r() * 26, sc * 0.9, ['#FF7EB6', '#FFD23F', '#FFFFFF', '#B78CFF', '#FF9F5A'][Math.floor(r() * 5)], Math.floor(r() * 1e6)); } }
  return g;
}
const sunbeams = (x, y, n = 5, len = 520, a0 = 25, c = '#FFF6C8') => { let g = ''; for (let i = 0; i < n; i++) { const a = (a0 + i * 11) * Math.PI / 180, w = 0.055; g += `<path d="M${x} ${y} L${f(x + Math.cos(a - w) * len)} ${f(y + Math.sin(a - w) * len)} L${f(x + Math.cos(a + w) * len)} ${f(y + Math.sin(a + w) * len)}Z" fill="${c}" opacity="${i % 2 ? 0.1 : 0.16}"/>`; } return `<g filter="url(#b5)">${g}</g>`; };
const frame = (seed = 7, pal = ['#1F5A33', '#2F7A3C', '#4EA052']) => { const r = rng(seed); let g = ''; for (const [x0, y0, dir] of [[-10, 690, 1], [1335, 690, -1]]) for (let i = 0; i < 9; i++) { const a = (-90 + dir * (8 + i * 9) + (r() - 0.5) * 10) * Math.PI / 180, L = 90 + r() * 80, ex = x0 + Math.cos(a) * L, ey = y0 + Math.sin(a) * L; g += `<path d="M${x0} ${y0} Q${f(x0 + Math.cos(a) * L * 0.5 + dir * 12)} ${f(y0 + Math.sin(a) * L * 0.5)} ${f(ex)} ${f(ey)}" stroke="${pal[0]}" stroke-width="3" fill="none"/>`; for (let t = 0.3; t <= 1; t += 0.18) g += leafP(x0 + (ex - x0) * t, y0 + (ey - y0) * t, 9 + r() * 5, a * 57.3 + 90 + (r() < 0.5 ? 60 : -60), pal[Math.floor(r() * 3)]); } return `<g filter="url(#b1)" opacity=".95">${g}</g>`; };

// ---------- a rock wall ----------
function crag(x0, o = {}) {
  const r = rng(o.seed || 7), top = -30, bot = o.bot || 590, c = o.c || '#CDB79C', D = shade(c, 0.66), L = mix(c, '#FFF4DE', 0.5);
  const edge = []; for (let y = top; y <= bot; y += 46) edge.push([x0 + (r() - 0.5) * 44 + (y > bot - 100 ? -(y - (bot - 100)) * 0.5 : 0), y]);
  const [gf, gd] = lin([[0, L], [0.12, c], [0.75, shade(c, 0.9)], [1, shade(c, 0.78)]]);
  let g = gd + `<path d="M1360 ${top} L${edge.map(p => `${f(p[0])} ${f(p[1])}`).join(' L')} L1360 ${bot + 30}Z" fill="${gf}" filter="url(#ink)"/>`;
  // big soft shadow planes
  for (let i = 0; i < 5; i++) { const x = x0 + 60 + r() * (1325 - x0 - 80), y = 40 + r() * (bot - 120); g += `<path d="M${f(x)} ${f(y)} l${f(60 + r() * 90)} ${f(20 + r() * 30)} l${f(-20 - r() * 40)} ${f(70 + r() * 80)} l${f(-70 - r() * 60)} ${f(-30 - r() * 30)}Z" fill="${i % 2 ? D : L}" opacity="${i % 2 ? 0.2 : 0.3}" filter="url(#b5)"/>`; }
  // strata and cracks
  for (let i = 0; i < 7; i++) { const y = 30 + i * (bot - 60) / 7 + r() * 30; let d = `M${f(x0 + 10 + r() * 30)} ${f(y)}`; for (let x = x0 + 70; x < 1340; x += 70) d += ` L${f(x)} ${f(y + (r() - 0.5) * 26)}`; g += `<path d="${d}" fill="none" stroke="${D}" stroke-width="${f(1.2 + r() * 1.4)}" stroke-linejoin="round" opacity=".45"/>`; }
  for (let i = 0; i < 9; i++) { const x = x0 + 40 + r() * (1300 - x0), y = 20 + r() * (bot - 80); let d = `M${f(x)} ${f(y)}`; let cx = x, cy = y; for (let k = 0; k < 4; k++) { cx += (r() - 0.5) * 16; cy += 12 + r() * 16; d += ` L${f(cx)} ${f(cy)}`; } g += `<path d="${d}" fill="none" stroke="${D}" stroke-width="${f(1.4 + r() * 1.2)}" stroke-linecap="round" stroke-linejoin="round" opacity=".7"/>`; }
  // ledges and holds
  const holds = o.holds || []; for (let i = 0; i < 16; i++) holds.push([x0 + 40 + r() * (1290 - x0), 30 + r() * (bot - 90), 10 + r() * 16]);
  for (const [x, y, w] of holds) g += `<path d="M${f(x - w)} ${f(y)} q${f(w)} ${f(-w * 0.5)} ${f(2 * w)} 0 q${f(-w)} ${f(w * 0.35)} ${f(-2 * w)} 0Z" fill="${L}"/><path d="M${f(x - w)} ${f(y + 1)} q${f(w)} ${f(w * 0.5)} ${f(2 * w)} 0" fill="none" stroke="${D}" stroke-width="2" stroke-linecap="round" opacity=".75"/>`;
  // little plants and lichen
  for (let i = 0; i < 6; i++) { const x = x0 + 30 + r() * (1280 - x0), y = 60 + r() * (bot - 140); g += r() < 0.5 ? grassTuft(x, y, 0.55, Math.floor(r() * 1e5), '#5E9E4A') : `<ellipse cx="${f(x)}" cy="${f(y)}" rx="${f(8 + r() * 8)}" ry="${f(4 + r() * 4)}" fill="${r() < 0.5 ? '#C9C56A' : '#9DB97A'}" opacity=".55"/>`; }
  return g;
}
module.exports = { ...K, f, rng, nid, shade, mix, INK, lin, rad, DEFS, paint, smooth, leafP, shadow, canopy, trunk, tree, pineT, bushB, grassTuft, flowerF, fernF, mushroomM, boulder, skyS, sunS, cloudC, ridge, forestBand, meadow, sunbeams, frame, crag };
