// Book 11: The Psy-Ents Go Scuba Diving!
const K = require('./kit.js');
const { sky, E, P, UP, cloud, sun, arrow, lines, mark, sp, sparks, rings, waves, bubble, fish, water, C, SW, PSY } = K;
const LIN = { skin: '#F2C29B', hair: '#2A1A12', style: 'pony', shirt: '#E0362C', sleeve: '#E0362C', pants: '#E0362C', shoe: '#E0362C', fin: '#FFD23F', s: 1 };
const GUS = { skin: '#8D5A3B', hair: '#2A1A12', style: 'curly', shirt: '#FF8A3D', sleeve: '#FF8A3D', pants: '#FF8A3D', shoe: '#FF8A3D', fin: '#5DB85B', s: 1 };
const ANA = { adult: true, skin: '#D9A06B', hair: '#3A2418', style: 'long', shirt: '#3B6FD6', sleeve: '#3B6FD6', pants: '#3B6FD6', shoe: '#3B6FD6', fin: '#FF8A3D', s: 1 };
// a diver: person plus tank, mask, mouthpiece and fins
const diver = (who, x, y, o = {}) => {
  const s = o.s || 1.5, A = who.adult, hy = A ? -62 : -51, feet = o.feet || (A ? [[-14, 44], [14, 46]] : [[-15, 30], [14, 32]]);
  return `<g transform="translate(${x} ${y}) rotate(${o.rot || 0}) scale(${s})">`
    + `<rect x="9" y="${A ? -52 : -42}" width="17" height="${A ? 52 : 42}" rx="8" fill="#FFD23F" stroke="#C9A21F" stroke-width="2"/><rect x="14" y="${A ? -58 : -48}" width="7" height="8" fill="#8C8C96"/>`
    + feet.map(([fx, fy]) => `<path d="M${fx - 7} ${fy} L${fx + 7} ${fy} L${fx + 14} ${fy + 26} L${fx - 14} ${fy + 26}Z" fill="${who.fin}"/>`).join('')
    + P(who, 0, 0, o.pose || 'star', { feet, ...(o.p || {}) }) + (o.vest ? `<rect x="-14" y="${A ? -40 : -28}" width="28" height="24" rx="7" fill="${o.vest}" opacity=".95"/>` : '')
    + `<rect x="-15" y="${hy - 10}" width="30" height="15" rx="6" fill="#BFE8F7" opacity=".5" stroke="#3C3C4A" stroke-width="3"/>`
    + `<circle cx="0" cy="${hy + 10}" r="5.5" fill="#3C3C4A"/><path d="M5 ${hy + 10} q14 6 12 22" stroke="#3C3C4A" stroke-width="3" fill="none"/>` + `</g>`;
};
const bub = (x, y, r) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#fff" opacity=".3" stroke="#fff" stroke-width="${Math.max(2, r * 0.12)}"/><path d="M${x - r * 0.5} ${y - r * 0.3} q${r * 0.15} ${-r * 0.3} ${r * 0.4} ${-r * 0.4}" fill="none" stroke="#fff" stroke-width="${Math.max(2, r * 0.1)}" stroke-linecap="round"/>`;
const bubs = (x, y, n = 4) => Array.from({ length: n }, (_, i) => bub(x + (i % 2 ? 9 : -7), y - i * 26, 5 + i * 1.6)).join('');
const weed = (x, y, h = 120, lean = 0, c = '#3FA858') => `<path d="M${x} ${y} q${-14 + lean * 0.3} ${-h * 0.25} ${lean * 0.4} ${-h * 0.5} t${lean * 0.6} ${-h * 0.5}" fill="none" stroke="${c}" stroke-width="11" stroke-linecap="round"/>`;
const coralA = (x, y, s = 1, c = '#FF7FA8') => `<g transform="translate(${x} ${y}) scale(${s})" fill="none" stroke="${c}" stroke-width="13" stroke-linecap="round"><path d="M0 0 L0 -60 M0 -30 L-26 -62 M0 -40 L28 -74 M-26 -62 L-34 -86 M28 -74 L40 -92 M0 -60 L4 -92"/></g>`;
const coralB = (x, y, s = 1, c = '#FFC531') => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-46 0 A46 42 0 0 1 46 0Z" fill="${c}"/><path d="M-30 -8 q10 -14 20 0 t20 0 t20 0 M-20 -24 q10 -12 20 0 t20 0" fill="none" stroke="#E09A1E" stroke-width="4" stroke-linecap="round"/></g>`;
const coralC = (x, y, s = 1, c = '#2FBF9B') => `<g transform="translate(${x} ${y}) scale(${s})" fill="${c}"><rect x="-26" y="-50" width="16" height="52" rx="8"/><rect x="-6" y="-72" width="16" height="74" rx="8"/><rect x="14" y="-40" width="16" height="42" rx="8"/></g>`;
const rockS = (x, y, w = 120, h = 70, c = '#8E8FA3') => `<path d="M${x - w / 2} ${y} Q${x - w / 2} ${y - h} ${x - w * 0.1} ${y - h} Q${x + w / 2} ${y - h * 1.05} ${x + w / 2} ${y}Z" fill="${c}"/><ellipse cx="${x - w * 0.15}" cy="${y - h * 0.6}" rx="${w * 0.14}" ry="${h * 0.12}" fill="#fff" opacity=".18"/>`;
const reef = (x0 = 700, y = 640) => rockS(x0 + 90, y + 20, 220, 90) + rockS(x0 + 470, y + 24, 300, 100) + coralB(x0 + 60, y - 50, 1.1) + coralA(x0 + 170, y - 40, 1.1) + coralC(x0 + 330, y - 20, 1.1) + coralA(x0 + 440, y - 60, 0.9, '#FF9F3D') + coralB(x0 + 540, y - 66, 0.9, '#FF7FA8') + weed(x0 + 250, y + 10, 90, 10);
const sea = (o = {}) => sky(o.top || '#4FC3E8', o.bot || '#0F5FA6')
  + [[300, 190], [640, 150], [1000, 210]].map(([x, w]) => `<path d="M${x} 0 L${x + w} 0 L${x + w - 150} 675 L${x - 260} 675Z" fill="#fff" opacity=".07"/>`).join('')
  + `<path d="M-10 ${o.floor || 640} Q300 ${(o.floor || 640) - 26} 660 ${(o.floor || 640) - 6} T1340 ${(o.floor || 640) - 18} L1340 700 L-10 700Z" fill="#E6D3A3"/>` + weed(30, 650, 130, 8) + weed(60, 650, 90, 4, '#58B86A') + weed(1290, 650, 120, -8) + (o.noFish ? '' : fish(620, 330, 0.7, '#FFD23F') + fish(1250, 120, 0.6, '#FF9F3D', true));
// Mr Rowan's safe-bubble with the crew
const sub = (o = {}, x = 250, y = 470, r = 150) => bubble(x, y, r) + E('rowan', x - 84, y + 112, 0.95, o.rowan || {}) + (o.no === 'reed' ? '' : E('reed', x - 14, y + 122, 0.95, o.reed || {})) + (o.no === 'kelp' ? '' : E('kelp', x + 52, y + 122, 1.05, o.kelp || {})) + (o.no === 'pip' ? '' : E('pip', x + 108, y + 110, 1, o.pip || {}));
const zoom = (x, y, r, inner, bg, id = 'zq') => `<defs><clipPath id="${id}"><circle cx="${x}" cy="${y}" r="${r}"/></clipPath></defs><circle cx="${x}" cy="${y}" r="${r + 10}" fill="${PSY}" opacity=".35"/><g clip-path="url(#${id})"><rect x="${x - r}" y="${y - r}" width="${2 * r}" height="${2 * r}" fill="${bg}"/>${inner}</g><circle cx="${x}" cy="${y}" r="${r}" fill="none" stroke="${PSY}" stroke-width="7" stroke-dasharray="16 10" stroke-linecap="round"/>` + sp(x + r * 0.8, y - r * 0.8, 1.2) + sp(x - r * 0.9, y + r * 0.6, 1, '#D9C2FF');
const dolphin = (x, y, s = 1, flip) => `<g transform="translate(${x} ${y}) scale(${flip ? -s : s} ${s})"><path d="M-90 10 Q-40 -44 40 -24 Q70 -18 96 0 Q70 6 56 8 Q10 36 -60 22 L-96 40 L-84 14 L-104 -6Z" fill="#7C9CC4"/><path d="M-14 -34 q10 -30 34 -30 q-10 18 -4 34Z" fill="#7C9CC4"/><path d="M-30 20 Q10 30 56 8 Q10 36 -60 22Z" fill="#DCE8F5"/><circle cx="52" cy="-8" r="4.5" fill="${C.ink}"/><path d="M70 2 q10 2 18 -1" fill="none" stroke="${C.ink}" stroke-width="2.5" stroke-linecap="round"/></g>`;
const octo = (x, y, s = 1, c = '#E0564A', spots) => `<g transform="translate(${x} ${y}) scale(${s})">${[-36, -22, -8, 8, 22, 36].map((dx, i) => `<path d="M${dx * 0.6} 6 q${dx * 0.5} 22 ${dx} 30 q${dx * 0.2} 8 ${dx * 0.5 + (i % 2 ? 8 : -8)} 12" fill="none" stroke="${c}" stroke-width="11" stroke-linecap="round"/>`).join('')}<ellipse cy="-16" rx="36" ry="32" fill="${c}"/>${spots ? `<ellipse cx="-12" cy="-34" rx="9" ry="6" fill="#fff" opacity=".18"/><circle cx="16" cy="-4" r="5" fill="#000" opacity=".1"/><circle cx="-20" cy="-2" r="4" fill="#000" opacity=".1"/>` : ''}<circle cx="-12" cy="-16" r="8" fill="#fff"/><circle cx="12" cy="-16" r="8" fill="#fff"/><circle cx="-11" cy="-15" r="4" fill="${C.ink}"/><circle cx="13" cy="-15" r="4" fill="${C.ink}"/><path d="M-8 2 q8 7 16 0" fill="none" stroke="${C.ink}" stroke-width="2.6" stroke-linecap="round"/></g>`;
const clown = (x, y, s = 1, flip) => `<g transform="translate(${x} ${y}) scale(${flip ? -s : s} ${s})"><path d="M-34 0 l-20 -16 l0 32Z" fill="#FF8A1F"/><ellipse rx="38" ry="22" fill="#FF8A1F"/><path d="M-14 -20 q-6 20 0 40 l10 0 q-6 -20 0 -40Z M12 -18 q-5 18 0 36 l9 -2 q-4 -16 0 -32Z" fill="#fff"/><circle cx="26" cy="-5" r="4.5" fill="${C.ink}"/><path d="M26 6 q6 4 10 -1" fill="none" stroke="${C.ink}" stroke-width="2.4" stroke-linecap="round"/></g>`;
const anemone = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})">${Array.from({ length: 11 }, (_, i) => { const a = (-160 + i * 14) * Math.PI / 180; return `<path d="M${Math.cos(a) * 20} -10 Q${Math.cos(a) * 60} ${-40 + Math.sin(a) * 30} ${Math.cos(a) * 74 + (i % 2 ? 8 : -8)} ${-30 + Math.sin(a) * 90}" fill="none" stroke="${i % 2 ? '#FF7FA8' : '#FFA3C2'}" stroke-width="13" stroke-linecap="round"/>`; }).join('')}<path d="M-50 20 Q-50 -20 0 -20 Q50 -20 50 20Z" fill="#E86A97"/></g>`;
const boatTop = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-130 -30 L130 -30 L104 22 L-104 22Z" fill="#fff"/><path d="M-130 -30 L130 -30 L124 -16 L-124 -16Z" fill="#E0362C"/><rect x="-50" y="-74" width="76" height="44" rx="6" fill="#FFF8E7"/><rect x="-38" y="-64" width="22" height="18" rx="3" fill="#BFE8F7"/><rect x="-8" y="-64" width="22" height="18" rx="3" fill="#BFE8F7"/><line x1="60" y1="-30" x2="60" y2="-100" stroke="#8A5A36" stroke-width="5"/><path d="M60 -100 l34 12 l-34 12Z" fill="#E0362C"/></g>`;
const bag = (x, y, s = 1) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-16 -18 q-6 26 4 40 q14 8 26 -2 q6 -20 -2 -38 q-6 8 -12 0 q-8 8 -16 0Z" fill="#fff" opacity=".8" stroke="#C9D8E4" stroke-width="2"/><path d="M-12 -18 q-2 -14 6 -14 M12 -18 q2 -14 -6 -14" fill="none" stroke="#C9D8E4" stroke-width="3"/></g>`;
const press = (x, y, r, n = 8, c = '#BFE8F7') => Array.from({ length: n }, (_, i) => { const a = i * 2 * Math.PI / n + 0.39; return arrow(x + Math.cos(a) * (r + 70), y + Math.sin(a) * (r + 70), x + Math.cos(a) * r, y + Math.sin(a) * r, c, 11); }).join('');

exports.cover = () => `<g>${sea({ noFish: true })}</g>` + reef(120, 640) + fish(120, 330, 0.8, '#FFD23F') + clown(560, 300, 0.7, true)
  + diver(LIN, 440, 440, { s: 1.8, rot: 18, p: { mouth: 'smile' } }) + bubs(500, 330, 4)
  + bubble(170, 500, 112) + E('reed', 120, 590, 0.75) + E('kelp', 178, 594, 0.9, { mouth: 'grin', armR: [36, -52] }) + E('pip', 232, 588, 0.8);
exports.spreads = [
  // 1 the day begins
  () => sky('#8FD3F4', '#DFF3FB') + sun(1230, 90, 34) + cloud(760, 90, 1) + `<rect x="-10" y="290" width="1345" height="410" fill="#4FC3E8"/><rect x="-10" y="440" width="1345" height="260" fill="#1E7FC2" opacity=".55"/>` + [0, 1, 2, 3, 4, 5, 6, 7].map(i => `<path d="M${40 + i * 170} 304 q18 -10 36 0 t36 0" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" opacity=".8"/>`).join('')
    + boatTop(1010, 290, 1) + P(ANA, 1090, 232, 'wave', { s: 0.9 }) + `<ellipse cx="820" cy="300" rx="50" ry="10" fill="none" stroke="#fff" stroke-width="5"/><ellipse cx="820" cy="300" rx="80" ry="16" fill="none" stroke="#fff" stroke-width="4" opacity=".6"/>`
    + diver(LIN, 830, 440, { s: 1.4, rot: 12, p: { mouth: 'smile' } }) + diver(GUS, 1180, 500, { s: 1.4, rot: -14 }) + bubs(850, 360, 3) + bubs(1200, 410, 3) + fish(1000, 600, 0.7, '#FFD23F')
    + sub({ reed: { look: [3, 0] }, kelp: { mouth: 'grin', look: [3, 0], armR: [36, -52] }, pip: { look: [3, 0] } }, 260, 480, 150),
  // 2 oxygen
  () => sea() + `<rect x="930" y="150" width="170" height="420" rx="70" fill="#FFD23F" stroke="#C9A21F" stroke-width="6"/><rect x="990" y="110" width="50" height="46" rx="8" fill="#8C8C96"/><rect x="958" y="196" width="114" height="340" rx="50" fill="#FFF8E7"/>`
    + [[985, 240, 1], [1040, 270, 0], [1000, 310, 0], [1046, 350, 1], [990, 390, 0], [1040, 430, 0], [996, 470, 1], [1044, 500, 0], [1012, 220, 0]].map(([x, y, o2]) => `<circle cx="${x}" cy="${y}" r="${o2 ? 19 : 14}" fill="${o2 ? '#E0564A' : '#9CCFE5'}"/>` + (o2 ? mark(x, y + 9, 'O', 24, '#fff') : '')).join('')
    + `<circle cx="1200" cy="250" r="60" fill="#FFF8E7"/><circle cx="1200" cy="240" r="26" fill="#E0564A"/>` + mark(1200, 252, 'O', 32, '#fff') + mark(1200, 296, 'oxygen', 22, '#E4572E')
    + diver(GUS, 780, 470, { s: 1.5, rot: 6 }) + bubs(800, 370, 4) + diver(LIN, 1230, 500, { s: 1.3, rot: -8 })
    + sub({ kelp: { mouth: 'o', look: [3, -1] }, rowan: { look: [2, 0] }, reed: { look: [3, -1] }, pip: { look: [3, -1] } }),
  // 3 pressure
  () => sea({ top: '#2E9FD8', bot: '#0A3F7A' }) + press(1000, 380, 150) + diver(GUS, 1000, 420, { s: 2.3, p: { eyes: 'wide', mouth: 'o', hands: [[-22, -56], [22, -56]] }, pose: 'stand' })
    + `<path d="M1262 80 L1262 600" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity=".8"/>` + [0, 1, 2, 3, 4].map(i => `<line x1="1250" y1="${100 + i * 120}" x2="1274" y2="${100 + i * 120}" stroke="#fff" stroke-width="5" opacity=".8"/>` + arrow(1232 - i * 9, 100 + i * 120, 1246, 100 + i * 120, '#BFE8F7', 6 + i * 2.4)).join('') + mark(1262, 640, 'deep', 26, '#fff')
    + waves(400, 400, 830, 380, 6) + rings(302, 390, 30, 3)
    + sub({ kelp: { eyes: 'closed', mouth: 'o', armL: [-30, -52], armR: [30, -52] }, reed: { look: [3, -1] }, pip: { look: [3, -1] }, rowan: { look: [2, 0] } }),
  // 4 volume
  () => sea() + [[1160, 560, 14], [1120, 490, 20], [1070, 410, 30], [1000, 310, 46], [900, 180, 76]].map(([x, y, r]) => bub(x, y, r)).join('') + E('pip', 900, 112, 0.55, { mouth: 'grin', ...UP }) + sparks(900, 90, 50, 4, 3)
    + arrow(1240, 520, 1240, 200, '#FFD23F', 12) + mark(1150, 160, 'less squeeze', 24, '#FFD23F')
    + diver(GUS, 1190, 620, { s: 1.2, rot: -10 }) + diver(LIN, 760, 520, { s: 1.3, rot: 10, p: { look: [2, -2] } })
    + sub({ no: 'pip', kelp: { look: [3, -3], mouth: 'grin' }, reed: { look: [3, -3] }, rowan: { look: [2, -2] } }),
  // 5 buoyancy
  () => sea() + diver(LIN, 1000, 400, { s: 2.2, vest: '#FF8A3D', pose: 'star', p: { eyes: 'happy', hands: [[-40, -30], [40, -30]] }, feet: [[-22, 28], [22, 28]] })
    + arrow(1000, 250, 1000, 150, '#FFD23F', 16) + arrow(1000, 560, 1000, 650, '#BFE8F7', 16) + mark(1090, 200, 'up', 30, '#FFD23F') + mark(1100, 622, 'down', 30, '#BFE8F7')
    + `<path d="M740 400 h90 M1170 400 h110" stroke="#fff" stroke-width="5" stroke-dasharray="10 12" stroke-linecap="round" opacity=".8"/>` + fish(1240, 300, 0.8, '#FFD23F', true) + diver(GUS, 780, 580, { s: 1.1, rot: 8, p: { look: [2, -2] } })
    + sub({ kelp: { look: [3, -1], mouth: 'grin' }, reed: { look: [3, -1] }, pip: { look: [3, -1], mouth: 'o' }, rowan: { look: [2, 0] } }),
  // 6 valve
  () => sea() + diver(GUS, 1230, 560, { s: 1.3, rot: -8 }) + `<path d="M1210 500 L1130 440" stroke="${PSY}" stroke-width="5" stroke-dasharray="3 11" stroke-linecap="round"/>`
    + zoom(980, 350, 215, `<rect x="740" y="270" width="480" height="160" fill="#DDE3EA"/><rect x="740" y="250" width="480" height="24" fill="#6E6E78"/><rect x="740" y="426" width="480" height="24" fill="#6E6E78"/>`
      + `<rect x="968" y="270" width="16" height="52" fill="#6E6E78"/><circle cx="976" cy="426" r="10" fill="#3C3C4A"/><path d="M976 426 L1050 318" stroke="#E0362C" stroke-width="16" stroke-linecap="round"/><path d="M1060 330 A110 110 0 0 0 990 296" fill="none" stroke="#E0362C" stroke-width="4" stroke-dasharray="6 8"/>`
      + [[800, 330], [850, 380], [900, 340], [1090, 380], [1140, 340], [1180, 390]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="12" fill="#5BB8F0"/>`).join('') + arrow(790, 470, 880, 470, '#FF8A1F', 10) + arrow(1070, 470, 1160, 470, '#FF8A1F', 10)
      + E('pip', 880, 250, 0.7, { look: [3, 2], mouth: 'o', eyes: 'wide' }), '#F4F6F9', 'zv')
    + sub({ no: 'pip', kelp: { look: [3, -1] }, reed: { look: [3, -1] }, rowan: { look: [2, 0] } }),
  // 7 current
  () => sea({ noFish: true }) + [150, 300, 470].map((y, i) => `<path d="M${700 + i * 30} ${y} q120 -30 240 0 t240 0" fill="none" stroke="#fff" stroke-width="7" stroke-linecap="round" opacity=".55"/>` + arrow(1170 + i * 30, y, 1200 + i * 30, y + 2, '#fff', 12)).join('')
    + [720, 790, 860, 1180, 1250].map((x, i) => weed(x, 650, 120 + (i % 2) * 40, 70, i % 2 ? '#58B86A' : '#3FA858')).join('')
    + fish(900, 220, 0.8, '#FFD23F') + fish(1050, 250, 0.7, '#FF9F3D') + fish(980, 170, 0.6, '#FF7FA8') + diver(LIN, 1030, 440, { s: 1.6, rot: 62, p: { mouth: 'grin', hands: [[-34, -50], [34, -50]] } }) + bubs(1110, 380, 3)
    + `<g transform="rotate(8 300 480)">${sub({ kelp: { mouth: 'o', eyes: 'wide', armL: [-36, -40], armR: [36, -40] }, reed: { look: [3, 0] }, pip: { look: [3, 0], mouth: 'o' }, rowan: { look: [2, 0] } }, 300, 480, 150)}</g>` + lines(120, 470, 3, 24, 180, 36, '#fff', 6),
  // 8 coral
  () => sea({ noFish: true }) + reef(700, 630) + fish(800, 250, 0.7, '#FFD23F') + fish(1240, 330, 0.6, '#FF9F3D', true)
    + `<path d="M900 560 L1000 420" stroke="#FFF8E7" stroke-width="5" stroke-dasharray="3 11" stroke-linecap="round"/><circle cx="1060" cy="280" r="150" fill="#FFF8E7" stroke="#C9B07A" stroke-width="5"/>`
    + Array.from({ length: 9 }, (_, i) => { const a = (-170 + i * 20) * Math.PI / 180; return `<path d="M${1060 + Math.cos(a) * 30} ${330 + Math.sin(a) * 20} Q${1060 + Math.cos(a) * 80} ${300 + Math.sin(a) * 60} ${1060 + Math.cos(a) * 96 + (i % 2 ? 10 : -10)} ${300 + Math.sin(a) * 110}" fill="none" stroke="#FF7FA8" stroke-width="13" stroke-linecap="round"/>`; }).join('')
    + `<path d="M1010 420 L1020 320 Q1060 296 1100 320 L1110 420Z" fill="#FF9FBE"/><circle cx="1044" cy="350" r="7" fill="${C.ink}"/><circle cx="1076" cy="350" r="7" fill="${C.ink}"/><path d="M1048 372 q12 10 24 0" fill="none" stroke="${C.ink}" stroke-width="3.5" stroke-linecap="round"/>`
    + rings(236, 420, 26, 3) + sub({ reed: { mouth: 'o', armR: [34, -56], look: [3, 0] }, kelp: { look: [3, 0] }, pip: { look: [3, 0] }, rowan: { look: [2, 0] } }),
  // 9 camouflage
  () => sea({ noFish: true }) + rockS(1120, 650, 380, 260, '#9A8F86') + `<ellipse cx="1040" cy="520" rx="26" ry="14" fill="#000" opacity=".08"/><ellipse cx="1220" cy="560" rx="30" ry="16" fill="#000" opacity=".08"/><ellipse cx="1180" cy="440" rx="22" ry="12" fill="#fff" opacity=".12"/>`
    + octo(790, 330, 1.7) + `<path d="M880 300 Q960 240 1040 300" fill="none" stroke="#FF8A1F" stroke-width="10" stroke-linecap="round"/>` + arrow(1030, 290, 1050, 310, '#FF8A1F', 11)
    + octo(1120, 400, 1.9, '#9A8F86', true) + `<circle cx="1120" cy="400" r="120" fill="none" stroke="#FFD23F" stroke-width="6" stroke-dasharray="12 12"/>` + weed(760, 650, 100, 6)
    + rings(236, 420, 26, 3) + sub({ reed: { mouth: 'o', eyes: 'wide', look: [3, -1] }, kelp: { look: [3, -1], mouth: 'grin' }, pip: { look: [3, -1] }, rowan: { look: [2, 0] } }),
  // 10 symbiosis
  () => sea({ noFish: true }) + rockS(1000, 660, 420, 110) + anemone(1000, 540, 2.2) + clown(1000, 420, 1.6)
    + `<path d="M1130 330 A170 170 0 0 1 1150 500" fill="none" stroke="#FFD23F" stroke-width="10" stroke-linecap="round"/>` + arrow(1154, 480, 1146, 512, '#FFD23F', 11) + `<path d="M870 500 A170 170 0 0 1 850 330" fill="none" stroke="#fff" stroke-width="10" stroke-linecap="round"/>` + arrow(848, 350, 856, 318, '#fff', 11)
    + mark(1230, 400, 'keeps safe', 24, '#FFD23F') + mark(770, 400, 'cleans', 24, '#fff') + fish(1230, 170, 0.9, '#8E8FA3', true) + lines(1180, 170, 3, 16, 180, 30, '#fff', 5)
    + rings(236, 420, 26, 3) + sub({ reed: { mouth: 'grin', look: [3, 0], armR: [34, -56] }, kelp: { look: [3, 0] }, pip: { look: [3, 0], mouth: 'grin' }, rowan: { look: [2, 0] } }),
  // 11 echo
  () => sea({ noFish: true }) + dolphin(860, 300, 1.4) + rockS(1250, 560, 160, 420, '#8E8FA3')
    + [0, 1, 2].map(i => `<path d="M${1020 + i * 40} ${250 - i * 12} q${26 + i * 4} ${44 + i * 12} 0 ${88 + i * 24}" fill="none" stroke="#FFD23F" stroke-width="7" stroke-linecap="round"/>`).join('')
    + [0, 1, 2].map(i => `<path d="M${1150 - i * 40} ${400 - i * 8} q${-22 - i * 4} ${36 + i * 8} 0 ${72 + i * 16}" fill="none" stroke="#FF8A1F" stroke-width="6" stroke-linecap="round" stroke-dasharray="10 10"/>`).join('')
    + arrow(1040, 220, 1120, 220, '#FFD23F', 9) + arrow(1130, 520, 1050, 520, '#FF8A1F', 9) + mark(1080, 200, 'click', 24, '#FFD23F') + mark(1090, 566, 'echo', 24, '#FF8A1F')
    + diver(LIN, 800, 560, { s: 1.2, rot: 8, p: { look: [2, -2], mouth: 'grin' } }) + diver(GUS, 930, 590, { s: 1.2, rot: -6, p: { look: [0, -2] } })
    + rings(236, 420, 26, 3) + sub({ reed: { mouth: 'grin', look: [3, -1], armR: [34, -56] }, kelp: { look: [3, -1] }, pip: { look: [3, -1] }, rowan: { look: [2, 0] } }),
  // 12 the day ends
  () => sky('#FF9E6B', '#FFE7B0') + '<g transform="translate(0 45)">' + sun(600, 470, 56, '#FFC531') + `<rect x="-10" y="490" width="1345" height="210" fill="#3F8FCF"/><rect x="-10" y="490" width="1345" height="60" fill="#FFB37A" opacity=".45"/>` + [0, 1, 2, 3, 4, 5, 6, 7].map(i => `<path d="M${30 + i * 170} 506 q18 -10 36 0 t36 0" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" opacity=".8"/>`).join('')
    + boatTop(990, 510, 1) + P(ANA, 1080, 452, 'stand', { s: 0.8 }) + P(LIN, 900, 462, 'hold', { s: 0.85, hands: [[22, -34], [30, -24]] }) + bag(934, 440, 0.7) + P(GUS, 960, 466, 'wave', { s: 0.85 })
    + dolphin(1220, 500, 0.8, true) + `<ellipse cx="1210" cy="520" rx="50" ry="9" fill="none" stroke="#fff" stroke-width="4"/>`
    + bubble(250, 505, 125) + E('rowan', 172, 616, 0.85, { eyes: 'happy' }) + E('reed', 232, 624, 0.85, { eyes: 'happy' }) + E('kelp', 290, 624, 0.95, { eyes: 'happy', mouth: 'grin', armR: [36, -56] }) + E('pip', 340, 614, 0.9, { eyes: 'happy', ...UP }) + '</g>',
];
