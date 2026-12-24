// Builds one or more Psy-Ents books. Usage: node build2.js <outDir> <dpi> <bookNumber...>
const fs = require('fs'), path = require('path'), { execFileSync } = require('child_process');
const K = require('./kit.js');
const books = [...require('./books1.js'), ...require('./books2.js')];
const [outRoot, dpi, ...nums] = process.argv.slice(2);
const SW = 1325, H = 675, INK = '#3A2A22', SCI = K.SCI, PSY = '#7A3FE0';
const fontDir = path.join(__dirname, 'node_modules/@fontsource/fredoka/files');
const face = (w) => `@font-face{font-family:Fredoka;font-weight:${w};src:url(data:font/woff2;base64,${fs.readFileSync(path.join(fontDir, `fredoka-latin-${w}-normal.woff2`)).toString('base64')}) format('woff2');}`;
const fontCss = face(500) + face(700);
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
const rich = (s) => esc(s).replace(/\*([^*]+)\*/g, `<tspan fill="${SCI}" font-weight="700">$1</tspan>`);
const T = (x, y, s, size, o = {}) => `<text x="${x}" y="${y}" font-family="Fredoka" font-weight="${o.w || 500}" font-size="${size}" fill="${o.fill || INK}" text-anchor="${o.anchor || 'middle'}"${o.stroke ? ` stroke="#fff" stroke-width="${o.stroke}" stroke-linejoin="round" paint-order="stroke"` : ''}>${o.raw ? s : rich(s)}</text>`;
const magnifier = (x, y, s = 1, c = SCI) => `<g transform="translate(${x} ${y}) scale(${s})"><circle r="8" fill="#fff" stroke="${c}" stroke-width="3.5"/><line x1="6" y1="6" x2="13" y2="13" stroke="${c}" stroke-width="4.5" stroke-linecap="round"/></g>`;

function versePanel(linesArr, side, word) {
  const x0 = side === 'R' ? 705 : 45, w = 575, cx = x0 + w / 2;
  const maxc = Math.max(...linesArr.map(l => l.replace(/\*/g, '').length));
  const fs_ = Math.min(25, (w - 40) / (maxc * 0.5)), lh = 33, top = 40, h = linesArr.length * lh + 34;
  let t = `<rect x="${x0}" y="${top}" width="${w}" height="${h}" rx="24" fill="#FFF8E7" opacity=".95"/>`;
  linesArr.forEach((l, i) => { t += T(cx, top + 20 + fs_ * 0.82 + i * lh, l, fs_); });
  if (word) { const bw = word.length * 12.5 + 62; t += `<rect x="${cx - bw / 2}" y="${top + h - 14}" width="${bw}" height="34" rx="17" fill="#fff" stroke="${SCI}" stroke-width="3"/>` + magnifier(cx - bw / 2 + 22, top + h + 1) + T(cx + 12, top + h + 10, word, 21, { w: 700, fill: SCI }); }
  return t;
}
function realPretend(b) {
  const topics = b.spreads.map(s => s[0]).filter(Boolean), powers = [...b.cast.matchAll(/\(([^)]+)\)/g)].map(m => m[1]);
  const x0 = 705, w = 575;
  let t = `<rect x="${x0}" y="40" width="${w}" height="372" rx="24" fill="#FFF8E7" opacity=".96"/>` + T(x0 + w / 2, 84, 'Real or pretend?', 32, { w: 700 });
  t += magnifier(x0 + 44, 122, 1.1) + T(x0 + 66, 130, 'Real science', 23, { w: 700, fill: SCI, anchor: 'start' });
  topics.forEach((tp, i) => { t += T(x0 + 40 + (i % 2) * 172, 162 + Math.floor(i / 2) * 29, tp, 19, { anchor: 'start' }); });
  t += `<line x1="${x0 + 368}" y1="108" x2="${x0 + 368}" y2="392" stroke="#E8DCC0" stroke-width="3"/>`;
  t += K.sparkle(x0 + 396, 122, 1, PSY) + T(x0 + 414, 130, 'Just pretend', 23, { w: 700, fill: PSY, anchor: 'start' });
  powers.forEach((p, i) => { t += T(x0 + 388, 162 + i * 29, p, 19, { anchor: 'start' }); });
  t += T(x0 + w / 2 - 90, 330 + 60, 'The science is real. The powers are just for fun.', 15.5, { fill: '#7A6A5E', anchor: 'middle' }).replace(`x="${x0 + w / 2 - 90}"`, `x="${x0 + 186}"`);
  return t;
}
const kidsOf = (b) => b.cast.split(', with ')[0].split(', ').map(s => s.split(' (')[0].toLowerCase());
function coverText(b) {
  const m = b.title.match(/^(The Psy-Ents) (.*)$/);
  const l2 = m[2], size2 = Math.min(64, 560 / (l2.length * 0.56));
  return T(337.5, 120, m[1], 78, { w: 700, fill: PSY, stroke: 12 }) + T(337.5, 120 + size2 + 14, l2, size2, { w: 700, fill: '#FF6B4A', stroke: 12 })
    + T(337.5, 120 + size2 + 58, 'by Jim Hill', 25, { w: 700, stroke: 7 })
    + `<circle cx="590" cy="600" r="38" fill="${SCI}"/>` + T(590, 596, String(b.n), 34, { w: 700, fill: '#fff' }) + T(590, 616, 'of ' + books.length, 13, { w: 700, fill: '#fff' });
}
function backCover(b) {
  const topics = b.spreads.map(s => s[0]).filter(Boolean), kids = kidsOf(b);
  let a = `<g>` + K.sky() + K.hills(520) + K.ground(565) + `</g>` + K.rings(337, 500, 44, 3);
  kids.forEach((k, i) => { a += K.E(k, 230 + i * 107, 612, 1.4, { mouth: i % 2 ? 'smile' : 'grin', ...(i === 0 ? { armL: [-40, -62] } : i === 2 ? { armR: [38, -56] } : {}) }); });
  let t = `<rect x="50" y="70" width="575" height="318" rx="24" fill="#FFF8E7" opacity=".95"/>` + T(337.5, 116, 'A Psy-Ents science adventure', 27, { w: 700, fill: '#FF6B4A' });
  t += T(337.5, 152, 'Ten real science words to spot, say and wonder about:', 19);
  topics.forEach((tp, i) => { t += magnifier(96 + (i % 2) * 270, 188 + Math.floor(i / 2) * 31, 0.8) + T(114 + (i % 2) * 270, 195 + Math.floor(i / 2) * 31, tp, 20.5, { w: 700, fill: SCI, anchor: 'start' }); });
  t += T(337.5, 366, 'The science is real. The Psy-Ents’ powers are just for fun.', 17, { fill: '#7A6A5E' });
  return [a, t];
}
const wrap = (body, vb, font = true) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}">${font ? `<style>${fontCss}</style>` : ''}${body}</svg>`;

for (const n of nums.map(Number)) {
  const b = books[n - 1], S = require(`./b${String(n).padStart(2, '0')}.js`);
  const slug = String(n).padStart(2, '0') + '-' + b.title.toLowerCase().replace(/[^a-z]+/g, '-').replace(/^the-psy-ents-|-$/g, '');
  const out = path.join(outRoot, slug);
  for (const d of ['art/svg', 'art/png', 'pages/svg']) fs.mkdirSync(path.join(out, d), { recursive: true });
  const pages = [], arts = [];   // [body, viewBox]
  const spreads = b.spreads.map((sp, i) => { const r = S.spreads[i](); const [art, side] = Array.isArray(r) ? r : [r, 'L']; return { art, text: versePanel(sp[1], side, sp[0]) + (i === 11 ? realPretend(b) : '') }; });
  // covers
  const cv = S.cover ? S.cover() : null, cf = S.coverFrom || [1, 'R'];
  const coverArt = cv || spreads[cf[0] - 1].art, coverVB = cv ? '0 0 675 675' : (cf[1] === 'R' ? '650 0 675 675' : '0 0 675 675');
  const shift = coverVB.startsWith('650') ? 650 : 0;
  const coverT = `<g transform="translate(${shift} 0)">${coverText(b)}</g>`;
  const [backA, backT] = backCover(b);
  fs.writeFileSync(path.join(out, 'art/svg/00-front-cover.svg'), wrap(coverArt, coverVB));
  fs.writeFileSync(path.join(out, 'pages/svg/00-front-cover.svg'), wrap(coverArt + coverT, coverVB));
  fs.writeFileSync(path.join(out, 'art/svg/13-back-cover.svg'), wrap(backA, '0 0 675 675'));
  fs.writeFileSync(path.join(out, 'pages/svg/13-back-cover.svg'), wrap(backA + backT, '0 0 675 675'));
  pages.push([coverArt + coverT, coverVB]); arts.push([coverArt, coverVB, '00-front-cover']);
  spreads.forEach((s, i) => {
    const nm = String(i + 1).padStart(2, '0') + '-spread';
    fs.writeFileSync(path.join(out, 'art/svg', nm + '.svg'), wrap(s.art, `0 0 ${SW} ${H}`));
    fs.writeFileSync(path.join(out, 'pages/svg', nm + '.svg'), wrap(s.art + s.text, `0 0 ${SW} ${H}`));
    pages.push([s.art + s.text, '0 0 675 675'], [s.art + s.text, '650 0 675 675']); arts.push([s.art, `0 0 ${SW} ${H}`, nm]);
  });
  pages.push([backA + backT, '0 0 675 675']); arts.push([backA, '0 0 675 675', '13-back-cover']);
  const uniq = (s, i) => s.replace(/id="(\w+)"/g, `id="$1_${i}"`).replace(/url\(#(\w+)\)/g, `url(#$1_${i})`);
  const html = (list, spreadSize) => `<!doctype html><meta charset="utf-8"><style>${fontCss}@page{size:6.75in 6.75in;margin:0}html,body{margin:0}svg{display:block;height:6.75in;page-break-after:always;break-after:page}</style>`
    + list.map(([body, vb], i) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}" style="width:${vb.split(' ')[2] / 100}in">${uniq(body, i)}</svg>`).join('');
  const chrome = (file, src, size) => execFileSync('google-chrome', ['--headless=new', '--no-sandbox', '--disable-gpu', '--no-pdf-header-footer', `--print-to-pdf=${file}`, 'file://' + src], { stdio: 'ignore' });
  const tmp = path.join(__dirname, `tmp-${n}.html`);
  fs.writeFileSync(tmp, html(pages));
  const pdf = path.join(out, slug + '.pdf'); chrome(pdf, tmp);
  // review PDF: one whole spread per page, with a faint line at the fold
  const fold = '<line x1="662.5" y1="0" x2="662.5" y2="675" stroke="#000" stroke-opacity=".28" stroke-width="1.5" stroke-dasharray="6 8"/>';
  const nest = (body, vb, x) => '<svg x="' + x + '" y="0" width="662.5" height="675" viewBox="' + vb + '" preserveAspectRatio="none">' + body + '</svg>';
  const coverSpread = nest(uniq(backA + backT, 'b'), '0 0 662.5 675', 0) + nest(uniq(coverArt + coverT, 'f'), (shift + 12.5) + ' 0 662.5 675', 662.5);
  const tmpR = path.join(__dirname, 'tmpr-' + n + '.html');
  fs.writeFileSync(tmpR, '<!doctype html><meta charset="utf-8"><style>' + fontCss + '@page{size:13.25in 6.75in;margin:0}html,body{margin:0}body>svg{display:block;height:6.75in;width:13.25in;page-break-after:always;break-after:page}</style>'
    + [coverSpread, ...spreads.map((s, i) => uniq(s.art + s.text, i))].map(body => '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ' + SW + ' ' + H + '">' + body + fold + '</svg>').join(''));
  chrome(path.join(out, slug + '-spreads.pdf'), tmpR);
  // booklet PDF: letter landscape, two-sided (flip on short edge), fold and staple
  {
    const castL = [...b.cast.matchAll(/((?:Miss |Mr )?)(\w+) \(([^)]+)\)/g)].map(m => ({ name: m[1] + m[2], kind: m[2].toLowerCase(), power: m[3] }));
    const meet = '<rect width="675" height="675" fill="#FFF8E7"/>' + T(337.5, 92, 'Meet the Psy-Ents', 46, { w: 700, fill: PSY }) + T(337.5, 128, 'Their powers are pretend. The science is real.', 19, { fill: '#7A6A5E' })
      + castL.map((c, i) => { const x = 190 + (i % 2) * 295, y = 310 + Math.floor(i / 2) * 246, big = /^(willow|maeve|rowan)$/.test(c.kind); return '<circle cx="' + x + '" cy="' + (y - 60) + '" r="92" fill="#fff"/>' + K.E(c.kind, x, y + (big ? 14 : -8), big ? 1.15 : 1.5) + T(x, y + 62, c.name, 27, { w: 700 }) + T(x, y + 88, c.power, 20, { w: 700, fill: PSY }); }).join('');
    const more = '<rect width="675" height="675" fill="#FFF8E7"/>' + T(337.5, 92, 'More Psy-Ents adventures', 40, { w: 700, fill: PSY })
      + books.map((o, i) => '<circle cx="112" cy="' + (148 + i * 41) + '" r="15" fill="' + (o.n === b.n ? SCI : '#C9B9A6') + '"/>' + T(112, 154 + i * 41, String(o.n), 17, { w: 700, fill: '#fff' }) + T(140, 155 + i * 41, o.title, 23, { w: o.n === b.n ? 700 : 500, fill: o.n === b.n ? SCI : INK, anchor: 'start' })).join('')
      + T(337.5, 626, 'Pre-proof sample. Not for sale.', 18, { fill: '#7A6A5E' });
    const seq = [pages[0], ...pages.slice(1, 25), [meet, '0 0 675 675'], [more, '0 0 675 675'], pages[25]], N = seq.length, PS = 525, Y0 = (850 - PS) / 2;
    const what = (p) => p === 1 ? 'front cover' : p === N ? 'back cover' : p <= 25 ? 'story page ' + (p - 1) : p === 26 ? 'meet the Psy-Ents' : 'more adventures';
    const num = (p, x) => '<text x="' + x + '" y="' + (Y0 + PS + 22) + '" text-anchor="middle" font-family="Fredoka, sans-serif" font-size="13" fill="#666">booklet page ' + p + ' of ' + N + ' · ' + what(p) + '</text>';
    const cell = (pg, pos, x) => { if (!pg) return ''; const vx = Number(pg[1].split(' ')[0]) + 12.5; return '<svg x="' + x + '" y="' + Y0 + '" width="' + PS + '" height="' + PS + '" viewBox="' + vx + ' 12.5 650 650" preserveAspectRatio="none">' + uniq(pg[0], 'k' + pos) + '</svg>'; };
    const marks = '<path d="M550 20 v40 M550 790 v40" stroke="#999" stroke-width="1"/>';
    const side = (l, r, label) => '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1100 850">' + cell(seq[l - 1], l, 550 - PS) + cell(seq[r - 1], r, 550) + num(l, 550 - PS / 2) + num(r, 550 + PS / 2) + marks + '<text x="670" y="836" text-anchor="middle" font-family="Fredoka, sans-serif" font-size="11" fill="#999">' + b.title + ' · pre-proof sample · ' + label + '</text></svg>';
    let body = '';
    for (let i = 0; i < N / 4; i++) body += side(N - 2 * i, 2 * i + 1, 'sheet ' + (i + 1) + ' of ' + N / 4 + ', front') + side(2 * i + 2, N - 2 * i - 1, 'sheet ' + (i + 1) + ' of ' + N / 4 + ', back');
    const tmpB = path.join(__dirname, 'tmpb-' + n + '.html');
    fs.writeFileSync(tmpB, '<!doctype html><meta charset="utf-8"><style>' + fontCss + '@page{size:11in 8.5in;margin:0}html,body{margin:0}body>svg{display:block;width:11in;height:8.5in;page-break-after:always;break-after:page}</style>' + body);
    chrome(path.join(out, slug + '-booklet.pdf'), tmpB);
  }
  if (process.env.REVIEW_ONLY) { console.log('review', n, slug); continue; }
  // art PNG files: render each art at its own size through a one-page PDF per shape group
  const tmpA = path.join(__dirname, `tmpa-${n}.html`);
  fs.writeFileSync(tmpA, `<!doctype html><meta charset="utf-8"><style>${fontCss}@page{size:13.25in 6.75in;margin:0}html,body{margin:0}svg{display:block;height:6.75in;page-break-after:always;break-after:page}</style>` + arts.map(([body, vb], i) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}" style="width:${vb.split(' ')[2] / 100}in">${uniq(body, i)}</svg>`).join(''));
  const pdfA = path.join(__dirname, `tmpa-${n}.pdf`); chrome(pdfA, tmpA);
  execFileSync('pdftoppm', ['-png', '-r', dpi, pdfA, path.join(out, 'art/png', 'x')]);
  fs.readdirSync(path.join(out, 'art/png')).filter(f => f.startsWith('x-')).sort().forEach((f, i) => fs.renameSync(path.join(out, 'art/png', f), path.join(out, 'art/png', arts[i][2] + '.png')));
  if (process.env.SHEET) { // worded spreads as PNG for checking
    const tmpS = path.join(__dirname, `tmps-${n}.html`);
    fs.writeFileSync(tmpS, `<!doctype html><meta charset="utf-8"><style>${fontCss}@page{size:13.25in 6.75in;margin:0}html,body{margin:0}svg{display:block;height:6.75in;width:13.25in;page-break-after:always}</style>` + spreads.map((s, i) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${SW} ${H}">${uniq(s.art + s.text, i)}</svg>`).join(''));
    const pdfS = path.join(__dirname, `tmps-${n}.pdf`); chrome(pdfS, tmpS);
    fs.mkdirSync(path.join(out, 'check'), { recursive: true });
    execFileSync('pdftoppm', ['-png', '-r', process.env.SHEET, pdfS, path.join(out, 'check', 's')]);
    execFileSync('pdftoppm', ['-png', '-r', process.env.SHEET, '-f', '1', '-l', '1', pdf, path.join(out, 'check', 'cover')]);
    execFileSync('pdftoppm', ['-png', '-r', process.env.SHEET, '-f', '26', '-l', '26', pdf, path.join(out, 'check', 'zback')]);
  }
  fs.copyFileSync(path.join(__dirname, '../../manuscripts', slug + '.md'), path.join(out, 'manuscript.md'));
  console.log('built book', n, slug);
}
