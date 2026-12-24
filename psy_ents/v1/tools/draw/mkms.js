const fs=require('fs'),path=require('path');
const books=[...require('./books1.js'),...require('./books2.js')];
const out=process.argv[2]; fs.mkdirSync(out,{recursive:true});
const powers=c=>[...c.matchAll(/\(([^)]+)\)/g)].map(m=>m[1]);
const syl=l=>{let n=0;for(const w of l.toLowerCase().replace(/[^a-z’' -]/g,'').split(/[\s-]+/)){if(!w)continue;let x=w.replace(/[’']s$|[’']/g,'');let m=x.replace(/e$/,'').match(/[aeiouy]+/g);n+=Math.max(1,m?m.length:0);}return n;};
let index='# The Psy-Ents: the manuscripts\n\nDraft 1. Words only. Science words are in **bold**. Picture notes are in *italics*.\n\n| # | Title | Words | Science words |\n| --- | --- | --- | --- |\n';
let all=[],total=0;
for(const b of books){
  const slug=String(b.n).padStart(2,'0')+'-'+b.title.toLowerCase().replace(/[^a-z]+/g,'-').replace(/^the-psy-ents-|-$/g,'');
  const words=b.spreads.flatMap(s=>s[1]).join(' ').replace(/\*/g,'').split(/\s+/).length; total+=words;
  const topics=b.spreads.map(s=>s[0]).filter(Boolean); all.push(...topics);
  if(b.spreads.length!==12||topics.length!==10) console.log('BAD SHAPE',b.n);
  let md=`# ${b.title}\n\nBook ${b.n} of ${books.length}. ${b.when}. ${words} words, 12 spreads (24 pages).\n\n- **Humans:** ${b.humans}\n- **Psy-Ents:** ${b.cast}\n`;
  b.spreads.forEach((s,i)=>{
    if(s[0]){const stem=s[0].split(' ')[0].slice(0,4).toLowerCase(); if(!s[1].some(l=>/\*/.test(l)&&l.toLowerCase().includes(stem))) console.log('WORD NOT MARKED',b.n,i+1,s[0]);}
    s[1].forEach(l=>{const n=syl(l); if(n<7||n>9) console.log(`syl ${n} b${b.n} s${i+1}: ${l}`);});
    md+=`\n## Spread ${i+1} (pages ${2*i+1} and ${2*i+2})${s[0]?': '+s[0]:i?': the day ends':': the day begins'}\n\n`+s[1].map(l=>l.replace(/\*([^*]+)\*/g,'**$1**')).join('  \n')+`\n\n*Picture: ${s[2]}*\n`;
  });
  md+=`\n## Real or pretend? (on the last spread)\n\n- **Real science:** ${topics.join(', ')}.\n- **Just pretend:** ${powers(b.cast).join(', ')}.\n`;
  fs.writeFileSync(path.join(out,slug+'.md'),md);
  index+=`| ${b.n} | [${b.title}](${slug}.md) | ${words} | ${topics.join(', ')} |\n`;
}
index+=`\nTotal: ${total} words, ${all.length} science words, ${new Set(all).size} different.\n`;
fs.writeFileSync(path.join(out,'README.md'),index);
console.log(total,all.length,new Set(all).size);
