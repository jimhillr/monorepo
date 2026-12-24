# The Psy-Ents, version 3 proposal

Draft 1, 2026-12-22. Written from Jim's version 3 feedback and kept as it was sent. What Jim then chose is in [decision 0001](../docs/decisions/0001-picture-book-series.md), items 20 to 26: version 3 kept the code-drawn art, and the AI workflow in section 5 became version 4 ([decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md)).

## 1. Disciplines and sub-disciplines

Four high-level disciplines, five sub-disciplines each, one book per sub-discipline. That makes 20 books and 200 science words.

| Discipline | Sub-discipline | Book | State |
| --- | --- | --- | --- |
| **Physical science** | Forces and motion | Go Climbing | have |
| | Sound and waves | Start a Band (getting ready for a concert at an outdoor gazebo) | new, Jim's pick |
| | Light | Go to a Carnival | have |
| | Electricity | Decorate the House | have |
| | Matter | Cook Dinner | have, was "Chemistry" |
| **Life science** | Human body | Go Swimming | have |
| | Animals | Go Sledding | have |
| | Plants | Plant a Garden | have |
| | Tiny life | Do Yoga in a Meadow | have |
| | Ecosystems | Go Scuba Diving | have, was "Ecology" |
| **Earth and space** | Sky and stars | Go Camping | have, was "Astronomy" |
| | Weather | Go Storm Chasing | have |
| | Rocks and landforms | Raft the Canyon | have, was "Geology" |
| | Space travel | Launch a Rocket (a play rocket) | new, Jim's pick |
| | Air and flight | Fly a Kite | new, Jim's pick |
| **Technology and math** | Machines | Go Biking | have |
| | Materials and making | Build a Robot | have |
| | Computing | Go Geocaching | have |
| | Shapes and measuring | Build a Treehouse | have, was "Math" |
| | Structures | Build a Fort | new, Jim's pick |

Jim picked Fly a Kite and Build a Fort on 2026-12-22. Fly a Kite sits under Earth and space as Air and flight so that every discipline has five books. The full word table is in [the word table](words.md).

### How this fixes the overlaps

- Motion and energy live in Forces and motion. There is no separate energy book.
- "Chemistry" becomes Matter, which owns atom, molecule, states of matter, density and reactions.
- "Earth and weather" and "Geology" split cleanly into Weather and Rocks and landforms.
- "Mechanical" and "Making" split into Machines (how things move) and Materials and making (what things are made of and how they are put together).
- "Ecology" becomes Ecosystems (how living things depend on each other). Animals keeps single-animal ideas such as hibernation.

### Word rule for each book

- 5 words from the book's own sub-discipline.
- 5 words from other sub-disciplines, with at least one from each of the other three high-level disciplines, and no two from the same sub-discipline.
- The crossover Easter egg stays: a page with a borrowed word hides something from the book that owns that sub-discipline.

### Word standard

Every science word should be a step up for a 3 to 5 year old: buoyancy rather than float, sediment rather than sand. About 40 version 2 words fail this test and will be swapped. The 18 words version 2 dropped come back at these homes:

| Word | Home |
| --- | --- |
| energy, acceleration, inertia, balance | Forces and motion (energy in Go Climbing, the others borrowed by Launch a Rocket, Go Sledding and Do Yoga) |
| sound and wave (as "sound wave"), speed of sound | Sound and waves (Start a Band) |
| atom, molecule, states of matter, density, surface tension | Matter (first three in Cook Dinner, density borrowed by Go Storm Chasing, surface tension by Do Yoga) |
| buoyancy | Go Swimming, replacing float |
| streamlined | Air and flight, borrowed by Raft the Canyon |
| satellite | Space travel (Launch a Rocket) |
| sensor | Computing, borrowed by Go Scuba Diving |
| code | Computing (Go Geocaching) |
| crystal | Rocks and landforms (Raft the Canyon) |

## 2. Story and page changes

- Stories stay, with small edits so the swapped words read naturally.
- The final spread of every book returns to the version 1 ending: a quiet leave-no-trace moment (packing up, picking up, leaving the place as it was found).
- "Real or pretend?" moves off the final spread to the Meet the Psy-Ents page, so the last picture has room.
- Powers are written as what the ent can do:
  Twig can hear thoughts. Fern can move things with a thought. Pip can shrink. Moss can see through things. Reed can talk to animals. Kelp can feel what others feel. Maple can fly. Burr can slow down time. Miss Willow can peek through time. Miss Maeve can glow. Mr Rowan can make a safe bubble.
- Pretend powers get a mark as clear as the science mark. Science words keep bold red with the magnifying glass. A power in use gets bold purple words with a small star badge in the verse, and in the picture a purple sparkle trail from the ent to what the power touches.

## 3. Easter eggs

- Every egg is drawn at least twice its version 2 size, with a minimum size the build checks.
- The eggs are their own layer placed by the build (see below), so no egg can be painted over or forgotten. The build prints a list per book of each egg and where it sits.
- The Meet the Psy-Ents page carries one subtle clue to one egg, a different egg in each book, with no hint about where it is. For example a small snail drawn in the corner of that page and nothing else.
- The back cover no longer points at the otters.

## 4. Composition

Version 2 put ents on the left, people on the right and the verse top left on every spread. Version 3 composes each spread on its own:

- Ents sit inside the action: peeking from a backpack, riding the back of the sled, perched on the handlebars, hanging from the rope. People never notice them.
- Figures are larger and at different depths. Some spreads are close-ups, some are wide.
- The verse goes where the picture leaves calm space: any corner, across the bottom, or split across the two pages. No fixed panel position.
- Each spread gets a one-line staging note in the manuscript before any drawing.

## 5. AI art workflow

### What is possible

- Claude has no built-in image generator. Image tools can be added to Claude only as third-party connectors, each needing its own account. That does not fit the "no accounts connected for agents" rule, so I do not recommend it.
- Google's image models (the Nano Banana family, available in Flow and the Gemini app) take an uploaded picture plus reference images and repaint or edit it. Reports say they hold a character's look across pictures from reference images, though not pixel for pixel. These reports are from third-party guides and I have not tested them.

### Layers

Each spread is built from four layers. Only the first is touched by AI.

1. **Paint layer.** The scene and the characters. My code draws a scaffold; the AI repaints it. No words, no eggs.
2. **Egg layer.** Ladybug, snail, otters, mitten, door, hat, moon, acorn and the book's number. Painted once as a sheet of cut-outs in the final style, then placed by code at set positions and sizes.
3. **Power layer.** Purple sparkle trails and star badges. Vector, drawn by code.
4. **Words layer.** Verse, science badges and page furniture. Vector, drawn by code, as now.

The build stacks the layers into the PDFs. Words stay sharp at any print size, eggs are guaranteed, and a spread can be repainted without redoing anything else.

### Steps

1. **Style and cast sheets.** One sheet per character (every ent, every human) and one style sheet, painted with AI and approved by Jim once. These are the reference images for every later picture.
2. **Scaffold.** Code draws each spread as a clear layout: who is where, pose, props, light, with the verse area left calm.
3. **Repaint.** The scaffold plus the reference sheets go to the image model with a fixed prompt. One spread at a time.
4. **Check.** Each result is checked against the scaffold: right characters, right count of fingers and limbs, nothing added to the calm verse area. Failures are rerun.
5. **Compose.** Code adds the egg, power and words layers and builds the PDFs.

### Who runs the image model

- **Pilot (now):** Jim runs a handful of pictures by hand in Flow or the Gemini app from a kit I prepare, and drops the results in the thread.
- **Full run (about 280 pictures, plus reruns):** by hand is many hours. The alternative is a Google image API key reached through the broker, so the build can call it without any standing token. That is Jim's call after the pilot, and I will bring a cost estimate before any run.

### Experiments for the pilot

One spread (Go Climbing, spread 2), three tries:

- **A. Light cleanup.** Upload the version 2 picture. Prompt: "Clean up this children's picture-book illustration. Keep every character, pose and position exactly. Smooth the shapes, make the watercolor texture richer and the lighting warmer. Do not add text."
- **B. Full repaint.** Upload the same picture. Prompt: "Repaint this scene as a finished watercolor picture-book spread for ages 3 to 5. Use this picture only as the layout: keep who is where and what they are doing. The small tree creatures are ents: little living trees with leafy crowns, bark bodies, branch arms and friendly faces. Leave the top left area as plain sky. Do not add text."
- **C. Repaint with cast sheet.** As B, with the cast sample attached as a reference image and the line "Match the characters to the reference sheet."

We pick the winner, and that decides how detailed the scaffold needs to be.

Pilot kit files:

- `v2/books/01-go-climbing/art/02-spread.jpg` (the picture to upload)
- `v2/art-samples/style-sample-2-cast.png` (the cast reference for C)

## 6. Order of work

1. Jim checks the word table in [the word table](words.md).
2. Version 3 plan with story outlines for the four new books.
3. Manuscripts with staging notes, power wording and the leave-no-trace endings.
4. AI pilot in parallel with 2 and 3.
5. Scaffolds, repaint, compose, PDFs. Pictures and PDFs go into the repo through Git LFS.

## Sources

- [Nano Banana 2 character consistency guide (Runware)](https://runware.ai/docs/models/google-nano-banana-2/guides/character-consistency)
- [Nano Banana 2 (Krea user guide)](https://www.krea.ai/docs/user-guide/features/nano-banana-2)
- [AI character consistency in Google Flow (podcast summary)](https://metacast.app/podcast/ai-fire-daily/YfRCG9xp/471-neil-ai-character-consistency-in-google-flow/cCBhmgxr)
- [Can Claude generate images? (Krumzi)](https://www.krumzi.com/blog/can-claude-generate-images)
- [MCP connectors for image generation (Artlist)](https://artlist.io/blog/the-best-mcp-connectors-for-ai-image-and-video-generation-in-2026/)
