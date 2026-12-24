// Shared scene helpers for the version 2 books.
const K = require('./fig4.js');
const { f, rng, nid, lin, rad, shade, skyS, sunS, cloudC, ridge, forestBand, meadow, tree, pineT, P, E } = K;
const PSY = K.PSY, SCI = K.SCI;
let cid = 0;
// round zoom: orange ring = real close-up, purple dashed ring = a pretend power view
const zoom = (x, y, r, inner, o = {}) => { const id = 'zc' + (++cid), c = o.psy ? PSY : SCI; return `<circle cx="${x}" cy="${y}" r="${r + 7}" fill="${c}" opacity=".28"/><defs><clipPath id="${id}"><circle cx="${x}" cy="${y}" r="${r}"/></clipPath></defs><g clip-path="url(#${id})"><rect x="${x - r}" y="${y - r}" width="${2 * r}" height="${2 * r}" fill="${o.bg || '#FFF8E7'}"/><g transform="translate(${x} ${y})">${inner}</g></g><circle cx="${x}" cy="${y}" r="${r}" fill="none" stroke="${c}" stroke-width="6" ${o.psy ? 'stroke-dasharray="14 8" stroke-linecap="round"' : ''}/>` + (o.psy ? K.sp(x + r * 0.8, y - r * 0.8, 0.9, PSY) + K.sp(x - r * 0.9, y + r * 0.6, 0.7, '#D9C2FF') : '') + (o.from ? `<path d="M${o.from[0]} ${o.from[1]} L${f(x + (o.from[0] - x) * r / Math.hypot(o.from[0] - x, o.from[1] - y))} ${f(y + (o.from[1] - y) * r / Math.hypot(o.from[0] - x, o.from[1] - y))}" stroke="${c}" stroke-width="3" stroke-dasharray="3 7" stroke-linecap="round"/>` : ''); };
const see = (x, y, r, inner, o = {}) => zoom(x, y, r, inner, { psy: true, ...o });
const win = (x, y, w, h, inner) => { const id = 'zc' + (++cid); return `<rect x="${x - w / 2 - 8}" y="${y - h / 2 - 8}" width="${w + 16}" height="${h + 16}" rx="${h * 0.2}" fill="${PSY}" opacity=".3"/><defs><clipPath id="${id}"><rect x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" rx="${h * 0.16}"/></clipPath></defs><g clip-path="url(#${id})"><rect x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" fill="#FFF8E7"/><g transform="translate(${x} ${y})">${inner}</g></g><rect x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" rx="${h * 0.16}" fill="none" stroke="${PSY}" stroke-width="6" stroke-dasharray="14 8" stroke-linecap="round"/><g transform="translate(${x + w / 2 - 4} ${y - h / 2 + 4})"><circle r="15" fill="#fff" stroke="${PSY}" stroke-width="4"/><path d="M0 -8 L0 0 L6 4" fill="none" stroke="${PSY}" stroke-width="3" stroke-linecap="round"/></g>`; };
// plain picture card for a real-science diagram
const card = (x, y, w, h, inner, bg = '#FFF8E7') => { const id = 'zc' + (++cid); return `<defs><clipPath id="${id}"><rect x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" rx="18"/></clipPath></defs><g clip-path="url(#${id})"><rect x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" fill="${bg}"/><g transform="translate(${x} ${y})">${inner}</g></g><rect x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" rx="18" fill="none" stroke="${SCI}" stroke-width="5"/>`; };
const link = (x1, y1, x2, y2) => `<path d="M${x1} ${y1} Q${(x1 + x2) / 2} ${Math.min(y1, y2) - 70} ${x2} ${y2}" fill="none" stroke="${PSY}" stroke-width="5" stroke-dasharray="2 12" stroke-linecap="round" opacity=".85"/>` + K.sp((x1 + x2) / 2, Math.min(y1, y2) - 42, 0.8, PSY);
const talk = (x1, y1, x2, y2, n = 5) => K.waves(x1, y1, x2, y2, n);
const pondW = (y, o = {}) => { const x0 = o.x0 == null ? -20 : o.x0, x1 = o.x1 == null ? 1345 : o.x1, bot = o.bot || 700, [gf, gd] = lin([[0, o.c || '#7CCBEA'], [1, o.c2 || '#3D8FC4']], 0, 0, 0, 1), r = rng(o.seed || 3); let g = gd + `<path d="M${x0} ${y} Q${(x0 + x1) / 2} ${y - 6} ${x1} ${y} L${x1} ${bot} L${x0} ${bot}Z" fill="${gf}"/>`; for (let i = 0; i < (o.n || 16); i++) { const x = x0 + 30 + r() * (x1 - x0 - 80), yy = y + 10 + r() * Math.min(bot - y - 16, 110), w = 16 + r() * 30; g += `<path d="M${f(x)} ${f(yy)} q${f(w / 2)} -5 ${f(w)} 0" stroke="#fff" stroke-width="2.4" fill="none" opacity="${f(0.35 + r() * 0.4)}" stroke-linecap="round"/>`; } return g; };
const starsS = (seed = 5, n = 90, ymax = 430) => { const r = rng(seed); let g = ''; for (let i = 0; i < n; i++) { const x = r() * 1325, y = r() * ymax, s = 0.8 + r() * 2; g += r() < 0.15 ? K.sp(f(x), f(y), f(0.3 + r() * 0.4), '#FFF6C9') : `<circle cx="${f(x)}" cy="${f(y)}" r="${f(s)}" fill="#FFF6C9" opacity="${f(0.5 + r() * 0.5)}"/>`; } return g; };
const MODES = {
  day: { sky: undefined, far: '#A9C6DE', mid: '#8FB9B0', forest: '#5E9E7E', near: '#7DBE6A', grass: undefined },
  dusk: { sky: [[0, '#5B6FB8'], [0.5, '#F2A0A0'], [1, '#FFD9A0']], far: '#8E8AB8', mid: '#7E8FA8', forest: '#4E7E72', near: '#6AA862' },
  night: { sky: [[0, '#141B3E'], [0.6, '#2A3A72'], [1, '#4A5C96']], far: '#2E3C6A', mid: '#27425E', forest: '#1F3F4A', near: '#2E5E4E', grass: '#2F6A4E', dim: 0.0 },
  storm: { sky: [[0, '#5E6A84'], [0.6, '#9AA6B8'], [1, '#D6DCE2']], far: '#8794A8', mid: '#7E9A9A', forest: '#4E8272', near: '#6AA862' },
  snow: { sky: [[0, '#8FC6EC'], [0.6, '#D6ECF8'], [1, '#FFF6E6']], far: '#C6D6E8', mid: '#DCE8F2', forest: '#7EA6A0', near: '#F2F7FB', grass: '#F4F8FC' },
  fall: { sky: [[0, '#7FC0E8'], [0.6, '#CFE8F2'], [1, '#FFE9C0']], far: '#B6B8CE', mid: '#C2A878', forest: '#B8763E', near: '#A8B45A' },
};
// a general outdoor backdrop: sky, hills, tree line and a meadow whose top edge is at y
function land(o = {}) {
  const m = { ...MODES[o.mode || 'day'], ...o }, y = o.y || 572, s = o.seed || 1;
  let g = skyS(m.sky);
  if (o.mode === 'night') g += starsS(s + 4, o.stars || 110, y - 140); else if (o.sun !== false && o.mode !== 'storm') g += sunS(...(o.sun || [690, 84, 26]));
  if (o.mode !== 'night' && o.clouds !== false) g += cloudC(520 + (s * 37) % 200, 150, 0.9, s + 1) + cloudC(900 + (s * 53) % 250, 110, 0.7, s + 8);
  if (o.hills !== false) g += ridge(y - 102, 120, m.far, s + 3, { step: 140, blur: 'b2' }) + ridge(y - 67, 70, m.mid, s + 7, { step: 110, blur: 'b1' }) + forestBand(y - 52, m.forest, s + 2, 30, 0.9) + ridge(y - 32, 26, m.near, s + 11, { step: 120 });
  g += (o.behind || '');
  if (o.ground !== false) g += meadow(y, { seed: s + 4, ...(m.grass ? { c: m.grass } : {}), ...(o.mode === 'snow' || o.mode === 'night' ? { flowers: 0 } : {}), ...(o.meadow || {}) });
  return g;
}
const sand = (d, c = '#EAD3A0') => { const [gf, gd] = lin([[0, c], [1, shade(c, 0.86)]], 0, 0, 0, 1); return gd + `<path d="${d}" fill="${gf}"/>`; };
const house = (x, y, s = 1, o = {}) => `<g transform="translate(${x} ${y}) scale(${s})" filter="url(#ink)"><rect x="-150" y="-170" width="300" height="170" fill="${o.wall || '#F2E2C4'}"/><path d="M-176 -166 L0 -290 L176 -166Z" fill="${o.roof || '#B5553A'}"/><rect x="-28" y="-92" width="56" height="92" rx="4" fill="${o.door || '#3F7FB8'}"/><circle cx="16" cy="-46" r="4" fill="#FFD23F"/>${[-98, 98].map(wx => `<rect x="${wx - 30}" y="-128" width="60" height="56" fill="${o.lit ? '#FFE9A0' : '#BFE3F2'}" stroke="#fff" stroke-width="6"/><path d="M${wx} -128 L${wx} -72 M${wx - 30} -100 L${wx + 30} -100" stroke="#fff" stroke-width="4"/>`).join('')}<rect x="76" y="-262" width="30" height="62" fill="#9A6A56"/><circle cx="0" cy="-212" r="16" fill="${o.lit ? '#FFE9A0' : '#BFE3F2'}" stroke="#fff" stroke-width="5"/></g>`;
const table = (x, y, w = 160, h = 56, c = '#C99A62') => `<g filter="url(#ink)"><rect x="${x - w / 2}" y="${y - h}" width="${w}" height="10" rx="3" fill="${c}"/><rect x="${x - w / 2 + 8}" y="${y - h + 10}" width="8" height="${h - 10}" fill="${shade(c, 0.8)}"/><rect x="${x + w / 2 - 16}" y="${y - h + 10}" width="8" height="${h - 10}" fill="${shade(c, 0.8)}"/></g>`;
const label = (x, y, t, size = 18, c = '#3A2A22') => `<text x="${x}" y="${y}" font-family="Fredoka, Arial Rounded MT Bold, Arial" font-weight="700" font-size="${size}" fill="${c}" text-anchor="middle">${t}</text>`;
const wob = (x, y, n = 3, h = 30, c = '#fff', w = 3) => Array.from({ length: n }, (_, i) => `<path d="M${x + i * 12} ${y} q-7 ${-h / 4} 0 ${-h / 2} q7 ${-h / 4} 0 ${-h}" stroke="${c}" stroke-width="${w}" fill="none" stroke-linecap="round" opacity=".85"/>`).join('');
// cover helper: right page of a scene plus the book's ents in front
const coverOf = (scene, ents, dx = -650) => `<g transform="translate(${dx} 0)">${scene}</g>` + ents;
module.exports = { ...K, zoom, see, win, card, link, talk, pondW, starsS, land, sand, house, table, label, wob, coverOf, MODES };
