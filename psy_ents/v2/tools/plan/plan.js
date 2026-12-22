const fs = require('fs');
const v1 = [...require('../../../v1/tools/draw/books1.js'), ...require('../../../v1/tools/draw/books2.js')];
const v1words = new Map(); v1.forEach(b => b.spreads.forEach(s => { if (s[0]) v1words.set(s[0], b.n); }));
const D = { PHY: 'Physics', MEC: 'Mechanical', MAT: 'Math', BOD: 'Human body', PLA: 'Plants', ANI: 'Animals', ECO: 'Ecology', EAR: 'Earth and weather', GEO: 'Geology', CHE: 'Chemistry', AST: 'Astronomy', COM: 'Computers', ELE: 'Electricity', LIG: 'Light', MKG: 'Making', TIN: 'Tiny life' };
const B = [
  { n: 1, t: 'Go Climbing', d: 'PHY', five: ['gravity', 'friction', 'tension', 'force', 'momentum'], o: [['pulley', 'MEC'], ['elastic', 'MKG'], ['fossil', 'GEO'], ['sweat', 'BOD'], ['shadow', 'LIG']],
    want: 'Kate\'s kite is stuck on a ledge high up the rock wall. She wants it back.', snag: 'The wall is tall, her hands are slippery and the sun is leaving the wall.',
    steps: ['force: Ben gives her a push to start. A push or a pull is a force.', 'gravity: the kite will not fall down by itself, and Kate feels the pull on every step.', 'friction: her rough shoes grip the rock.', 'sweat: her hands get wet and slip. Chalk dries them.', 'shadow: the wall slides into shade and the next hold hides in the dark.', 'fossil: her fingers find a hold shaped like a shell. A surprise, halfway up.', 'momentum: she slips. Once she is moving she keeps moving.', 'tension: the rope goes tight and holds her (the Psy-Ents "catch" her too, not needed).', 'elastic: the rope stretches, so the stop is soft.', 'pulley: she grabs the kite and Ben lowers them both through the top ring.'],
    pay: 'The kite flies again, and this time Kate holds the string tight.' },
  { n: 2, t: 'Go Swimming', d: 'BOD', five: ['lungs', 'heart', 'muscle', 'skin', 'shiver'], o: [['float', 'PHY'], ['gills', 'ANI'], ['reflection', 'LIG'], ['evaporation', 'EAR'], ['sand', 'GEO']],
    want: 'Sam\'s toy boat has drifted to the middle of the pond. He wants to fetch it himself.', snag: 'Sam has never swum past where his feet touch.',
    steps: ['sand: he stands on the little beach. Sand is tiny bits of rock.', 'skin: the cold water gives him goosebumps.', 'shiver: his body shakes to make heat.', 'lungs: Lou shows him a big breath. His chest fills like two bags.', 'float: he lies back and the water holds him up.', 'muscle: kick, kick. His leg muscles push him along.', 'gills: a fish swims by and never comes up for air. Sam has to.', 'heart: thump, thump. It beats fast when you work hard or feel brave.', 'reflection: at the boat he sees a second Sam in the still water, smiling.', 'evaporation: back on the bank the sun dries him. The water went into the air.'],
    pay: 'Sam swims the boat home, and asks to go again.' },
  { n: 3, t: 'Go Camping', d: 'AST', five: ['rotation', 'star', 'planet', 'moon phases', 'galaxy'], o: [['burning', 'CHE'], ['sound', 'PHY'], ['nocturnal', 'ANI'], ['crater', 'GEO'], ['lens', 'LIG']],
    want: 'June cannot sleep. She wants to know what is out there in the dark.', snag: 'The fire is dying, and something went "hoo".',
    steps: ['burning: the fire turns wood into light, heat and ash, and it is nearly out.', 'rotation: why is it dark at all? The Earth has turned away from the Sun.', 'sound: "hoo!" A sound is a shake in the air.', 'nocturnal: it is only an owl. Some animals are up all night.', 'star: now June looks up. Each dot is a far-off sun.', 'planet: one light does not twinkle. That one is a planet.', 'moon phases: the Moon is a thin smile tonight. Its shape changes through the month.', 'lens: Max\'s telescope has a curved glass that makes far things big.', 'crater: through it, the Moon is covered in round dents where rocks hit.', 'galaxy: the milky stripe across the sky is our galaxy.'],
    pay: 'June is not scared any more. She falls asleep counting stars.' },
  { n: 4, t: 'Plant a Garden', d: 'PLA', five: ['seed', 'root', 'photosynthesis', 'pollination', 'fruit'], o: [['soil', 'GEO'], ['wedge', 'MEC'], ['dew', 'EAR'], ['symmetry', 'MAT'], ['compost', 'ECO']],
    want: 'Rose wants to grow a sunflower taller than she is.', snag: 'She planted a seed days ago and nothing has come up. She wants to dig it up and look.',
    steps: ['seed: a baby plant is asleep inside, with its lunch packed.', 'soil: crumbled rock mixed with old leaves. It holds the water.', 'wedge: the trowel\'s thin edge splits the ground for the next row.', 'dew: every morning the leaves are wet, with no rain.', 'root: Pip shrinks and looks. Down in the dark the seed has grown roots first.', 'photosynthesis: the first leaves make food from sunlight.', 'symmetry: the flower opens, the same on both sides.', 'pollination: a bee carries yellow dust from flower to flower.', 'fruit: the flower head fills with new seeds.', 'compost: the old stalk goes on the heap and turns into new soil.'],
    pay: 'Miss Willow\'s time-peek shows the summer: the sunflower is far taller than Rose. She saves one seed for next year.' },
  { n: 5, t: 'Go Storm Chasing', d: 'EAR', five: ['forecast', 'wind', 'temperature', 'condensation', 'water cycle'], o: [['instinct', 'ANI'], ['waterproof', 'MKG'], ['lightning', 'ELE'], ['speed of sound', 'PHY'], ['spectrum', 'LIG']],
    want: 'Jack and May have a picnic laid out on the hill.', snag: 'A tall dark cloud is coming. Do they have time to eat?',
    steps: ['forecast: May reads the sky. Tall dark clouds mean rain is coming.', 'wind: the napkins fly. Wind is moving air.', 'temperature: the air turns cool. Temperature is how hot or cold.', 'instinct: the birds go quiet and the ants hurry home. They just know.', 'condensation: Pip visits the cloud. It is made of tiny drops.', 'water cycle: the drops fall, run to the stream, and rise again.', 'waterproof: they pull a tarp over the food. Water cannot get through.', 'lightning: a giant spark jumps, far away.', 'speed of sound: flash, then count. One, two, three, boom. The storm is still far.', 'spectrum: the rain passes and a rainbow unpacks the sunlight.'],
    pay: 'The picnic is dry under the tarp. They eat under the rainbow.' },
  { n: 6, t: 'Go Biking', d: 'MEC', five: ['chain', 'wheel and axle', 'gear', 'ramp', 'lever'], o: [['rust', 'CHE'], ['energy', 'PHY'], ['brain', 'BOD'], ['speed', 'MAT'], ['generator', 'ELE']],
    want: 'Bea wants to ride to the top of Windmill Hill to watch the sunset.', snag: 'Her bike is the old one from the shed, and the hill is steep.',
    steps: ['rust: the old bike is orange and squeaky. Air and water turn iron to rust.', 'chain: a drop of oil, and the chain links pull the back wheel round.', 'wheel and axle: each wheel turns on a rod through its middle.', 'gear: Finn shows her the small gear for hills.', 'energy: halfway up she is empty. A snack puts the go back in.', 'ramp: the path zigzags. A long gentle slope is easier than a short steep one.', 'brain: a squirrel! Her brain tells her hands "brake" in a blink.', 'lever: one small squeeze on the brake lever makes a strong grip.', 'speed: at the top they made it with time to spare. Speed is how far in how much time.', 'generator: riding home in the dusk, her spinning wheel powers the lamp.'],
    pay: 'They watch the sun set from the top, and Bea\'s own legs light the way home.' },
  { n: 7, t: 'Build a Treehouse', d: 'MAT', five: ['measure', 'fraction', 'angle', 'triangle', 'pattern'], o: [['design', 'MKG'], ['recycle', 'ECO'], ['screw', 'MEC'], ['balance', 'PHY'], ['circuit', 'ELE']],
    want: 'Nell and Cole want a lookout in the big tree, to watch the birds without scaring them.', snag: 'Their first try wobbles and a board is the wrong size.',
    steps: ['design: plan, try, improve. They draw it first.', 'recycle: the boards come from Gramps\'s old shed.', 'measure: the tape says how long. Now nothing is cut wrong.', 'fraction: one board cut in two equal parts. Each part is a half.', 'angle: how wide a corner opens. A square corner sits flat.', 'screw: a ramp wound round a stick. It holds tighter than a nail.', 'balance: a marble rolls across the floor. One side is too low.', 'triangle: one slanted board, and the wobble is gone.', 'pattern: the roof goes on: long, short, long, short.', 'circuit: at dusk a string of lights goes on. Power runs in a loop.'],
    pay: 'From the lookout they watch the birds come home to roost.' },
  { n: 8, t: 'Cook Dinner', d: 'CHE', five: ['mixture', 'dissolve', 'gas', 'acid', 'reaction'], o: [['volume', 'MAT'], ['microbe', 'TIN'], ['heat', 'PHY'], ['mineral', 'GEO'], ['senses', 'BOD']],
    want: 'It is Gran\'s birthday. Tess and Ray are cooking her dinner outside, with bread on sticks.', snag: 'The bread dough just sits there. It will not rise.',
    steps: ['volume: two cups of flour, one of water. Volume is how much space something fills.', 'mixture: peas and beans go in the soup. You can still pick them out.', 'dissolve: the sugar goes into warm water and hides.', 'microbe: Reed hears the yeast. "We are alive, but we are cold and hungry!"', 'heat: they move the bowl near the fire. Heat moves from hot things to cool ones.', 'gas: the fed, warm yeast puff out bubbles and the dough rises.', 'mineral: a pinch of salt. Salt is a mineral, a tiny rock you can eat.', 'acid: Ray licks a lemon. Sour foods have acid.', 'reaction: baking soda into the lemonade. Fizz! Two things made a new one.', 'senses: it smells, crunches and steams. Five senses say dinner is ready.'],
    pay: 'Gran arrives to warm bread and fizzy lemonade. The peels go on the compost.' },
  { n: 9, t: 'Go Treasure Hunting', d: 'COM', five: ['algorithm', 'code', 'bug', 'sensor', 'binary'], o: [['map', 'EAR'], ['grid', 'MAT'], ['magnet', 'PHY'], ['battery', 'ELE'], ['satellite', 'AST']],
    want: 'Jo and Kai want to find the box their grandpa hid when he was a boy.', snag: 'The map blows away, and their robot Bolt goes the wrong way.',
    steps: ['map: a picture of the ground from above. Maple flies up to compare.', 'grid: squares with names. The X is in C-1.', 'magnet: the compass needle is a magnet that points north.', 'algorithm: clue three is steps in order: ten steps, turn left, hop the log.', 'code: Jo types the steps so Bolt can follow them.', 'bug: Bolt turns right, not left. One slip in the code.', 'sensor: Bolt stops before a rock. A sensor is a robot\'s eye.', 'battery: Bolt slows and stops. Its stored power has run out.', 'binary: a new battery, and Bolt\'s lights blink on, off, on. Two signals are all it needs.', 'satellite: Kai\'s watch asks a satellite where they are. Nearly there.'],
    pay: 'The treasure is the box, and inside is Grandpa\'s old compass and a note: "Look up." The view.' },
  { n: 10, t: 'Go Sledding', d: 'ANI', five: ['tracks', 'camouflage', 'adaptation', 'migration', 'hibernation'], o: [['insulation', 'PHY'], ['crystal', 'GEO'], ['static', 'ELE'], ['melt and freeze', 'CHE'], ['seasons', 'AST']],
    want: 'Hope and Dean find a baby hare alone on the sledding hill. They want to get it home before dark.', snag: 'Home is far down the valley, and the snow hides everything.',
    steps: ['tracks: footprints in the snow tell who went where. They follow the big hare\'s.', 'camouflage: the baby is white on white. They nearly lose it.', 'insulation: Hope tucks it in her fluffy coat. Fluff holds heat in.', 'crystal: Burr slows a snowflake. Six arms, every one.', 'static: Dean pulls off his wool hat and his hair stands up. Zap!', 'melt and freeze: the sled is slow, so they wet the track and let it freeze. Fast!', 'adaptation: the hares\' big feet are snowshoes. Their bodies fit the snow.', 'migration: geese fly over in a V, going south. It is getting late.', 'hibernation: the tracks pass a den. A bear is asleep for the winter. Go round, softly.', 'seasons: the sun sets early. The Earth leans, so winter days are short.'],
    pay: 'At the bottom of the last hill the mother hare is waiting. Tread softly: the woods are asleep.' },
  { n: 11, t: 'Go Scuba Diving', d: 'ECO', five: ['coral', 'habitat', 'food chain', 'symbiosis', 'pollution'], o: [['oxygen', 'CHE'], ['pressure', 'PHY'], ['valve', 'MEC'], ['refraction', 'LIG'], ['school', 'ANI']],
    want: 'Lin and Gus want to see a sea turtle. Ana, their guide, saw one here last week.', snag: 'The reef is busy and big, and there is no turtle anywhere.',
    steps: ['oxygen: the tank holds air. Oxygen is the part bodies need.', 'pressure: deeper down, the water squeezes. Kelp feels it too.', 'valve: Pip shrinks into the mouthpiece. A little gate lets air go one way.', 'refraction: through the mask everything looks bigger and closer. Water bends light.', 'coral: the rocky garden is alive. Coral is tiny animals that build a wall.', 'habitat: every crack is somebody\'s home.', 'school: a hundred fish turn as one. Together they are safer.', 'food chain: small fish eat the green fuzz, big fish eat small fish. Turtles eat jellyfish.', 'symbiosis: a clownfish and its anemone help each other.', 'pollution: a plastic bag drifts by, looking just like a jellyfish. Lin grabs it.'],
    pay: 'Out from behind the bag swims the turtle. It would have eaten it. The bag goes home in the boat.' },
  { n: 12, t: 'Raft the Canyon', d: 'GEO', five: ['canyon', 'rock', 'erosion', 'layers', 'sediment'], o: [['current', 'EAR'], ['echo', 'PHY'], ['predator', 'ECO'], ['traits', 'ANI'], ['distance', 'MAT']],
    want: 'Two children and their mom are rafting down the canyon to Dad\'s camp with his birthday cake.', snag: 'They must get there before dark, and the river has ideas of its own.',
    steps: ['canyon: tall walls on both sides. The river cut this, a little each day.', 'current: nobody is paddling, yet the raft moves. The river carries it.', 'rock: bump! Rocks are the hard stuff the Earth is made of. Steer round.', 'erosion: the water rubs the rock away, grain by grain.', 'layers: the walls are striped like a cake. The oldest stripe is at the bottom.', 'sediment: a side creek turns the water brown with sand and mud.', 'echo: "Hello!" The canyon says it back. Sound bounces off the walls.', 'predator: an osprey dives for a fish. A predator hunts its food.', 'traits: otter pups on the bank look just like their mother.', 'distance: mile post 9 of 10. Distance is how far. One mile to go.'],
    pay: 'They float into camp at sunset. The cake, safe in its dry bag, has stripes like the canyon.' },
];
require('./patch16.js')(B);
// checks
const seen = new Map(); let bad = 0;
for (const b of B) { const ws = [...b.five, ...b.o.map(x => x[0])]; if (ws.length !== 10 || b.steps.length !== 10) { console.log('COUNT', b.n); bad++; }
  for (const w of ws) { if (seen.has(w)) { console.log('DUP', w, b.n, seen.get(w)); bad++; } seen.set(w, b.n); }
  const od = b.o.map(x => x[1]); if (new Set(od).size !== 5 || od.includes(b.d)) { console.log('DISC', b.n); bad++; }
  for (const w of ws) if (!b.steps.some(s => s.startsWith(w + ':'))) { console.log('STEP', b.n, w); bad++; } }
if (new Set(B.map(b => b.d)).size !== 16) { console.log('TARGET DUP'); bad++; }
const all = [...seen.keys()], fresh = all.filter(w => !v1words.has(w)), bench = [...v1words.keys()].filter(w => !seen.has(w));
const moved = all.filter(w => v1words.has(w) && v1words.get(w) !== seen.get(w));
console.log('words', all.length, 'new', fresh.length, 'bench', bench.length, 'moved', moved.length, 'bad', bad);
const tagOf = new Map(); B.forEach(b => { b.five.forEach(w => tagOf.set(w, b.d)); b.o.forEach(([w, d]) => tagOf.set(w, d)); });
const byD = {}; all.forEach(w => (byD[tagOf.get(w)] = byD[tagOf.get(w)] || []).push(w));
const v1t = n => v1[n - 1].title.replace('The Psy-Ents ', '').replace('!', '');
const NOD={1:'a tiny rock climber on a far cliff',2:'a swimmer in goggles and a swim ring',3:'a little tent with a telescope beside it',4:'a watering can and a sunflower',5:'a weather vane under one small rain cloud',6:'a bicycle leaning on something',7:'a treehouse in a far tree',8:'a cooking pot with bread on a stick',9:'a little cache box with a logbook',10:'a sled',11:'a diving mask and flippers',12:'a tiny raft with a paddle',13:'a string of colored lights',14:'a tiny Ferris wheel',15:'a toolbox with a wrench',16:'a child in tree pose'};
const lead={};B.forEach(b=>lead[b.d]=b);
let nx=0;const rows=B.map(b=>'| '+b.n+'. '+b.t+' | '+b.o.map(([w,d])=>{if(lead[d]){nx++;return w+': '+NOD[lead[d].n]+' ('+lead[d].t+')';}return w+': none ('+D[d]+' leads no book)';}).join('<br>')+' |').join('\n');
const cross=`### The crossover egg

Jim's idea: "Any page that is not the core discipline could have something hidden from the book's story that has that discipline as its core discipline." A physics page in Go Swimming hides a rock climber, because Go Climbing is the physics book.

Each book has one fixed nod that the other books borrow:

| Book | Its discipline | Its nod |
| --- | --- | --- |
${B.map(b=>'| '+b.n+'. '+b.t+' | '+D[b.d]+' | '+NOD[b.n]+' |').join('\n')}

Where each nod hides (${nx} in all):

| Book | Word: hidden nod |
| --- | --- |
${rows}

Every discipline now has a book, so every spread outside a book's own discipline carries a nod.
`;
let md = `# The Psy-Ents version 2: plan

Draft 2 of the plan, 2026-12-22. For Jim to check before any version 2 story is written. Version 1 stays as it is under \`v1/\`.

## Jim's rules for version 2

- **One discipline leads each book.** "5 of one discipline and 1 each of 5 other disciplines." A maximum of 5 words from any discipline in a book. So every book has a target discipline.
- **Normal activities.** "I want the adventures to be normal activities that most kids could actually try."
- **Book 12 is Raft the Canyon,** and it brings in geology.
- **Every discipline has a book.** That adds Decorate the House (electricity, "like a christmas time"), Go to a Carnival (light, "maybe there is a mirror house"), Build a Robot (making) and Do Yoga in a Meadow (tiny life).
- **Go Geocaching replaces Go Treasure Hunting.** "We don't need a tablet or computer in the actual story. Let's focus on the concepts of algorithms, cryptography, etc."
- **A real story in every book.** The spreads follow one another.
- **Easter eggs** in the art of every book, never explained, including "two otters in every book. One that is easy to find and one that is super hard. It is the otter half of the puzzle."
- Everything from version 1 still holds: ages 3 to 5, rhyming iambic verse, one word per spread, powers are pretend and clearly marked, nothing indoors, nothing scary, children lead and grown-ups only guide.

## Discipline for each book

Sixteen books, sixteen disciplines, one each. Jim: "Let's make sure every discipline has a book." Books 13 to 16 are new, and book 9 changes from Go Treasure Hunting to Go Geocaching ("that isn't a real activity kids do"). Jim picked all five.

| Book | Target discipline (5 words) | The 5 others (1 word each) |
| --- | --- | --- |
${B.map(b => `| ${b.n}. ${b.t} | **${D[b.d]}** | ${b.o.map(x => D[x[1]]).join(', ')} |`).join('\n')}

## The words, book by book

**Bold** marks a word that is new in version 2. *(from N)* marks a word that moved from another book.

| Book | 5 target words | 5 other words |
| --- | --- | --- |
${B.map(b => { const f = w => (v1words.has(w) ? w : `**${w}**`) + (v1words.has(w) && v1words.get(w) !== b.n ? ` *(from ${v1words.get(w)})*` : ''); return `| ${b.n}. ${b.t} (${D[b.d]}) | ${b.five.map(f).join(', ')} | ${b.o.map(x => f(x[0]) + ' (' + D[x[1]] + ')').join(', ')} |`; }).join('\n')}

Totals: ${all.length} words. ${all.length - fresh.length} are kept from version 1 (${moved.length} of them in a different book) and ${fresh.length} are new.

### Words by discipline

| Discipline | Count | Words |
| --- | --- | --- |
${Object.keys(D).map(k => `| ${D[k]} | ${(byD[k] || []).length} | ${(byD[k] || []).join(', ')} |`).join('\n')}

Geology now has ${byD.GEO.length} words in ${new Set(byD.GEO.map(w => seen.get(w))).size} books.

### Version 1 words left on the bench

The 5 plus 5 rule leaves no room for these ${bench.length} words. They are kept as a reserve for later books:

${bench.map(w => `${w} (was in ${v1t(v1words.get(w))})`).join(', ')}.

## The story of each book

Every book has the same bones: a **want** on the first spread, a **snag**, ten steps that each need one science word, and a **payoff** on the last spread. The Psy-Ents help in secret, and the humans never know.

${B.map(b => `### ${b.n}. The Psy-Ents ${b.t}! (${D[b.d]})

- **Want:** ${b.want}
- **Snag:** ${b.snag}
${b.steps.map((s, i) => { const k = s.indexOf(':'); return `${i + 1}. **${s.slice(0, k)}**${s.slice(k)}`; }).join('\n')}
- **Payoff:** ${b.pay}
`).join('\n')}
## Easter eggs

Ten Easter eggs hidden in the art (the otters count as one, in two halves). The words never mention them.

| Easter egg | Where | The rule |
| --- | --- | --- |
| **The easy otter** | Once in every book | In plain view, doing what the children do (climbing, paddling, sledding on its belly). |
| **The hard otter** | Once in every book | Very small or mostly hidden: two ears behind a rock, a tail in the reeds, a shape in a cloud. "The otter half of the puzzle." |
| **Dot the ladybug** | Every spread | One tiny ladybug, somewhere new each time. |
| **The snail's long trip** | Once per book | A snail with a tiny flag, a little further along in each book. In book 16 it arrives. |
| **The lost red mitten** | Once per book | A single red mitten somewhere silly: on a branch, on a fish, on the robot. In Go Sledding a child finds it. |
| **The book's number** | Once per book | The book's own number as a count: 3 birds on a wire in book 3, 7 stones in book 7. |
| **The squirrel's acorn** | Once per book | A squirrel hides the same acorn in every book. The last page of book 16 shows a small sprout. |
| **The moon** | Once per book | The moon is in the sky and its phase moves on one step per book, from new to full and back. |
| **A tiny door** | Once per book | A little round door at the foot of one tree or rock. Nobody says who lives there. |
| **The too-small hat** | Once per book | A tiny hat, worn by a different animal each time. |
| **The crossover** | On the spreads that are not the book's own discipline | Something from the book that owns that discipline hides in the background. See below. |

${cross}
In book 12 the otters are also in the story (the word "traits"). The two hidden otters there are extra ones.

The back cover of each book can carry one line, with no answers: "Can you find the two otters?"

## Questions for Jim

1. **Go Scuba Diving** and **Go Storm Chasing** are not things most children can try. Go Snorkeling and Watch a Storm would keep the same words. Rename them?
2. The carnival's mirror house is drawn as an open-air mirror maze, and the house is decorated from the outside, to keep "nothing indoors". Is that right?
3. Is the order of the books right, or should the new ones sit earlier?

## Order of work from here

1. Jim checks this plan.
2. Sixteen manuscripts in \`v2\`, each telling its story in rhyming verse.
3. The art, with the Easter eggs, then the PDFs.
`;
if(require.main===module)fs.writeFileSync(process.argv[2], md);
module.exports={B,D,NOD};
