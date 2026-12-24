// Builds the version 3 manuscripts from the verse text files and checks them against the word table.
// Run: node mk3.js <outDir>
// Verse marks: *science word*, ~the power word only~ (the name stays outside the mark). Picture lines start with ">" and end with "| words: <where the verse sits>".
const fs = require('fs'), path = require('path');
const { D, S, B, owner } = require('../words/words-source.js');
const out = process.argv[2] || path.join(__dirname, '../../manuscripts'); fs.mkdirSync(out, { recursive: true });
const NOD = { 1: 'a tiny rock climber on a far cliff', 2: 'a toy sailboat', 3: 'a tiny tent', 4: 'a sunflower', 5: 'a small dark storm cloud', 6: 'a tiny bicycle', 7: 'a tiny treehouse', 8: 'a soup pot', 9: 'a geocache box', 10: 'a red sled', 11: 'a diver’s mask', 12: 'a yellow raft', 13: 'a string of lights', 14: 'a tiny big wheel', 15: 'Bolt the robot', 16: 'a rolled yoga mat', 17: 'a tiny trumpet', 18: 'a bottle rocket', 19: 'a kite', 20: 'a stick fort' };
const CLUES = ['ladybug', 'snail', 'mitten', 'door', 'hat', 'moon', 'number', 'acorn', 'otters'];
const byN = {}; for (const [k, s] of Object.entries(S)) byN[s[2]] = k;
const curly = t => { let open = true; return t.replace(/'(?=[A-Z]{2})/g, '‘').replace(/'/g, '’').replace(/"/g, () => (open = !open) ? '”' : '“'); };
const books = [];
for (const f of ['a.txt', 'b.txt', 'c.txt', 'd.txt', 'e.txt']) {
  let b = null, sp = null;
  for (const raw of fs.readFileSync(path.join(__dirname, f), 'utf8').split('\n')) {
    const l = raw.trimEnd(); if (!l) continue;
    let m;
    if ((m = l.match(/^=== (\d+) \| (.*)$/))) { b = { n: +m[1], when: m[2], eggs: [], spreads: [] }; books.push(b); }
    else if ((m = l.match(/^humans: (.*)$/))) b.humans = m[1];
    else if ((m = l.match(/^cast: (.*)$/))) b.cast = m[1];
    else if ((m = l.match(/^clue: (.*)$/))) b.clue = m[1];
    else if ((m = l.match(/^egg ([^:]+): (.*)$/))) b.eggs.push([m[1], m[2]]);
    else if (l[0] === '@') { sp = { word: l.slice(1).trim(), lines: [], pic: '', place: '' }; b.spreads.push(sp); }
    else if (l[0] === '>') { const [pic, place] = l.slice(1).split('| words:'); sp.pic = pic.trim(); sp.place = (place || '').trim(); }
    else sp.lines.push(l);
  }
}
books.sort((a, b) => a.n - b.n);
for (const b of books) { for (const s of b.spreads) { s.lines = curly(s.lines.join('\n')).split('\n'); s.pic = s.pic.replace(/'/g, '’'); } b.eggs = b.eggs.map(([k, v]) => [k, v.replace(/'/g, '’')]); }
const syl = l => { let n = 0; for (const w of l.toLowerCase().replace(/[^a-z’' -]/g, '').split(/[\s-]+/)) { if (!w) continue; const x = w.replace(/[’']s$|[’']/g, ''); const m = x.replace(/e$/, '').match(/[aeiouy]+/g); n += Math.max(1, m ? m.length : 0); } return n; };
const MOON = ['new moon (a dark disc you can only just see)', 'thin waxing crescent', 'first quarter (right half lit)', 'waxing gibbous', 'full moon', 'waning gibbous', 'last quarter (left half lit)', 'thin waning crescent'];
let index = `# The Psy-Ents, version 3: the manuscripts\n\nThe final words of version 3 (Jim, 2026-12-23). Science words are in **bold**. A pretend power in use is marked ✦ and set in bold italics. Picture notes are in *italics* and say where the verse sits on the spread. The words come from [the version 3 word table](../words.md).\n\n| # | Title | Discipline | Sub-discipline | Words | Science words |\n| --- | --- | --- | --- | --- | --- |\n`;
let total = 0, all = [], warn = 0;
const W = (...a) => { warn++; console.log(...a); };
if (books.length !== 20) W('BOOK COUNT', books.length);
for (const b of books) {
  const k = byN[b.n], s0 = S[k]; b.title = `The Psy-Ents ${s0[3]}!`; b.discipline = D[s0[0]]; b.sub = s0[1];
  b.slug = String(b.n).padStart(2, '0') + '-' + s0[3].toLowerCase().replace(/[^a-z]+/g, '-');
  const plain = b.spreads.flatMap(s => s.lines).join(' ').replace(/[*~]/g, '');
  b.words = plain.split(/\s+/).length; total += b.words;
  const topics = b.spreads.map(s => s.word).filter(Boolean); all.push(...topics);
  const planWords = [...s0[4], ...B[k]];
  if (b.spreads.length !== 12 || topics.length !== 10 || b.spreads[0].word || b.spreads[11].word) W('BAD SHAPE', b.n);
  if ([...topics].sort().join('|') !== [...planWords].sort().join('|')) W('WORDS differ from table', b.n, topics.filter(t => !planWords.includes(t)).join(','), '/', planWords.filter(t => !topics.includes(t)).join(','));
  if (b.eggs.length !== 8) W('EGGS', b.n, b.eggs.length);
  if (!CLUES.includes(b.clue)) W('CLUE', b.n, b.clue);
  const ents = [...b.cast.matchAll(/(?:with )?((?:Miss |Mr )?[A-Z][a-z]+) \(([^)]+)\)/g)].map(m => [m[1], m[2]]);
  const used = b.spreads.flatMap(s => s.lines).join(' ').match(/.{0,26}~[^~]+~.{0,16}/g) || []; // the ent's name sits just outside the mark
  for (const [name] of ents) { const short = name.replace(/^(Miss|Mr) /, ''); if (!used.some(u => u.includes(short))) W('POWER NOT USED', b.n, name); }
  let md = `# ${b.title}\n\nBook ${b.n} of ${books.length}, version 3. ${b.when}. ${b.words} words, 12 spreads (24 pages). **${b.discipline}: ${b.sub}.**\n\n- **Humans:** ${b.humans}\n- **Psy-Ents:** ${ents.map(([n, p]) => `${n} ${p}`).join('. ')}.\n`;
  b.spreads.forEach((s, i) => {
    if (s.word) {
      const stem = s.word.split(' ')[0].slice(0, 4).toLowerCase();
      if (!s.lines.some(l => /\*/.test(l) && l.toLowerCase().includes(stem))) W('WORD NOT MARKED', b.n, i + 1, s.word);
      const o = owner[s.word]; s.sub = S[o][1]; s.discipline = D[S[o][0]];
      if (o !== k) s.nod = `${NOD[S[o][2]]} (from ${S[o][3]}, the ${S[o][1].toLowerCase()} book)`;
    }
    if (!s.place) W('NO WORDS PLACE', b.n, i + 1);
    if (s.lines.length !== (i === 0 || i === 11 ? 6 : 4)) W('LINES', b.n, i + 1, s.lines.length);
    s.lines.forEach(l => { const n = syl(l.replace(/[*~]/g, '')); if (n < 7 || n > 9) W(`syl ${n} b${b.n} s${i + 1}: ${l}`); });
    md += `\n## Spread ${i + 1} (pages ${2 * i + 1} and ${2 * i + 2})${s.word ? ': ' + s.word + ' (' + s.sub + ')' : i ? ': the ending' : ': the beginning'}\n\n` + s.lines.map(l => l.replace(/\*([^*]+)\*/g, '**$1**').replace(/~([^~]+)~/g, '***✦ $1***')).join('  \n') + `\n\n*Picture: ${s.pic} Verse: ${s.place}.*\n` + (s.nod ? `\n*Hidden crossover: ${s.nod}.*\n` : '');
  });
  b.moon = MOON[(b.n + 6) % 8];
  md += `\n## Meet the Psy-Ents page\n\n- **Real science:** ${topics.join(', ')}.\n- **Just for fun:** ${ents.map(([n, p]) => `${n} ${p}`).join('. ')}.\n- **The clue:** a small picture of the ${b.clue === 'otters' ? 'two otters' : b.clue === 'number' ? 'book’s number' : b.clue} sits in a corner of this page, with no words about it.\n`;
  md += `\n## Hidden in the pictures\n\nThe words never mention these. Each is drawn at least twice its version 2 size.\n\n` + b.eggs.map(([k2, v]) => `- **The ${k2}:** ${v}.`).join('\n') + `\n- **The moon:** ${b.moon}.\n- **Dot the ladybug:** once on every spread, somewhere new each time.\n- **Crossovers:** ${b.spreads.filter(s => s.nod).length}, listed under their spreads above.\n`;
  fs.writeFileSync(path.join(out, b.slug + '.md'), md);
  index += `| ${b.n} | [${b.title}](${b.slug}.md) | ${b.discipline} | ${b.sub} | ${b.words} | ${topics.join(', ')} |\n`;
}
const clueCount = {}; books.forEach(b => clueCount[b.clue] = (clueCount[b.clue] || 0) + 1);
for (const c of CLUES) if (!clueCount[c]) W('CLUE NEVER USED', c);
index += `\nTotal: ${total} words, ${all.length} science words, ${new Set(all).size} different.\n\nThe verse text files and the script that builds these pages and checks them against the word table are in [the version 3 tools](../tools/README.md).\n`;
fs.writeFileSync(path.join(out, 'README.md'), index);
fs.writeFileSync(path.join(out, 'books.json'), JSON.stringify(books, null, 1));
console.log('books', books.length, 'words', total, 'science words', all.length, 'distinct', new Set(all).size, 'warnings', warn);
