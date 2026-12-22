// Builds the version 2 manuscripts from the plain text verse files and checks them against the plan.
const fs = require('fs'), path = require('path');
const { B, D, NOD } = require(process.env.PLAN || '../plan/plan.js');
const out = process.argv[2]; fs.mkdirSync(out, { recursive: true });
const curly = t => { let open = true; return t.replace(/'(?=[A-Z]{2})/g, '‘').replace(/'/g, '’').replace(/"/g, () => (open = !open) ? '”' : '“'); };
const books = [];
for (const f of ['a.txt', 'b.txt', 'c.txt', 'd.txt']) {
  let b = null, sp = null;
  for (const raw of fs.readFileSync(path.join(__dirname, f), 'utf8').split('\n')) {
    const l = raw.trimEnd(); if (!l) continue;
    let m;
    if ((m = l.match(/^=== (\d+) \| (.*)$/))) { b = { n: +m[1], when: m[2], eggs: [], spreads: [] }; books.push(b); }
    else if ((m = l.match(/^humans: (.*)$/))) b.humans = m[1];
    else if ((m = l.match(/^cast: (.*)$/))) b.cast = m[1];
    else if ((m = l.match(/^egg ([^:]+): (.*)$/))) b.eggs.push([m[1], m[2]]);
    else if (l[0] === '@') { sp = { word: l.slice(1).trim(), lines: [], pic: '' }; b.spreads.push(sp); }
    else if (l[0] === '>') sp.pic = l.slice(1).trim();
    else sp.lines.push(l);
  }
}
for (const b of books) for (const s of b.spreads) { s.lines = curly(s.lines.join('\n')).split('\n'); s.pic = s.pic.replace(/'/g, '’'); }
for (const b of books) b.eggs = b.eggs.map(([k, v]) => [k, v.replace(/'/g, '’')]);
const syl = l => { let n = 0; for (const w of l.toLowerCase().replace(/[^a-z’' -]/g, '').split(/[\s-]+/)) { if (!w) continue; const x = w.replace(/[’']s$|[’']/g, ''); const m = x.replace(/e$/, '').match(/[aeiouy]+/g); n += Math.max(1, m ? m.length : 0); } return n; };
const MOON = ['new moon (a dark disc you can only just see)', 'thin waxing crescent', 'first quarter (right half lit)', 'waxing gibbous', 'full moon', 'waning gibbous', 'last quarter (left half lit)', 'thin waning crescent'];
const lead = {}; B.forEach(p => lead[p.d] = p);
let index = `# The Psy-Ents, version 2: the manuscripts\n\nDraft 1 of version 2. Words only. Science words are in **bold**. Picture notes are in *italics*. Each book follows its story outline in [the version 2 plan](../series-plan-v2.md).\n\n| # | Title | Leads with | Words | Science words |\n| --- | --- | --- | --- | --- |\n`;
let total = 0, all = [], warn = 0;
const W = (...a) => { warn++; console.log(...a); };
for (const b of books) {
  const p = B.find(x => x.n === b.n); b.title = `The Psy-Ents ${p.t}!`; b.discipline = D[p.d];
  const slug = String(b.n).padStart(2, '0') + '-' + p.t.toLowerCase().replace(/[^a-z]+/g, '-');
  b.slug = slug;
  const words = b.spreads.flatMap(s => s.lines).join(' ').replace(/\*/g, '').split(/\s+/).length; total += words; b.words = words;
  const topics = b.spreads.map(s => s.word).filter(Boolean); all.push(...topics);
  const planWords = [...p.five, ...p.o.map(x => x[0])];
  if (b.spreads.length !== 12 || topics.length !== 10 || b.spreads[0].word || b.spreads[11].word) W('BAD SHAPE', b.n);
  const planOrder = p.steps.map(s => s.slice(0, s.indexOf(':')));
  if (topics.join('|') !== planOrder.join('|')) W('ORDER differs from plan', b.n, topics.filter((t, i) => t !== planOrder[i]).join(','));
  if ([...topics].sort().join('|') !== [...planWords].sort().join('|')) W('WORDS differ from plan', b.n);
  if (b.eggs.length !== 8) W('EGGS', b.n, b.eggs.length);
  const tag = {}; p.five.forEach(w => tag[w] = p.d); p.o.forEach(([w, d]) => tag[w] = d);
  let md = `# ${b.title}\n\nBook ${b.n} of ${books.length}, version 2. ${b.when}. ${words} words, 12 spreads (24 pages). This book leads with **${D[p.d]}**.\n\n- **Humans:** ${b.humans}\n- **Psy-Ents:** ${b.cast}\n- **The story:** ${p.want} ${p.snag} ${p.pay}\n`;
  b.spreads.forEach((s, i) => {
    if (s.word) {
      const stem = s.word.split(' ')[0].slice(0, 4).toLowerCase();
      if (!s.lines.some(l => /\*/.test(l) && l.toLowerCase().includes(stem))) W('WORD NOT MARKED', b.n, i + 1, s.word);
      s.discipline = D[tag[s.word]];
      if (tag[s.word] !== p.d) { const o = lead[tag[s.word]]; s.nod = `${NOD[o.n]} (from ${o.t}, the ${D[o.d].toLowerCase()} book)`; }
    }
    if (s.lines.length !== (i === 0 ? 6 : 4) && !(i === 11 && s.lines.length === 6)) W('LINES', b.n, i + 1, s.lines.length);
    s.lines.forEach(l => { const n = syl(l); if (n < 7 || n > 9) W(`syl ${n} b${b.n} s${i + 1}: ${l}`); });
    md += `\n## Spread ${i + 1} (pages ${2 * i + 1} and ${2 * i + 2})${s.word ? ': ' + s.word + ' (' + s.discipline + ')' : i ? ': the ending' : ': the beginning'}\n\n` + s.lines.map(l => l.replace(/\*([^*]+)\*/g, '**$1**')).join('  \n') + `\n\n*Picture: ${s.pic}*\n` + (s.nod ? `\n*Hidden crossover: ${s.nod}.*\n` : '');
  });
  const powers = [...b.cast.matchAll(/\(([^)]+)\)/g)].map(m => m[1]);
  md += `\n## Real or pretend? (on the last spread)\n\n- **Real science:** ${topics.join(', ')}.\n- **Just pretend:** ${powers.join(', ')}.\n`;
  b.moon = MOON[(b.n + 6) % 8];
  md += `\n## Hidden in the pictures\n\nThe words never mention these.\n\n` + b.eggs.map(([k, v]) => `- **The ${k}:** ${v}.`).join('\n') + `\n- **The moon:** ${b.moon}.\n- **Dot the ladybug:** once on every spread, somewhere new each time.\n- **Crossovers:** ${b.spreads.filter(s => s.nod).length}, listed under their spreads above.\n`;
  fs.writeFileSync(path.join(out, slug + '.md'), md);
  index += `| ${b.n} | [${b.title}](${slug}.md) | ${D[p.d]} | ${words} | ${topics.join(', ')} |\n`;
}
index += `\nTotal: ${total} words, ${all.length} science words, ${new Set(all).size} different.\n\nThe \`source\` folder holds the verse text files and the script that builds these pages and checks them against the plan.\n`;
fs.writeFileSync(path.join(out, 'README.md'), index);
fs.writeFileSync(path.join(out, 'books.json'), JSON.stringify(books, null, 1));
console.log('books', books.length, 'words', total, 'science words', all.length, 'distinct', new Set(all).size, 'warnings', warn);
