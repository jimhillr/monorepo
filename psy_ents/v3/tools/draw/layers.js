// The version 4 side of the drawing kit: named layers for `psy-ents art scaffold`.
// Everything here is off unless build4.js runs with ONLY=svg, so the version 3 books draw exactly as before.
// The layer names are the CLI's (psy_ents/cli/README.md, Scaffold): scene (untagged), figure:<name>, front, diagram, arrows, powers, eggs.
const ON = process.env.ONLY === 'svg';

// Put a piece of drawing on a layer. A piece inside another one belongs to the outer one.
const tag = (name, art) => ON && art ? `<g data-layer="${name}">${art.replace(/ data-layer="[^"]*"/g, '')}</g>` : art;

// Art that is in front of the figures everywhere but in the box x, y, w, h, where a figure stands in front of it
// (an ent riding on the boat a swimmer passes under). Inside the box it stays in the scene.
let cuts = 0;
function frontExcept(art, x, y, w, h) {
  if (!ON) return art;
  const id = 'cut' + (++cuts), box = `M${x} ${y} h${w} v${h} h${-w}Z`;
  return `<defs><clipPath id="${id}in"><path d="${box}"/></clipPath><clipPath id="${id}out"><path clip-rule="evenodd" d="M-20 -20 H1345 V695 H-20Z ${box}"/></clipPath></defs>`
    + `<g clip-path="url(#${id}in)">${art}</g>` + tag('front', `<g clip-path="url(#${id}out)">${art}</g>`);
}

// ---------- a small reader for the markup the kit itself writes ----------
function parse(text) {
  const root = { name: '', attrs: {}, kids: [] }, open = [root], re = /<(\/?)([\w:-]+)((?:\s+[\w:-]+="[^"]*")*)\s*(\/?)>|([^<]+)/g;
  let m, at = 0;
  while ((m = re.exec(text))) {
    if (m.index !== at) throw new Error('markup the layer step cannot read: ' + text.slice(at, at + 80));
    at = re.lastIndex;
    if (m[5] != null) { open[open.length - 1].kids.push(m[5]); continue; }
    if (m[1]) { const last = open.pop(); if (last.name !== m[2]) throw new Error(`</${m[2]}> closes <${last.name}>`); continue; }
    const node = { name: m[2], attrs: Object.fromEntries([...m[3].matchAll(/([\w:-]+)="([^"]*)"/g)].map(a => [a[1], a[2]])), kids: [] };
    open[open.length - 1].kids.push(node);
    if (!m[4]) open.push(node);
  }
  if (at !== text.length || open.length !== 1) throw new Error('markup the layer step cannot read');
  return root;
}
const write = (n) => typeof n === 'string' ? n : n.name === '' ? n.kids.map(write).join('') : `<${n.name}${Object.entries(n.attrs).map(([k, v]) => ` ${k}="${v}"`).join('')}` + (n.kids.length ? `>${n.kids.map(write).join('')}</${n.name}>` : '/>');

// Take every piece on `layer` out of a drawing: [the rest, the pieces]. Each piece keeps the groups around it,
// so it stays where it was.
function lift(art, layer) {
  const out = [];
  const walk = (node, around) => { node.kids = node.kids.filter(k => {
    if (typeof k === 'string') return true;
    if (k.attrs['data-layer'] === layer) { out.push(around.reduceRight((g, a) => `<${a.name}${Object.entries(a.attrs).map(([q, v]) => ` ${q}="${v}"`).join('')}>${g}</${a.name}>`, write(k))); return false; }
    walk(k, [...around, k]); return true; }); };
  const root = parse(art); walk(root, []);
  return [write(root), out.join('')];
}

// ---------- the same look with no SVG filter, so the book step can keep it vector ----------
const SHAPES = ['path', 'circle', 'ellipse', 'rect', 'line', 'text'], OUTLINE = { ink: ['#3B2A1E', 0.78], inkg: ['#1F4A2A', 0.6] };
const num = (v, d) => v == null ? d : parseFloat(v);
let gid = 0;
// The ink outline: a copy of the shapes under the drawing, one color and one unit wider all round.
function outlined(node, color, up) {
  if (typeof node === 'string') return node;
  if (['defs', 'clipPath'].includes(node.name)) return ''; // the drawing on top defines them already
  const a = { ...node.attrs }, scale = /scale\(\s*(-?[\d.]+)/.exec(a.transform || ''), now = { fill: a.fill || up.fill, stroke: a.stroke || up.stroke, sw: num(a['stroke-width'], up.sw), k: up.k / Math.abs(scale ? +scale[1] : 1) };
  delete a.filter;
  if (!SHAPES.includes(node.name)) { for (const q of ['fill', 'stroke', 'stroke-width']) delete a[q]; return write({ name: node.name, attrs: a, kids: node.kids.map(c => outlined(c, color, now)).filter(Boolean) }); }
  if (/^#[\da-f]{8}$/i.test(now.fill)) return ''; // a see-through shade on top of a shape
  const line = now.stroke && now.stroke !== 'none';
  return write({ name: node.name, attrs: { ...a, fill: now.fill === 'none' ? 'none' : color, stroke: color, 'stroke-width': +((line ? now.sw : 0) + 2 * now.k).toFixed(2), 'stroke-linejoin': 'round' }, kids: node.kids });
}
// A soft edge: the same shape a few times over, each a little wider and each see-through.
function soft(node, spread) {
  const steps = 6, a = { ...node.attrs }, op = Math.min(0.99, num(a.opacity, 1)), each = 1 - (1 - op) ** (1 / steps), line = a.stroke && a.stroke !== 'none', sw = line ? num(a['stroke-width'], 1) : 0;
  delete a.filter; delete a.opacity;
  let g = '';
  for (let i = steps - 1; i >= 0; i--) { const w = sw + spread * (line ? (i / (steps - 1) - 0.4) * 2.4 : i / (steps - 1) * 3); g += write({ ...node, attrs: { ...a, stroke: line ? a.stroke : a.fill, 'stroke-width': +Math.max(0.5, w).toFixed(1), 'stroke-linejoin': 'round', opacity: +each.toFixed(3) } }); }
  return g;
}
function softEllipse(node, spread) {
  const a = { ...node.attrs }, id = 'soft' + (++gid), op = num(a.opacity, 1); delete a.filter; delete a.opacity;
  const stops = [[0, op], [0.5, op * 0.85], [0.8, op * 0.3], [1, 0]].map(([o, v]) => `<stop offset="${o}" stop-color="${a.fill}" stop-opacity="${v.toFixed(3)}"/>`).join('');
  return `<defs><radialGradient id="${id}">${stops}</radialGradient></defs>` + write({ ...node, attrs: { ...a, rx: num(a.rx, 0) + spread, ry: num(a.ry, 0) + spread, fill: `url(#${id})` } });
}
function noFilters(node) {
  if (typeof node === 'string') return node;
  if (node.name === '') return node.kids.map(noFilters).join('');
  const m = /^url\(#(\w+)\)$/.exec(node.attrs.filter || ''), which = m && m[1];
  if (node.attrs.filter && !which) throw new Error('unknown filter ' + node.attrs.filter);
  const spread = { b2: 2.2, b5: 5, b12: 12 }[which];
  if (spread && node.name === 'ellipse') return softEllipse(node, spread);
  if (spread && node.name === 'path') return soft(node, spread);
  // a light blur, or one over a whole group, is only haze: leave it off
  const attrs = { ...node.attrs }; delete attrs.filter;
  const own = `<${node.name}${Object.entries(attrs).map(([k, v]) => ` ${k}="${v}"`).join('')}>${node.kids.map(noFilters).join('')}</${node.name}>`;
  if (!OUTLINE[which]) return own;
  const [color, op] = OUTLINE[which];
  return `<g opacity="${op}">${outlined(node, color, { k: 1, sw: 1 })}</g>` + own;
}
const plain = (art) => noFilters(parse(art));

module.exports = { ON, tag, frontExcept, lift, plain };
