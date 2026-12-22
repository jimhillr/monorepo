// applied inside plan.js before the checks: turns the 12-book plan into 16
module.exports = function (B) {
  const by = n => B.find(b => b.n === n);
  const set = (n, o, steps, extra) => { const b = by(n); b.o = o; b.steps = steps; Object.assign(b, extra || {}); };
  const S = (b, i, s) => { by(b).steps[i] = s; };
  // 1 climbing: shadow -> germ
  by(1).o = [['pulley', 'MEC'], ['elastic', 'MKG'], ['fossil', 'GEO'], ['sweat', 'BOD'], ['germ', 'TIN']];
  S(1, 4, 'germ: she scrapes a knuckle. A plaster keeps the germs out. Germs are living things too small to see.');
  by(1).snag = 'The wall is tall, her hands are slippery and she has never been so high.';
  // 2 swimming: reflection -> refraction
  by(2).o = [['float', 'PHY'], ['gills', 'ANI'], ['refraction', 'LIG'], ['evaporation', 'EAR'], ['sand', 'GEO']];
  S(2, 8, 'refraction: at the boat he looks down. His legs look short and bent. Water bends light.');
  // 3 camping
  set(3, [['burning', 'CHE'], ['nocturnal', 'ANI'], ['crater', 'GEO'], ['knot', 'MKG'], ['pine cone', 'PLA']], [
    'burning: the fire turns wood into light, heat and ash, and it is nearly out.',
    'pine cone: Max feeds it a pine cone. Each cone once held a pine tree\'s seeds.',
    'rotation: why is it dark at all? The Earth has turned away from the Sun.',
    'nocturnal: "Hoo!" It is only an owl. Some animals are up all night.',
    'knot: the wind flaps the tent. Max ties the rope with a knot that will not slip.',
    'star: now June looks up. Each dot is a far-off sun.',
    'planet: one light does not twinkle. That one is a planet.',
    'moon phases: the Moon is a thin smile tonight. Its shape changes through the month.',
    'crater: through Max\'s telescope the Moon is covered in round dents where rocks hit.',
    'galaxy: the milky stripe across the sky is our galaxy.']);
  // 4 garden: dew -> weave
  by(4).o = [['soil', 'GEO'], ['wedge', 'MEC'], ['weave', 'MKG'], ['symmetry', 'MAT'], ['compost', 'ECO']];
  S(4, 3, 'weave: they weave twigs over and under to make a tiny fence, so nobody steps on the seed.');
  // 5 storm: speed of sound -> data
  by(5).o = [['instinct', 'ANI'], ['waterproof', 'MKG'], ['lightning', 'ELE'], ['data', 'COM'], ['spectrum', 'LIG']];
  S(5, 8, 'data: flash, then count to the boom. First 5, then 3. May writes the numbers down. Data are facts you collect, and these say the storm is coming closer.');
  // 6 biking: energy -> reflector
  set(6, [['rust', 'CHE'], ['brain', 'BOD'], ['speed', 'MAT'], ['reflector', 'LIG'], ['generator', 'ELE']], [
    'rust: the old bike is orange and squeaky. Air and water turn iron to rust.',
    'chain: a drop of oil, and the chain links pull the back wheel round.',
    'wheel and axle: each wheel turns on a rod through its middle.',
    'gear: Finn shows her the small gear for hills.',
    'ramp: the path zigzags. A long gentle slope is easier than a short steep one.',
    'brain: a squirrel! Her brain tells her hands "brake" in a blink.',
    'lever: one small squeeze on the brake lever makes a strong grip.',
    'speed: at the top, with time to spare. Speed is how far in how much time.',
    'reflector: riding home at dusk, the red disc on her bike throws light back so others can see her.',
    'generator: and her spinning wheel powers the lamp.']);
  // 7 treehouse
  set(7, [['recycle', 'ECO'], ['rot', 'TIN'], ['tree rings', 'PLA'], ['screw', 'MEC'], ['nest', 'ANI']], [
    'recycle: the boards come from Gramps\'s old shed. Old things can be used again.',
    'rot: one board is soft and crumbly. Tiny living things are eating it. Not that one.',
    'tree rings: the stump by the shed has rings, one for each year. That tree was older than Gramps.',
    'measure: the tape says how long. Now nothing is cut wrong.',
    'fraction: one board cut in two equal parts. Each part is a half.',
    'angle: how wide a corner opens. A square corner sits flat.',
    'screw: a ramp wound round a stick. It holds tighter than a nail.',
    'triangle: the floor wobbles. One slanted board makes a triangle, and the wobble is gone.',
    'pattern: the roof goes on: long, short, long, short.',
    'nest: on the next branch a bird has built a home of twigs. They keep the lookout a little lower and very quiet.'],
    { snag: 'Their first try wobbles, one board is bad, and they are not the only builders in the tree.', pay: 'From the lookout they watch the eggs hatch, and the birds never mind them.' });
  // 8 cook: microbe -> yeast
  by(8).o = [['volume', 'MAT'], ['yeast', 'TIN'], ['heat', 'PHY'], ['mineral', 'GEO'], ['senses', 'BOD']];
  S(8, 3, 'yeast: Reed hears the yeast in the dough. "We are alive, but we are cold and hungry!" Yeast is a tiny living thing.');
  // 9 geocaching replaces treasure hunting
  Object.assign(by(9), { t: 'Go Geocaching', five: ['cipher', 'key', 'algorithm', 'bug', 'binary'],
    o: [['map', 'EAR'], ['grid', 'MAT'], ['magnet', 'PHY'], ['east', 'AST'], ['battery', 'ELE']],
    want: 'Jo and Kai want to find the geocache, a small box somebody hid in the park, and sign its logbook.',
    snag: 'The clue sheet is written in a secret code, and one wrong turn sends them the wrong way. There is no phone or screen in this story, only paper clues.',
    steps: ['map: a picture of the ground from above. Maple flies up to compare.',
      'grid: squares with names. The trail starts in B-2.',
      'cipher: the first clue is scrambled. Every letter has been swapped for another. That is a cipher, a secret code.',
      'key: the key is the secret that unlocks it: "move each letter one step back".',
      'algorithm: unscrambled, the clue is steps in order: ten steps, turn left, hop the log.',
      'bug: they turned right, not left. One wrong step is a bug. Go back and fix it.',
      'magnet: the next clue says "go north". The compass needle is a magnet that points north.',
      'east: then "go east". The Sun came up in the east this morning, over the pond.',
      'binary: the last clue is a row of pebbles, black and white. Two signs are enough to spell anything.',
      'battery: the box is deep in a hollow log. The flashlight runs on stored power.'],
    pay: 'They sign the logbook, take one small treasure and leave one for the next finder.' });
  // 10 sledding: crystal -> snowflake
  by(10).o = [['insulation', 'PHY'], ['snowflake', 'EAR'], ['static', 'ELE'], ['melt and freeze', 'CHE'], ['seasons', 'AST']];
  S(10, 3, 'snowflake: Burr slows one down. Snow is frozen water from the clouds, and every flake has six arms.');
  // 11 scuba
  set(11, [['oxygen', 'CHE'], ['pressure', 'PHY'], ['valve', 'MEC'], ['transparent', 'LIG'], ['plankton', 'TIN']], [
    'oxygen: the tank holds air. Oxygen is the part bodies need.',
    'pressure: deeper down, the water squeezes. Kelp feels it too.',
    'valve: Pip shrinks into the mouthpiece. A little gate lets air go one way.',
    'transparent: the mask is clear. Light goes straight through it, so Lin can see.',
    'coral: the rocky garden is alive. Coral is tiny animals that build a wall.',
    'habitat: every crack is somebody\'s home.',
    'plankton: the water is full of drifting specks. Many are alive, too small to see one by one.',
    'food chain: small fish eat the plankton, big fish eat small fish. Turtles eat jellyfish.',
    'symbiosis: a clownfish and its anemone help each other.',
    'pollution: a plastic bag drifts by, looking just like a jellyfish. Lin grabs it.']);
  // 12 raft: distance -> algae
  by(12).o = [['current', 'EAR'], ['echo', 'PHY'], ['predator', 'ECO'], ['traits', 'ANI'], ['algae', 'TIN']];
  S(12, 9, 'algae: at the landing the rocks are green and slippery. Algae are tiny green living things. Step slowly with that cake.');
  B.push(
    { n: 13, t: 'Decorate the House', d: 'ELE', five: ['electricity', 'circuit', 'switch', 'conductor', 'insulator'],
      o: [['solstice', 'AST'], ['evergreen', 'PLA'], ['count', 'MAT'], ['timer', 'COM'], ['conserve', 'ECO']],
      want: 'Noel and Ivy want the outside of the house to shine tonight, so Grandma can find it up the dark lane.',
      snag: 'They hang every string of lights, flip the switch, and nothing happens.',
      steps: ['solstice: tonight is the longest night of the whole year.',
        'evergreen: the fir by the door stays green all winter. That is the tree to light.',
        'count: three strings, twenty bulbs on each. They count as they hang.',
        'electricity: tiny things flowing along a wire make a bulb glow. Pip shrinks to watch (pretend).',
        'circuit: the flow must run in a full loop. Is there a gap?',
        'switch: a switch opens and shuts the loop. It is on. So it is not that.',
        'conductor: metal lets electricity through. One bulb is loose, so its metal does not touch. Dad twists it in.',
        'insulator: the plastic coat on the wire keeps the electricity in, so hands stay safe.',
        'timer: click. A tiny computer will turn the lights on at dusk and off at bedtime.',
        'conserve: off at bedtime saves power. Use only what you need.'],
      pay: 'Far down the lane, Grandma\'s car turns toward the one house that glows.' },
    { n: 14, t: 'Go to a Carnival', d: 'LIG', five: ['light', 'shadow', 'reflection', 'lens', 'color'],
      o: [['circle', 'MAT'], ['glass', 'MKG'], ['pupil', 'BOD'], ['pixel', 'COM'], ['orbit', 'AST']],
      want: 'Mina has one ticket left, and she wants to be on the big wheel when all the lights come on.',
      snag: 'The wheel is on the far side of the fairground, the sun is going down, and an open-air mirror maze is in the way.',
      steps: ['circle: the big wheel is a circle. She can see the top of it over the tents.',
        'light: a spotlight beam cuts across the sky. Light travels in straight lines.',
        'shadow: the low sun is behind her, so her long shadow points the way.',
        'reflection: the mirror maze, out in the open air. Light bounces off a mirror. There are ten Minas!',
        'glass: mirrors are made of glass, and glass is made from melted sand. Hands out, slowly.',
        'lens: at a stall, a curved piece of glass makes her brother\'s eye look huge.',
        'pupil: it is getting dark. The black dot in your eye grows wide to let more light in.',
        'pixel: the big sign is made of dots of light. Each dot is a pixel. The arrow says "Wheel".',
        'color: the lamps come on. Red light and green light mix to make yellow.',
        'orbit: the seats go round and round the middle, as the Moon goes round the Earth.'],
      pay: 'At the very top, the whole carnival glitters below her.' },
    { n: 15, t: 'Build a Robot', d: 'MKG', five: ['design', 'material', 'tool', 'assembly', 'prototype'],
      o: [['metal', 'GEO'], ['plastic', 'CHE'], ['motor', 'MEC'], ['solar panel', 'ELE'], ['program', 'COM']],
      want: 'Ada and Lee want to build a robot in the backyard that can carry an apple across the grass to Grandpa.',
      snag: 'Their first robot falls flat on its face.',
      steps: ['design: plan, try, improve. They draw it first.',
        'material: what should it be made of? Cardboard is light. Wood is strong.',
        'metal: an old tin makes the body. Metal comes out of rock.',
        'plastic: bottle caps make the wheels. People make plastic, and it lasts a very long time, so use it twice.',
        'tool: a screwdriver. A tool helps hands do more.',
        'assembly: putting the parts together, in the right order.',
        'motor: a motor turns electricity into spinning.',
        'solar panel: a dark square on its back turns sunlight into electricity.',
        'prototype: the first try. Bolt tips over. First tries show you what to fix: wider wheels.',
        'program: now tell Bolt what to do, one step at a time: go, stop, turn.'],
      pay: 'Bolt rolls across the lawn and hands Grandpa the apple.' },
    { n: 16, t: 'Do Yoga in a Meadow', d: 'TIN', five: ['cell', 'microbe', 'fungus', 'spore', 'lichen'],
      o: [['loop', 'COM'], ['bones', 'BOD'], ['insect', 'ANI'], ['pollen', 'PLA'], ['magnify', 'LIG']],
      want: 'Ollie wants to hold tree pose for a slow count of ten, like his big sister Wren.',
      snag: 'Ollie cannot keep still. Every pose puts his nose next to something tiny and amazing.',
      steps: ['loop: reach, fold, step, rise, and again. Doing the same steps over and over is a loop.',
        'bones: your bones hold you up. Your back bends like a string of beads.',
        'insect: nose to the grass. A beetle walks by on six legs.',
        'pollen: yellow flower dust on his nose. Achoo!',
        'magnify: a drop of dew makes the grass blade behind it look big.',
        'cell: Pip shrinks to look (pretend). Every living thing is built of tiny blocks called cells.',
        'microbe: the soil is full of living things too small to see.',
        'fungus: a mushroom by the mat. Not a plant and not an animal.',
        'spore: a puffball puffs out dust. Spores are how a fungus spreads.',
        'lichen: the crusty patch on the rock is two tiny living things, living as one. Ollie stares and stares.'],
      pay: 'Wren counts to ten. Ollie was so busy looking that he never wobbled.' });
};
