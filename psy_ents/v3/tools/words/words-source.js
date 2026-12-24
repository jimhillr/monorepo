// Version 3 word table. Run: node words-source.js  (checks the rules and writes ../../words.md)
const fs = require('fs'), path = require('path');

const D = { P: 'Physical science', L: 'Life science', E: 'Earth and space', T: 'Technology and math' };
// code: [discipline, sub-discipline, book number, book, 5 home words, 5 away words]
const S = {
  FOR: ['P', 'Forces and motion', 1, 'Go Climbing', ['gravity', 'friction', 'momentum', 'tension', 'energy'], ['acceleration', 'inertia', 'balance', 'pressure', 'buoyancy']],
  SND: ['P', 'Sound and waves', 17, 'Start a Band', ['vibration', 'sound wave', 'pitch', 'decibel', 'speed of sound'], ['echo', 'amplify', 'sonar', 'frequency', 'soundproof']],
  LIG: ['P', 'Light', 14, 'Go to a Carnival', ['reflection', 'refraction', 'lens', 'spectrum', 'opaque'], ['transparent', 'prism', 'ultraviolet', 'reflector', 'bioluminescence']],
  ELE: ['P', 'Electricity', 13, 'Decorate the House', ['electricity', 'circuit', 'conductor', 'insulator', 'voltage'], ['static electricity', 'battery', 'generator', 'lightning', 'magnetism']],
  MAT: ['P', 'Matter', 8, 'Cook Dinner', ['atom', 'molecule', 'states of matter', 'dissolve', 'reaction'], ['density', 'surface tension', 'evaporation', 'mixture', 'corrosion']],
  BOD: ['L', 'Human body', 2, 'Go Swimming', ['lungs', 'heart', 'muscle', 'skeleton', 'reflex'], ['perspiration', 'eardrum', 'pupil', 'digestion', 'brain']],
  ANI: ['L', 'Animals', 10, 'Go Sledding', ['hibernation', 'migration', 'adaptation', 'camouflage', 'instinct'], ['nocturnal', 'predator', 'gills', 'metamorphosis', 'echolocation']],
  PLA: ['L', 'Plants', 4, 'Plant a Garden', ['germination', 'photosynthesis', 'pollination', 'chlorophyll', 'nutrients'], ['sap', 'evergreen', 'tree rings', 'deciduous', 'fiber']],
  TIN: ['L', 'Tiny life', 16, 'Do Yoga in a Meadow', ['cell', 'microbe', 'fungus', 'spore', 'lichen'], ['bacteria', 'yeast', 'algae', 'microscope', 'decompose']],
  ECO: ['L', 'Ecosystems', 11, 'Go Scuba Diving', ['ecosystem', 'habitat', 'food chain', 'symbiosis', 'coral reef'], ['compost', 'conservation', 'species', 'pollution', 'recycle']],
  SKY: ['E', 'Sky and stars', 3, 'Go Camping', ['constellation', 'planet', 'moon phases', 'galaxy', 'rotation'], ['orbit', 'north star', 'solstice', 'tides', 'sundial']],
  WEA: ['E', 'Weather', 5, 'Go Storm Chasing', ['forecast', 'water cycle', 'condensation', 'precipitation', 'humidity'], ['temperature', 'climate', 'frost', 'dew', 'wind chill']],
  ROC: ['E', 'Rocks and landforms', 12, 'Raft the Canyon', ['erosion', 'sediment', 'strata', 'mineral', 'crystal'], ['granite', 'fossil', 'ore', 'clay', 'topsoil']],
  SPA: ['E', 'Space travel', 18, 'Launch a Rocket', ['thrust', 'satellite', 'astronaut', 'fuel', 'weightless'], ['telescope', 'rover', 'spacesuit', 'space station', 'antenna']],
  AIR: ['E', 'Air and flight', 19, 'Fly a Kite', ['atmosphere', 'lift', 'drag', 'updraft', 'glide'], ['oxygen', 'carbon dioxide', 'parachute', 'streamlined', 'air pressure']],
  MAC: ['T', 'Machines', 6, 'Go Biking', ['gear', 'wheel and axle', 'lever', 'inclined plane', 'bearing'], ['pulley', 'wedge', 'crank', 'screw', 'spring']],
  MKG: ['T', 'Materials and making', 15, 'Build a Robot', ['blueprint', 'prototype', 'assembly', 'alloy', 'polymer'], ['flexible', 'ceramic', 'waterproof', 'insulation', 'adhesive']],
  COM: ['T', 'Computing', 9, 'Go Geocaching', ['algorithm', 'cipher', 'binary', 'coordinates', 'code'], ['loop', 'pixel', 'sensor', 'data', 'debug']],
  SHA: ['T', 'Shapes and measuring', 7, 'Build a Treehouse', ['measurement', 'fraction', 'angle', 'symmetry', 'estimate'], ['spiral', 'hexagon', 'diameter', 'graph', 'cylinder']],
  STR: ['T', 'Structures', 20, 'Build a Fort', ['foundation', 'beam', 'arch', 'brace', 'stability'], ['anchor', 'hinge', 'dome', 'truss', 'column']],
};
// borrowed words per book (home sub code -> 5 words borrowed from other sub-disciplines)
const B = {
  FOR: ['perspiration', 'bacteria', 'granite', 'pulley', 'anchor'],
  SND: ['eardrum', 'echolocation', 'carbon dioxide', 'loop', 'flexible'],
  LIG: ['pupil', 'amplify', 'pixel', 'diameter', 'parachute'],
  ELE: ['solstice', 'evergreen', 'conservation', 'prism', 'spiral'],
  MAT: ['digestion', 'yeast', 'temperature', 'ceramic', 'wedge'],
  BOD: ['buoyancy', 'ultraviolet', 'evaporation', 'tides', 'waterproof'],
  ANI: ['inertia', 'static electricity', 'frost', 'insulation', 'hexagon'],
  PLA: ['metamorphosis', 'compost', 'mixture', 'graph', 'topsoil'],
  TIN: ['balance', 'surface tension', 'dew', 'species', 'hinge'],
  ECO: ['pressure', 'gills', 'oxygen', 'spacesuit', 'sensor'],
  SKY: ['bioluminescence', 'nocturnal', 'decompose', 'telescope', 'dome'],
  WEA: ['lightning', 'antenna', 'data', 'pollution', 'density'],
  ROC: ['echo', 'predator', 'algae', 'adhesive', 'streamlined'],
  SPA: ['orbit', 'acceleration', 'recycle', 'cylinder', 'debug'],
  AIR: ['generator', 'frequency', 'fiber', 'crank', 'truss'],
  MAC: ['reflector', 'battery', 'brain', 'air pressure', 'climate'],
  MKG: ['sonar', 'rover', 'ore', 'microscope', 'spring'],
  COM: ['magnetism', 'north star', 'tree rings', 'transparent', 'fossil'],
  SHA: ['sundial', 'deciduous', 'corrosion', 'screw', 'column'],
  STR: ['soundproof', 'sap', 'space station', 'clay', 'wind chill'],
};

const owner = {}, errs = [];
for (const [k, s] of Object.entries(S)) for (const w of [...s[4], ...s[5]]) { if (owner[w]) errs.push('duplicate word ' + w); owner[w] = k; }
const used = {};
for (const [k, ws] of Object.entries(B)) {
  const subs = ws.map(w => { if (!owner[w]) errs.push(k + ': unknown ' + w); else if (!S[owner[w]][5].includes(w)) errs.push(k + ': ' + w + ' is a home word'); used[w] = (used[w] || 0) + 1; return owner[w]; });
  if (new Set(subs).size !== 5) errs.push(k + ': two words from one sub-discipline');
  if (subs.includes(k)) errs.push(k + ': borrows from itself');
  for (const d of Object.keys(D)) if (d !== S[k][0] && !subs.some(x => x && S[x][0] === d)) errs.push(k + ': nothing from ' + D[d]);
}
for (const s of Object.values(S)) for (const w of s[5]) if (used[w] !== 1) errs.push('away word ' + w + ' used ' + (used[w] || 0) + ' times');
if (Object.keys(owner).length !== 200) errs.push('word count ' + Object.keys(owner).length);
if (errs.length) { console.error(errs.join('\n')); process.exit(1); }

let md = '# The Psy-Ents, version 3 word table\n\nDraft 1, 2026-12-22. 20 books, 200 science words. Built by `words-source.js`, which also checks the rules.\n\n';
md += 'Rules: each book has 5 words from its own sub-discipline and 5 borrowed words. The borrowed words come from 5 different sub-disciplines and cover all three other disciplines. Every sub-discipline lends exactly 5 words, one each to 5 other books.\n\n';
for (const d of Object.keys(D)) {
  md += '## ' + D[d] + '\n\n| Book | Sub-discipline | Own words | Borrowed words (from) |\n| --- | --- | --- | --- |\n';
  for (const [k, s] of Object.entries(S)) if (s[0] === d)
    md += '| ' + s[2] + '. ' + s[3] + ' | ' + s[1] + ' | ' + s[4].join(', ') + ' | ' + B[k].map(w => w + ' (' + S[owner[w]][1] + ')').join(', ') + ' |\n';
  md += '\n';
}
module.exports = { D, S, B, owner };
if (require.main === module) { fs.writeFileSync(path.join(__dirname, '../../words.md'), md); console.log('ok, 200 words'); }
