# Changelog

All notable changes are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed
- Rooms 56 to 64 (the far Broad Lands, the Running Field, the dragon's lair and the warlord's keep) had no music:
  the tune now comes from each room's cluster.
- Talking to someone in the same frame another person walked out of the room could crash or pick the wrong person.
- Room growth limits: visited rooms and heard names are now a growable set (`bits::Bits`, saved as `x<hex words>`;
  older saves still load), map paths allow room ids past 255, and any number of people can be drawn in one frame (the
  texture pool used to wrap at 8 and redraw over earlier figures). A test checks that rooms are built in id order.

### Changed
- Every name in the code is the invented one: cluster modules, folders, themes, props and outfits (`golden_props`
  not `nile_props`, `Theme::Sunrise` not `Theme::Japan`, `Kind::StoneHead` not `Kind::Moai`, `Kit::Legionary` not
  `Kit::Roman`), and the rooms and lines that named real places (the Red Gorge, the Cairn Coast).
- Sharks are creatures: `Species::Shark` hunts with the bears' and wolves' code in deep water, bites through the
  same blow, and comes to the Shell Beach trial as an animal foe; `sharks.rs` and its own update, list and drawing
  are gone. `Room::depth` is the one water-depth lookup.
- Koi are painted fish (a tapered, bending body, fins, eyes and the old breeds' colours) instead of a chain of dots,
  and fish are drawn under bridges and boats.
- Every animal is a creature: kangaroos, koi, reef fish, dolphins, galahs, egrets, macaws, gulls, hawks, butterflies
  and fireflies were drawn by `ambient` as functions of the time; they are now `creatures::Wild` critters on the same
  update as the beasts (land, water or air habitat), placed with `B::critter`/`B::flock` or by `add_theme_life`, with
  no hitbox. Their pictures are unchanged.
- One table per room and per cluster (`rooms/table.rs`): each cluster's name, tune, map tile and map colour, and each
  room's cluster and map square, replace `rooms::cluster`'s match, `worldmap::POS`, `overview_pos`, `PALETTE` and
  `music::track_for`. The audit test of only the redone rooms is gone (the full audit already fails on any finding).
- `App` split: the hero's movement is `player.rs`, drawing a room `app/scene.rs`, the save slots `app/slots.rs`, and
  the fields are grouped: what is being said (`Talk`), the life of the room (`Here`, made fresh on entering), the
  unsaved task state (`Tasks`), and the animal, shark and dragon pictures moved into `Assets`. `scene` and
  `Player::step` are broken into named parts, and the outfits in `heroes.rs` are split into `heroes/`. `main.rs` is
  500 lines.
- Short files: `characters`, `interior`, `music`, `creatures`, `ambient`, `rig` and `marble_props/solid` are split
  into folders, `props`, `rooms` and `rimelands_props` into more files, and the shared tree, bush, fern and rock
  painters move from `hollows.rs` to `props/wild.rs`. `interior::build` is one function per style, and
  `play::playing` is split into walking, fading, the HUD and the dock and door offers. Only `main.rs`, `heroes.rs`
  and three ground painters are still over 600 lines.
- Code audit: sorts no longer panic on a NaN, 24 unused parameters and values that were silenced with `let _ =` are
  gone (with `dome`'s unused depth argument), the layout audit test now fails on any finding, and CI also checks the
  build on Rust 1.85. The larger findings are in `TODO.md`.
- Progress in one place: `progress.rs` holds every lesson and task as a named `Flag` or `Count` (each one save key,
  with its limit and the value an old save gets), plus the horse, names heard and ways seen. The save file keeps its
  keys, so old saves load; Merlin checks one lesson list. The unused deer and pelt counts are gone.
- One teacher and talk flow: every teacher (the druid, Leif, the senator, the philosopher, the monk, the priest, the
  sage, the sensei, Bennelong, the young Maya, the haka elder, Nabushar, Black Elk and Merlin) is one entry in
  `app/teachers.rs`; talking picks the words from how far the hero has come. Lines carry their events (a question, the
  club, the knife, the fire) instead of being recognised by their text, and a question remembers who asked it rather
  than a place in a list.
- One encounter system (`app/encounter.rs`): the wolf hunt, the sharks, the tombs and the robbers' trails, the keep,
  the graveyard raid and the Maya revolt are now each a short `Plan` (who comes, placed or in waves from the edges, a
  leader, beat them all or hold out) run by the same code, which counts the fallen and reports the win. The warlord now
  comes out once his guards are beaten, and the raid's second raider joins after five instead of after twenty seconds.
- One combat system: animals, sharks, the druid and every person now share one health model (`combat::Vitals`: the red
  flash, the shove of a blow, sparks and a health bar) and one `Foe` trait the hero's swing strikes; arrows and
  fireballs are one `Missile`; every blow on the hero goes through one `hurt_hero`. So any blow can now be dodged by a
  roll or a jump (bears and wolves too), and people and sharks show a health bar when struck like animals do.
- The docs are rewritten around the game's direction: beautiful art and music, moral lessons, fun combat and many
  puzzles, raised to professional quality room by room, with simple shared code. `TODO.md` now lists future work only.
- The test suite is cut from 110 tests to the 33 that guard saves, settings, room links, the layout audit and sprite
  builds, plus the render tools; the twelve per-cluster `*_reach` tools are one `reach` tool.
- Arthur has no crown until Merlin crowns him (two new crowned figures are appended to the roster).
- Every teacher now sets a task. The druid asks for a promise to seek wisdom; Leif wants the three wolves that eat the sheep killed (new grey wolf, hunts the hero) before giving the knife; the Roman senator wants 5 pieces of meat for the hungry; the philosopher wants 60 seconds of running, leaping and rolling in the Running Field (the footrace is gone); the monk teaches meditation (hold the crouch key) and wants 60 seconds of stillness at the Lamp Temple. Butchering gives meat only, no pelts. Progress is saved; Merlin also needs the promise. The sensei now asks for a heron flower from the castle patch to be planted in the Ring of Giants; any blow while carrying it kills it (grab key to pick and plant). The priest asks the hero to cleanse the Great Peaks and the Valley of the Sleepers of raiders, then to beat three robber bands (the delta, the Great River, the Pillars) and carry each stolen treasure back to the Valley. The sage Liang now sends the hero to a new room north of the Long Wall, the Dragon's Lair: the ancient dragon (new art) breathes fire down warned lanes; touch it and leave alive to earn the flute lesson. Nabushar asks the hero to break the warlord Shamash-Dan's keep south of the Bull Palace (three new rooms: the gate, the barracks hall, the throne hall, with palace guards) before teaching riding. Bennelong asks the hero to drive four sharks out of the shallows of Shell Beach (the hero can now wade there, slowly) before teaching sailing.
- Save slots no longer show Arthur's picture. The new-world switch is FULL MAP ON/OFF (the old per-world `map=` flag now means this).
- The world map is now chosen per world: a WORLD MAP ON/OFF button (or M) on the new-world screen, saved in the slot (`map=`, save version 5). The global "show world map" setting is gone; worlds made before this start with the map off. Slots no longer print Arthur's name.
- Arthur's crown is redone: a band of gold plates with eight points (the tall ones pearl-tipped), a red stone at the front and blue ones at the sides.
- Names are learned, not shown: nobody has a floating name any more. Each figure (the druid and the four folk) begins their first talk with "I AM <NAME>." (the speech box says STRANGER until then); the folk say only that. Heard names are saved (`met=`).
- Jump: the key alone jumps straight up; with W it leaps forward; with A or D the hero rolls to that side (a tucked sideways somersault, `roll_pose`; a blow that lands mid-roll from a duellist misses).
- One hero: Arthur (`heroes::king`, new `Weapon::Longsword`): a crowned king in a blue tabard over mail with a red cloak and a longsword. The title and slot screens show only him, and old saves load as Arthur. The other four figures (Viking, Roman, Egyptian, Greek) are now folk standing in the Gale Harbor, Grand Forum, Reed Landing and High Citadel (`folk.rs`, `Room::folk`): they breathe and turn to watch Arthur when he is near, and are solid. They do not talk yet.
- Dead animals have their own painted pictures (`carcass.rs`): flat on the ground with the head laid out, limp legs, X eye and tongue.
- The hero's death is a real fall (`fall::fall_pose`): a stagger, the knees buckle, a topple backwards and a settle. The hero now stays lying through the fade and the respawn (no standing frame before or after), then gets up.
- The hero's fall and respawn are real animation (`fall.rs`): they sink to the ground and lie on their back; after RESPAWN they prop up on their hands, roll into a squat and stand (2.2 seconds), no more turning the sprite 90 degrees.
- Dead animals now lie on their sides, legs out sideways, head down, X eye and tongue out (no more legs in the air); carried animals have their own picture: head hanging, legs limp, tilted on the shoulder.

### Added
- Hotep-re, a priest in the Hall of Pillars, teaches religion (and sends a swordless Arthur to the Isle of the Giants); Te Ariki, a Maori elder at Tide Landing, teaches a haka (he dances, then dances with Arthur; afterwards hold G, a new rebindable key, to dance anywhere); the druid now also sends Arthur to learn from the wisest people in the world.
- Merlin: once Arthur has the sword and has learned from everyone (flute, sailing, fire, the knife, riding, philosophy, law, fighting, destiny, religion, dance), Merlin waits in the clearing where he first woke. Talking to him makes Arthur kneel, Merlin speaks, and the crown is lifted and set on his head (saved as `crowned`).
- Four more teachers: Catullus, a senator on the Triumphal Way, teaches law; Musashi-san, a master at the Castle of the White Heron, teaches fighting; Swami Ananda, a monk at the Lamp Temple, tells the hero their destiny. Anyone who asks is taught.
- Damage: the club does 1, learning to fight adds 1, the sword adds 1 (up to 3 a hit); it applies to animals, the druid and every fighter.
- Mercy: the philosopher's teaching changed (strive to avoid killing; life is given by God). Once learned, a fallen raider, guard or king stays down at the hero's mercy: E spares them (they get up and leave), another blow kills them.
- Riding: Nabushar, a horse master at the Glazed Gate (Twin Rivers), teaches anyone who asks and gives them a mare. E mounts and dismounts; riding is almost twice as fast (no jumping, swinging or boats while riding). The horse stays wherever it was left, in any room, and is saved.
- The Running Field (room 60, below the Oracle Cliff): Sophron, a philosopher, teaches only those who beat his runner in a footrace. His teaching: killing is to be avoided at all costs; the weak kill, the strong show mercy.
- The Maya revolt: Ixchel, a young Maya in the Plaza of Steps, asks for help against the tyrant king. If you say yes, nine of the king's jaguar guards attack in waves, then the king himself; when he falls, Ixchel thanks Arthur, who will take no payment.
- Everything learned or found (club, sword, flute, sailing, fire, riding, philosophy, the horse, the freed Maya, who you have met) is now saved the moment it happens, not only from the pause menu.
- The sword in the stone: the squat stone at the heart of the Ring of Giants (room 3) holds a sword; E beside it pulls it free and Arthur trades his club for it (`arms` 2).
- Arthur starts with empty hands (no swinging). The old druid hands him an oak club on the first talk (new `Weapon::Club`, drawn and animated like the other weapons); the sword is for later. Old saves keep their sword (`arms=` in the save). The druid no longer teaches the flute: Liang, a sage on the Mist River (new `SAGE` figure), teaches it to anyone who asks, with the same sitting lesson the druid used to give (he plays, hands over a flute, and listens while Arthur plays).
- A new world opens in the dark: "REMEMBER WHO YOU ARE" and "REMEMBER WHO YOU WERE BORN TO BE" come up out of black, then the screen clears on Arthur lying on the ground, who sits up and stands as after a respawn (Enter or Space skips the words). Loading a saved world is unchanged.
- Every NPC fights back when struck: the folk (Leif, Gaius, Thutmose, Alexander, Bennelong, Black Elk) take up their weapons, close in and swing, yield after six blows and fight again if struck again. Black Elk has a bow (new `Weapon::Bow`, a draw-and-loose pose, arrows in flight): he keeps his distance and shoots; a roll or jump dodges an arrow. A rule for this is in `AGENTS.md`.
- Bennelong, an elder on Shell Beach (new `ELDER` figure), teaches sailing to anyone who says yes. Until then boats do not sail (the pier says so); the lesson is saved (`sail=`). To reach him on foot there is a new way from the Vermilion Palace south into the Great Monolith, so the Red Plains, Great Monolith and Shell Beach are no longer boat-only.
- The Broad Lands have eight rooms, two of each kind: the Wild Rice Shallows (birchbark wigwams, rice racks, canoes), the Spirit Field (burial scaffolds and the medicine man's tipi), the Cliff Palace (a cliff dwelling in an alcove, kivas) and the Inuksuk Coast (stone figures, a whale-bone arch, igloos). New props: wigwam, rice rack, burial scaffold, kiva, cliff house, inuksuk, whale arch (`broad_props.rs`).
- Branches: tap R beside a tree to reach up and pull one off, tap R again to drop it, tap it up from the ground. Black Elk, the medicine man of the Spirit Field (new `SHAMAN` and `RAIDER` figures, `heroes.rs`), says his tribe's graves are being raided and asks whether the hero will hold them; if so he walks off and for 60 seconds one or two raiders at a time (three blows each) attack, and if the hero lives he comes back and teaches fire. Then holding R beside a branch on the ground works a fire drill and lights a camp fire (`sticks.rs`, `app/camp.rs`; saved as `fire=`). Several folk may now share a room (eight figure textures).
- The map is always there: it shows only the rooms the hero has been in and the ways they have taken (`seen=`, `paths=` in the save), and lands not yet visited are blank tiles. A world made with FULL MAP: ON shows everything and lets the hero travel by it.
- While someone talks the hero stands still and cannot act; E skips to the next line or ends the talk. Leif now asks "DO YOU WANT TO FIGHT?" and the player answers YES or NO (buttons, Y/N, arrows and Enter, E means no). When he yields he holds the hunting knife out and the hero takes it (animated).
- Leif (the Viking in Gale Harbor) challenges Arthur to a duel (`folk.rs`, `app/hunt.rs`): he walks up and swings his axe, takes six blows and yields; the winner gets his hunting knife and a lesson. Holding R (0.4 s) beside a fallen animal with the knife kneels the hero to butcher it (`butcher.rs`): the carcass becomes bones (`bones.rs`) and the hero gets meat and a pelt, counted in the save (`knife=`, `meat=`, `pelts=`). A tap of R still lifts a carcass. There is no inventory: Leif tells the hero what they carry.
- The fallen hero lies on the ground on the respawn screen and gets up (lying, crouch, standing) after RESPAWN. In the flute lesson the hero now settles about 58 art pixels from the druid before sitting, so the two no longer overlap.
- Brown bears in the Deep Wood, the Mistletoe Grove and the hillfort (`bears.rs`, `creatures.rs`): one ambles towards a hero within earshot, charges and rears up to strike when they come close, and once it has struck or been struck chases at a run until the hero leaves the room or falls. 12 health; its body cannot be lifted.
- Dead and held pictures for every animal (`bears::dead`, `bears::held`): a killed animal lies on its back with an X for an eye; a carried one hangs limp over the shoulder. Lifting a body and setting it down are animated (the hero crouches, the body arcs between ground and shoulders).
- A respawn screen: at zero hearts the game stops on "YOU FELL" with RESPAWN or MAIN MENU instead of waking the hero automatically.
- The old druid is alive (`druid.rs`, `app/quest.rs`): no staff any more. E near him: he offers to teach the flute for three deer carcasses; E while carrying a deer gives it. The third starts a lesson (the hero sits, he hands over a flute, plays, then the hero plays); afterwards F (rebindable, "play flute") plays a flute tune while held (`music::render_flute`). The hero's flute and the deer count are saved (`flute=`, `deer=`).
- Strike the druid and he stops talking: whenever the hero is in his room he throws fireballs (aimed ahead of the hero, fans of three, faster when hurt), backs away from a close hero (he no longer teleports). He has 15 health. The hero has 5 hearts (shown at the top), a fireball takes one, one comes back every ten seconds (a jump clears a fireball). When the hero falls they wake in the first room with full hearts and the druid forgives; a fallen druid rises again, calm, when the hero returns.
- Hits read clearly: animals are thrown back, dazed, flash red with a spark burst and a health bar; killed ones tumble onto their side with a hop and a bounce and lie limp; carried bodies are slung over the shoulders and sway as the hero walks.
- Hunting: the swing strikes animals in a wide fan (reach about 40 art pixels, a little behind the shoulders too). The hero always deals 1 damage; hares have 2 health, sheep and goats 4, deer 5, horses 8, bison 12. A dead animal lies on its side. R (rebindable, "grab / drop") lifts the nearest body onto the hero's shoulders (no swinging while carrying) and drops it ahead of them; the body travels between rooms. Bodies left on the ground are gone when the room is left and the animals return.
- The cauldron in the Mistletoe Grove is replaced by an old druid (`Room::npcs`, drawn with the druid rig).

- Final cleanup: the seven near-identical ground modules (China, Egypt, Japan, Outback, Maya, Pacific, Mesopotamia) and
  the Broad Lands now share one `regions.rs` with a palette table; the old per-theme ground, colour and blob-shadow code,
  unused sprites and unconstructed props are gone; large files were split.

### Added
- The Broad Lands (North America; rooms 52, 53, 54, 55) are redone from the ground up, and with them every cluster of the world. `broad.rs` stamps out the ten ground painters three times from one macro, as prairie and lakes, red canyon, and snowfield, so the three regions share every line of code and differ only in colour (a new `Theme::Prairie` separates the Great Lakes and Great Plains from the Green Hollows); `broad_props/` draws wigwams, a bark longhouse, a pueblo, a cliff dwelling, igloos (all enterable), painted tipis, totem poles, banded buttes, hoodoos, saguaro, inukshuk, sagebrush, birchbark canoes and kayaks, three variants each. The Frozen Shore has northern lights. One new tune. The four rooms pass the layout audit with zero findings.
- Twin Rivers (Mesopotamia and Persia; rooms 48, 49, 50, 51) are redone from the ground up. `mesopotamia.rs` paints a green-gold river plain, dusty tracks, fired-brick courts with glazed blue tiles, silty river water, reed banks and buff sandstone bluffs; `mesopotamia_props/` draws the ziggurat, the glazed gate of bulls and dragons, the columned audience hall, brick houses, Persian wind-catcher houses, garden pavilions, city walls, winged bulls, shadufs, reed boats and pomegranate trees, three variants each. The audience hall, wind-catcher houses, brick houses and pavilions can be entered. One new tune. The four rooms pass the layout audit with zero findings.
- The Long Cloud Isles (Polynesia and Aotearoa; rooms 40, 41, 42, 43, 44) are redone from the ground up, and the Stone Gate Isle now shares the same look as its neighbours. `pacific.rs` paints bright island grass over dark volcanic soil, coral-sand paths, basalt-paved marae, turquoise water, golden beaches and black basalt cliffs; `pacific_props/` draws the carved meeting house (enterable), raised storehouse, Samoan round house (enterable), the moai platform and single heads, the trilithon, carved posts, palisade, tree ferns, kauri, pohutukawa, coconut palms, war canoes and outriggers, three variants each. One new tune. The coral on reefs is softer. All five rooms pass the layout audit, and the audit now covers every redone cluster.
- The Vine Kingdoms (Maya; rooms 36, 37, 38, 39) are redone from the ground up. `maya.rs` paints dense, damp jungle floor under fallen leaves, white limestone causeways, stucco plazas, jade-green water, white beaches and cream limestone cliffs; `maya_props/` draws 8 new kinds (and new art for the ball court, stela and jungle tree): stepped pyramids with a temple and roof comb, long palaces with a mosaic frieze, a round observatory, thatched houses (their smoke rises), vine-covered ruins, ceiba, cohune palm and dugout canoes, which the piers now use. Palaces, the observatory and houses can be entered. One new tune. The four rooms pass the layout audit with zero findings.
- The Southern Reach (Aboriginal Australia; rooms 32, 33, 34, 35) is redone from the ground up. `outback.rs` paints red earth under dry grass, sandy tracks, cracked clay pans, a turquoise sea, shell-white beaches, red sandstone cliffs and the pale sand of the cays; `outback_props/` draws 7 new kinds (and new art for the gum, termite mound, outcrop and spinifex): great red monoliths and domes streaked by rain, painted rock shelters (hands and animals in ochre), bark huts, boab, pandanus, shell middens and bark canoes, which the piers now use. Shelters and huts can be entered. One new tune. The four rooms pass the layout audit with zero findings. The coral on reefs is calmer in colour.
- `Theme::Canyon` and `Theme::Lagoon`: the Grand Canyon and the Stone Gate Isle keep the old outback and coral art under their own themes until their clusters are redone.
- The Sunrise Isles (Japan; rooms 28, 29, 30, 31) are redone from the ground up. `japan.rs` paints moss-green lawns, combed pale gravel courts, dark granite kerbs, an aqua-to-indigo sea, volcanic sand and basalt cliffs; `japan_props/` draws 11 new kinds (and the boat): shrine halls of raw cypress, vermilion lacquer or on stilts, castle keeps of white plaster on leaning stone, town houses, tea houses and thatched farmhouses, five-storey, three-storey and tahoto pagodas, torii you walk through (red, stone, double), glowing stone lanterns, cherry, weeping cherry and maple, cloud-pruned black pine, dry-garden stones, castle walls, Fuji (clear, in cloud, at dawn), and the fune, skiff and houseboat. Halls, keeps, houses and pagodas can be entered. One new tune. The four rooms pass the layout audit with zero findings. Roofs and posts come from `china_props` (the same solid).
- The Celestial Court (China; rooms 24, 25, 26, 27) is redone from the ground up. `china.rs` paints soft green turf over pale loess, grey-brick roads, grey slab courts with white marble bases, jade river water, pebble banks and grey limestone cliffs; `china_props/` draws 12 new kinds (and the junk): imperial halls on marble terraces under double yellow, blue or grey eaves with upturned corners, tiered pagodas, tea houses, open kiosks, three-bay memorial arches you walk through, the great wall with a watchtower and a beacon tower (its brazier burns), guardian lions, terracotta spearmen, archers and horses, karst towers in mist, bamboo, plum and pine, palace lanterns, and junks, sampans and bamboo rafts. Halls, pagodas and tea houses can be entered. One new tune. The four rooms pass the layout audit with zero findings.
- The Golden River (Egypt; rooms 17, 18, 19, 20, 47) is redone from the ground up. `nile.rs` paints pale desert with long dune ripples, packed-sand roads, sandstone flags, the silty green-blue Nile, dark silt banks, a timber landing stage and golden sandstone cliffs; `nile_props/` draws 14 new kinds on the shared solid-geometry painter: the great, stepped and bent pyramids, the sphinx (lion and ram), pylon gates with flagpoles, columned halls, terraced temples, rock-cut tombs, needles, seated, standing and falcon colossi, single papyrus, lotus and palm columns, mud-brick houses and granaries, water lifts, date and doum palms, papyrus, lotus and bulrush stands, and three boats (felucca, reed skiff, royal barge) that the harbour pier now uses too. Houses, halls, temples and tombs can be entered. One new tune. The five rooms pass the layout audit with zero findings.
- `Theme::Mesopotamia`: the Twin Rivers keep the old Egyptian art under their own theme until they are redone, so the Golden River could change without touching them.
- The Lotus Heights (Tibet and India; rooms 10, 21, 22, 23) are redone from the ground up. The Himalayan half gets `himalaya.rs` (alpine turf, scree and old snow, stone-edged yak trails, flagged courts, glacial water, a painted range of three ridges with valley cloud) and `himalaya_props/` (chortens with painted eyes, great gompas with leaning whitewashed tiers, maroon bands and gilded roofs, wheel houses, strings of prayer flags, mani walls, blue pine, umbrella pine, juniper and golden larch, rhododendron, crag rocks). The Indian half gets `lotus.rs` (clipped lawns, gravel walks between sandstone kerbs, marble chequer terraces, a green river) and `lotus_props/` (marble and sandstone mausoleums with minarets and onion domes, red gates you walk through, garden pavilions, a polychrome southern gateway, northern and southern sanctum towers, river steps, lamp pillars with lit flames, banyan, peepal, mango and gulmohar). Gompas, wheel houses, mausoleums, gateways and sanctums can be entered. One new tune. The four rooms pass the layout audit with zero findings.
- `look.rs`: one table of the ten ground painters of every redone cluster. `world/ground.rs` and `hollows.rs` ask the table, so a new cluster adds one entry and no `match` arms. `kit.rs`: the sea, the shore, the jetty and the crag face as shared painters that a cluster gives a palette; `olive.rs` now uses them too. `Sc::frustum` (a box whose walls lean in) joins the solid-geometry painter. The music player keeps its sounds in one table (`Track::ALL`).
- The Olive Coast (Greece; rooms 9, 14, 15, 16, 45, 46) is redone from the ground up, in the same way. New painters in `olive.rs` (turf and limestone, sacred ways of packed earth with flags, slate lanes in the island harbour, marble slabs, a 12-frame Aegean, shingle, timber jetties, a theatre bowl, rock terraces with stairs, the gorge) and fifteen new kinds in `olive_props/`, each in three or more variants: olive tree (four), Doric, Ionic and archaic temples, tholos, drum shrine and ruined tholos, treasury, ruin, stoa, propylon, stage building, fountain house, altar with a lit fire, whitewashed cube houses (with a chapel), windmill, kouros, peplos and charioteer statues, penteconter, merchantman and lateen galleys, caiques. Temples, treasuries, cube houses and windmills can be entered. The rooms are re-laid: Acropolis with a stair and gateway, Epidaurus theatre, Delphi terrace above a gorge, a slate-laned harbour town, and two sanctuary islands with dolphins. One new tune. The six rooms pass the layout audit with zero findings. `Mark::Cliff` is new in `world/`.
- The Marble Dominion is redone a second time, from the ground up. A solid-geometry toolkit (`marble_props/solid.rs`: oblique blocks, gables, hips, drums, domes, arcades, see-through passages) replaces the hand-stacked painters, and every building is rebuilt on it in three or more variants: villa, taberna, bathhouse, podium and round temples, basilica, arch, colonnade, tombs, lighthouse (a tapering round tower with gallery and lamp room, in three liveries), galley, fountains, columns, statues, milestones and stone pines. The ground is calmer (limestone road blocks, quiet turf, fewer specks, a thicker quay); the colosseum, the raked sand ground and both paved squares are gone, the triumphal arch is gone, domes are drawn as true half ellipsoids (correct foot and shading), the column in the forum carries an orb instead of a figure, and the Sand Arena is now the Triumphal Way. The four rooms are re-laid with zero layout-audit findings.
- The world map: while a cluster is open, a click on one of its rooms travels there (the screen fades and the hero stands in the middle of the room).
- The staff and the spear are carried at the balance point, between the middle of the shaft and the head: the hand is at the upper chest, the point rises towards head height and the butt trails low behind (`Arm::grip`, `anim::ready`, `heroes::weapon_parts`, `Weapon::length`).
- `STYLE.md`: the rules every cluster follows (one light and one shadow system, the oblique perspective, doors, water, colour, animals, density), linked from `AGENTS.md`.
- `shadows.rs`: one cast-shadow pass for every redone cluster. The Green Hollows and the Rimelands now cast shadows like the Marble Dominion, to the right and towards the viewer, across roads and paving.
- Marble statues in the Marble Dominion (`marble_props/statuary.rs`): a togate senator, an orator, a cuirassed emperor and a winged Victory, each built from solid parts like the heroes but as figures of their own.
- Buildings can be entered: press the use key (E) at the front of a hall, hut, forge, boat shed or other house and a small decorated room opens; press E at the door mat to come out. The rooms are decoration only for now (`interior.rs`).
- The Rimelands (rooms 4-7) are redone from scratch, in the same way as the Green Hollows (`rimelands.rs`, `rimelands_props.rs`), after Viking-age Scandinavia:
  - Ground of turf, heather moor, glacier-smoothed granite, spruce litter and bog moss; trodden roads with wheel ruts holding rain; flagstone court; a cold green fjord with kelp, wind crests and surf (12 cross-faded frames); a shingle beach with wrack and driftwood; tarred piers on iron-ringed piles with mooring posts.
  - Halls in four constructions (tarred planks under turf, Danish wattle-and-daub with raking posts under shingle, an Icelandic sod hall on a stone footing, a Swedish log hall under thatch), each with crossed carved gable beams, a smoke louvre and a carved door, with shields or a woodpile. A clinker-built longship with benches, chests, shields, oars, a furled sail and a serpent, beast or plain stem. Four runestones (Uppland serpent band, a Jelling-style beast, a Gotland picture stone with a ship and spirals, a plain bauta stone), painted. A ship-burial mound with the prow of the buried ship, a smithy with a clay furnace, bellows, anvil and quench trough, a ship on the slip in three stages, boat sheds, stockfish racks, charcoal clamps and a feast table.
  - New kinds `Spruce`, `Birch`, `Naust`, `FishRack` and `Charcoal`; the shared `Pine` is now a Scots pine. The trees also change in the other rooms that use them.
  - New floor plans for all four rooms, composed as a harbour hamlet, a hall court, a ridge of rune stones and a forge yard. They pass the layout audit, which now covers rooms 0-7.
  - Fjord ponies and mountain goats (`Species::Horse` and `Species::Goat`) wander the Rimelands; smoke rises from halls, the furnace and the charcoal clamps.
  - A Nordic tune for the Rimelands, written in A Aeolian (`Track::Rimelands`).
- The Marble Dominion (rooms 8 and 11-13) is redone from scratch (`marble.rs`, `marble_props/`), after Imperial Rome: new ground, basalt roads, forum paving and sea; 12 new kinds (stone pine, forum column, statues, milestone, temple, basilica, arch, colonnade, fountains, pharos, taberna, tomb) and redrawn villa, Colosseum, aqueduct, thermae and galley, each in at least three variants; new floor plans that pass the layout audit; enterable villas, baths, shops, temples, basilicas and tombs with their own interiors; baker's smoke, bath steam, fountain spray and a flashing Pharos lamp; goats, sheep and horses; a tune in C major (`Track::Marble`).
- Faster start: the game begins as soon as the room you are in is painted instead of waiting for the whole world.
- Movement: walking backwards is half speed and walking sideways three-quarter speed.
- Jumping now clears low obstacles (small rocks, bushes, barrels and amphorae) when the jump is high enough; trees, big
  stones and buildings still block.
- Tree crowns turn half see-through while they hide the hero, so he can always be seen.
- Wandering animals: sheep, deer, hares and bison now graze, walk, rest and move away when the hero comes near, and keep to free ground (`creatures.rs`). The Ring of Giants sheep and the Great Plains bison are real animals now; deer and hares live in the Deep Wood, the Mistletoe Grove and the Hillfort.
- Music: a looping tune for the Green Hollows, synthesised in code (no audio files). A MUSIC row in Settings cycles off, low (default), medium and high; the choice is saved in `options.cfg`. Menus play the same tune. A machine with no sound device just stays quiet.
- A "Show help text" switch in Settings turns off the line of key hints along the bottom of the screen. It is saved in
  `options.cfg` (`help_text=`); it is on by default, and option files written before it existed keep it on.
- A layout audit (`cargo test audit_report -- --nocapture`, with `BN_AUDIT=1` for every room) that reports props which
  overlap, stand on a road, a pier or the water, block an exit, are cut off by the room edge, or hide each other's
  pictures. The four Green Hollows rooms must pass it.

### Changed
- The cluster no longer uses the name Rome in code: `rome.rs` is `marble.rs`, `rome_props/` is `marble_props/`, `Theme::Rome` is `Theme::Marble`, and the kinds `RomeTemple`, `RomeStatue`, `RomeFountain` and `RomanTomb` are `ForumTemple`, `ForumStatue`, `ForumFountain` and `WaysideTomb`. The hero's `Kit::Roman` is unchanged.
- The round temple's columns carry a ring architrave that closes the gap to the roof, and each lighthouse tier has a walkway top and a side face on its cornice.
- The bronze she-wolf of the Marble Dominion is a solid, shaded figure with a turned head, separate legs and twins beneath her, rendered by the same rig as the heroes.
- Hillfort ramparts are raised banks: they stand up out of the ground, show a lit top and a shaded outer face, and cast their shadow into the ditch like every other object.
- The forum paving of the Marble Dominion is a floor: slabs foreshortened to the game's slant and set in a plain grid, on a raised platform of blocks with a front face and a contact shadow.
- Rome's buildings are solid: the podium temple has a flank entablature, a roof as long as the building and a floor under its side columns; the tombs have the top of their base showing; the shrine tomb has a cella end and roof flank; the nymphaeum has a roof flank and a wall top; the triumphal arch's passage is a real tunnel (left wall, vault, paved floor and the far end open); the amphitheatre is bent into an oval so its base, tiers and rim curve together.
- The northern lights are now smooth gradient ribbons (three curtains). The horizon is two rolling ranges of hills with a spruce fringe, and a cold haze fades the meadow into them over about sixty pixels, so there is no hard line between sky and room.
- The old soft ellipse under props is no longer drawn in the redone clusters, since their shadows are baked.
- The northern lights sit behind everything: the hero, trees, smoke and buildings stand in front of the sky, the mountains at the top block the way like the trees at every edge, and no bush or house reaches into it.
- The northern lights now belong to the Mead Hall alone and hang at the top of the room like a horizon: a night sky with stars, a far ridge, and two soft curtains rising behind it. The north edge of that room is open sky, not a wall of trees (a room with a north road gets a pass through the ridge).
- Runestones: the Uppland slab is now runes above a big painted cross, the Gotland stone is broader with a sun whorl over a ship, and the dark serpent beside a red cross and the obelisk are kept.
- The Ring of Giants is a real ring: twelve places round the island, a gateway at every third and a single stone between, open towards the landing, with the altar alone in the middle. The scattered rocks and the avenue are gone.
- The forge and the boat shed are painted again as solid buildings (end wall and gable at an angle, chimney through the roof, a longship in the shed's mouth). Their interiors are redone too: a stone forge with hood, bellows and glowing bar; a longship on trestles.
- Bare granite is gone from the Rimelands ground, and the brown litter patches are much smaller.
- Walking into or out of a building is a short animation: the hero steps to the door, the screen fades and he walks on from the other side. Fires inside are animated.
- Animals, props and the hero are drawn in one depth order, so a deer behind a tree is hidden by its crown.
- Burial mounds with a visible door (barrow, ship mound) can be entered.
- Anything standing in front of the door of an enterable building is removed when a room is built, and a test checks it.
- The northern lights are redrawn as two soft curtains of thin rays, green below and violet above, instead of stacked blocks.
- Rimelands halls are drawn at an angle with a shaded end wall and gable, so they look solid; the coloured shield discs on halls and longships are gone.
- The Rimelands rooms have fewer props, trees and stones, and Rune Ridge has a plain, calm ground.
- Removed the four hollow oaks from the Mistletoe Grove.
- The finished frame is shown fully opaque, which stops translucent drawing from dimming parts of the screen.
- `*.ppm` debug images are ignored by git.
- `BN_GRADE=1` makes `dump_sprites` apply the game's colour grade, so sprite sheets match what is seen in the game.
- Fixed the whole screen flashing in rooms with a sea: the cross-fade between water frames lowered the screen's alpha in its middle, which showed as a dark pulse every few seconds. It now blends without touching alpha. The cloud shadows are also fainter and slower.
- Removed the dawn effect on the Ring of Giants: its sun was a solid yellow ball sitting on the island.
- Deer no longer bend down to graze; they stand with their heads up.
- Hares no longer freeze mid-hop, deer have a shorter neck, and the Hillfort's chalk horse is kept clear of trees and bushes.
- The sea's shimmer, glints and foam now change smoothly from frame to frame, which removes the flashing across the screen in the sea rooms.
- The Hillfort ramparts fade into the ground on either side of the gate instead of ending in a straight cut.
- `macroquad` is built with its `audio` feature (Linux needs `libasound2-dev` to build; CI already installs it).
- Roads in the Green Hollows fuse into one surface where they meet (a smooth minimum of their distance fields) instead of
  being painted one over another; piers have cross planks with nails, stringers, piles, a bollard and a shadow on the
  water; big props stand in worn earth rather than on bare turf.
- Trees are four layers of three choices each (trunk, crown shape, leaf tint, blossom or apples), so every kind has 81
  looks; the sacred oak was redrawn with a tapering trunk, a low offering bough and one wide crown.
- The Green Hollows' sea has twelve frames that cross-fade into each other, so it flows instead of stepping.
- The Green Hollows' buildings, boat and monuments are redesigned, not recoloured (`hollows_props.rs`):
  - The roundhouse has a bell-shaped thatch roof with a smoke turret, a gabled oak porch over the door, a lime-washed
    wattle wall on a stone plinth and four looks (woodpile, drying rack, clay pots, plain).
  - The currach is a hide boat on bent laths with ribs, thwarts, a high curled prow, rowlocks and oars.
  - The barrow is a turf mound whose foot dissolves into the meadow, with a dry-stone forecourt, a lintelled passage,
    kerb stones and a hawthorn on the crown.
  - The cauldron hangs from a lashed tripod over a fire; standing stones have three shapes (blade, wedge, carved
    pillar); trilithons show a lit top, front and dark flank and come whole, leaning or ruined; the sacred oak has a
    hollow trunk, bare limbs, separate masses of foliage, mistletoe and ribbons; barrels have companions; the camp fire
    is a tipi of charred logs between two log seats.
- The four Green Hollows rooms have new floor plans: winding tracks instead of straight ones, a hamlet of four houses
  round a fire inside irregular ramparts, a stone circle with open ways in, and a great ring of gateways with an inner
  circle, an altar and an avenue. Large features keep scattered trees away from their pictures.
- The Green Hollows (the Deep Wood, Mistletoe Grove, the Hillfort of the Chalk Horse and the Ring of Giants) are repainted
  from scratch, in a richer painterly pixel style with the light always from the upper left, six tones per material and
  cool shadows against warm lights:
  - Trees are built from lit clumps of leaves with forked limbs, flared roots and moss; oaks carry mistletoe; bushes, ferns and
    rocks are lit the same way. Stones are faceted blocks with lit bevels, cracks, moss and lichen: standing stones,
    trilithons, the barrow doorway and boulders.
  - Roundhouses have courses of straw, whitewashed daub between oak posts and a stone footing; the cauldron, currach, barrels
    and bonfire are repainted.
  - The forest floor has dappled sunlight, bluebells, toadstools, fallen leaves and twigs; the downs have chalky turf,
    drifts of wild flowers and flint; paths are sunk below the turf with lit and shaded banks, wheel ruts and pebbles.
  - The sea has depth bands, drifting crests, glints and lapping surf over sandy shallows, with a wet beach and a turf
    fringe; hillfort ramparts are lit earthworks with chalk on the crest; the chalk horse is cut as a shadowed trench.
  - Trees, bushes, ferns, rocks, barrels and bonfires are shared with the other clusters, so they look better there too,
    and the two Broad Lands rooms on the downs get the new meadow. Everything else keeps its old look until its cluster
    is repainted.
- The game is called Before Now everywhere: the crate and binary are `before_now`, the save folder is `before_now`,
  the save-folder override is `BEFORE_NOW_SAVE_DIR` and the developer test variables start with `BN_` instead of `PQ_`.
  Saves and settings in the old `pixel_quest` folder are copied to the new folder on first run (the old folder is kept).
  `PIXEL_QUEST_SAVE_DIR` is no longer read.
- Release builds on Windows no longer open a console window; release profile uses thin LTO and strips symbols.
- CI also runs on pushes to `master`, builds on Windows and macOS as well as Linux, and has least-privilege permissions.
- The README and AGENTS.md no longer compare the game to a named commercial series.

### Added
- A release workflow: pushing a `v*` tag builds Windows, macOS and Linux packages and attaches them to a GitHub release.
- `.gitattributes` (stable line endings and binary images), a release checklist in CONTRIBUTING.md, and grouped
  Dependabot updates.
- A test that the old save folder is migrated once and never overwrites newer saves.

### Documentation
- README: a statement of the project's purpose, a status section, an updated feature list and a real roadmap.
- AGENTS.md: purpose and design principles, a checklist for adding a cluster, and a world guide saying what each cluster and
  room is based on.

## [0.26.0]

### Added
- Southern Reach: a rock-art cave (`RockArtCave`) on the Great Monolith, its walls painted with hand stencils, dots, a
  kangaroo and a lizard; and a billabong below the monolith with galahs flying circuits over it and egrets wading at its
  edge (`Ambient::Birds`).
- Vine Kingdoms: scarlet macaws with blue and yellow wings crossing the Jungle Shore, Plaza of Steps, Sacred Sinkhole and
  Star Tower in pairs (`Ambient::Macaws`).
- Long Cloud Isles: a marae (`MaraeGround`, stamped earth edged with stones, flanked by carved poles) at Tide Landing, where
  six warriors stand quietly and every fourteen seconds perform a haka (`Ambient::Haka`): stamping, arms thrown out and up
  in turn, with dust at their feet.

## [0.25.0]

### Added
- Lotus Heights: the prayer flags now flutter. The cloth is drawn by `ambient::flutter` (sixteen flags in five colours that
  ripple along the line, with gusts); the `Flags` sprite keeps only the poles and string. A new string in the Flag Pass.
- Celestial Court: tea terraces (`TeaTerrace`) in the Vermilion Palace, and junks (`Junk`) with ribbed ochre sails: they are
  now the boats of the Mist River piers, and two more sail at anchor in its sea.
- Sunrise Isles: two more torii standing in the tide of Floating Gate Cove, with ripples spreading from the feet of every
  gate that stands in water; the pond on the Sacred Peak is now a hot spring, with steam and five snow monkeys
  (`SnowMonkey`, which breathe).

## [0.24.0]

### Added
- Green Hollows: a slow sunrise over the Ring of Giants (`Ambient::Dawn`): a low sun to the east and long bars of warm light
  running across the standing stones.
- Rimelands: northern lights (`Ambient::Aurora`) over Mead Hall and Rune Ridge, and a ship-burial mound (`ShipMound`) on
  Rune Ridge with a longship's dragon prow rising from the turf.
- Marble Dominion: a bathhouse (`Bathhouse`) on Aqueduct Road with steam rising from it, and chariot ruts worn into the
  Sand Arena (`ChariotRuts`).
- Olive Coast: triremes (`Trireme`, now the boat of Whitewash Harbor, Dolphin Isle and Shrine Isle) and a pottery market
  of three stalls (`MarketStall`) in Whitewash Harbor.
- Golden River: papyrus fishing boats (`ReedBoat`) on the Great River and in the Canal Gardens.

## [0.23.0]

### Changed
- The world map has two levels. The overview shows each cluster as a tile (a mosaic of its rooms) laid out roughly as the
  lands lie, with the on-foot and boat links between clusters. Clicking a tile opens that cluster: its rooms on their grid,
  larger, with the ways out to other clusters named. BACK or Escape returns to the overview; Escape on the overview closes
  the map. There is no fog of war: every room is shown.

## [0.22.0]

### Added
- The Broad Lands, a thirteenth cluster of four North American rooms: the Great Lakes (the arrival, with tipis, a carved pole
  and canoes), the Great Plains (bison herds and a tipi camp), the Grand Canyon (red buttes above a river) and the Frozen
  Shore (igloos, snowfall and an icy sea). New props: `Tipi`, `Bison` (breathes), `Mesa`, `Igloo`, `Canoe`. New theme: `Arctic`.
- Sea routes: canoe from Gale Harbor and from the Jungle Shore (new north pier) to the Great Lakes. The Great Plains also
  join the Vine Kingdoms on foot, through the Plaza of Steps.
### Changed
- The world map has two more rows and a thirteenth cluster colour; its boxes are slightly smaller to fit.

## [0.21.0]

### Added
- The Twin Rivers, a twelfth cluster of four Mesopotamian-inspired rooms: the Brick Mountain (a ziggurat above irrigated
  fields), the Glazed Gate (a walled city gate of blue glazed brick), the Bull Palace (a processional way of winged bulls)
  and the Canal Gardens (date palms and canals). New props: `Ziggurat`, `GlazedGate`, `WingedBull`.
- Walking links: Cliff Gompa to the Brick Mountain, and the Great River to the Bull Palace, so the Golden River can now be
  reached on foot from Lotus Heights.
### Changed
- The world map has a twelfth cluster colour.

## [0.20.0]

### Added
- A Mediterranean sea. Every dock now follows a compass rule: a pier sits on the shore that faces its destination and the
  boat arrives at the pier on the opposite shore. Rooms gained north and south piers (`north_pier`, `south_pier`), and a
  test checks every boat route between clusters against a table of where rooms lie on the overview map.
- Dolphin Isle and Shrine Isle, two Greek island rooms in the Olive Coast (now six rooms), reached from Lantern Harbor,
  Whitewash Harbor and Reed Landing. New ambient: `Dolphins` (swimming, leaping, splashing).
- The Great River, a fifth Golden River room: a long river with feluccas, a bridge, shadufs (new prop `Shaduf`), an obelisk
  and huts, reached on foot from the Great Peaks.
### Changed
- Lantern Harbor, Whitewash Harbor and Reed Landing are now on the Mediterranean: Greece and Rome sail south to Egypt.
- The Giants Ring is entered from its east side. Mist River, Red Plains, White Heron, Tide Landing and Fern Wood gained
  piers on the sides that face their destinations; the Southern Reach is entered by sea at Red Plains and Shell Beach.

## [0.19.0]

### Added
- The Watchers Isle, a fifth room in the Long Cloud Isles: a platform of six giant stone heads (moai) facing the sea, with
  more heads half buried in the grass. New props: `Moai`, `MoaiRow`.
- The Lamp Temple, a Hindu temple room in Lotus Heights (a painted gopuram gateway tower, a sanctum tower, elephants and
  stepped ghats down to the sea). The Pearl Tomb returns, so Lotus Heights is again two Tibetan rooms (the Flag Pass and
  the Cliff Gompa) and two Indian rooms. New prop: `Gopuram`.

### Changed
- Every room of the Long Cloud Isles is now its own island, reached only by boat, with a pier on each side. Every pier
  offers two or three destinations (the other islands, Floating Gate Cove and Shell Beach), and a test checks it. A
  cluster may now hold four or five rooms.
- Colours are richer: the world grade has more saturation, with extra vibrance for dull colours, and a firmer contrast curve.

## [0.18.0]

### Changed
- (Partly superseded in 0.19.0.) The cluster became a Tibetan highland: the Flag Pass (yak herds, prayer-flag lines, chortens and mani walls), the Cliff
  Gompa (a tiered fortress-monastery with a gilded temple, banners and a great doorway), the Hall of Wheels (a temple court
  with galleries of prayer wheels) and the Turquoise Lake (a high lake with grazing yaks). The Taj-style tomb and the
  Indian ghats are gone; room ids and links are unchanged.
- The Southern Reach can no longer be walked to. Its only way in is by outrigger to Shell Beach, from Mist River in the
  Celestial Court or from Tide Landing; Mist River has lost its south exit and Red Plains its north exit.

### Added
- New props: the dzong, prayer-wheel galleries and yaks (which breathe, like the elephants).

## [0.17.0]

### Added
- The Vine Kingdoms (Maya inspired), reached by longboat from Gale Harbor: the Jungle Shore, the Plaza of Steps
  (a stepped pyramid and a ball court with a stone ring), the Sacred Sinkhole (a deep jungle pool ringed by stelae)
  and the Star Tower (a domed observatory beside a ruined pyramid).
- The Long Cloud Isles (Maori, New Zealand and Tonga inspired), reached by war canoe from Floating Gate Cove in the
  Sunrise Isles or from Shell Beach in the Southern Reach: Tide Landing (carved posts and raised storehouses), the
  Great Fern Wood (giant pale-trunked trees and tree ferns), the Steaming Vale (a carved meeting house, a palisade and
  three steaming geothermal pools) and the Stone Gate Isle, a coral isle with a great two-post stone gateway that is
  reached only by canoe from Tide Landing.
- Boat menus now offer the new destinations: Gale Harbor, Floating Gate Cove, Shell Beach and Tide Landing.
- The world map shows both clusters (13 columns, 10 rows, eleven clusters in the legend).

### Changed
- Loading is much faster: the world is painted on background threads, room 0 first, so the title screen opens in
  about a fifth of a second. The rest keeps loading while the menus are open, and starting a game before it has
  finished shows a short progress bar. Ground painting is also about twice as fast (shared base noise and a
  per-segment path pass). `PQ_TIMING=1` prints the time to the title screen.

## [0.16.0]

### Added
- Soft contact shadows under every tree, building and statue, so props sit on the ground.
- Trees, palms, bamboo, reeds and bushes rock gently in the wind; elephants breathe.
- Cloud shadows drifting across every outdoor room, butterflies over meadows, fireflies in the Deep Wood, and winking
  glints on all water.
- Puffs of dust behind the hero when walking on ground (none on planks or in the air).
- Meadow variety: lush and dry patches, fine grass blades and drifts of wild flowers on the grassy themes.

### Changed
- Water now loops through four wave frames instead of two, so it flows rather than flickers.

## [0.15.0]

### Added
- The Southern Reach, entered on foot from Mist River's new south exit: the Red Plains (red earth, ghost gums,
  termite mounds and hopping kangaroos), the Great Monolith (a huge red rock with ochre paintings at its foot) and
  Shell Beach (palms and a turquoise sea with an outrigger canoe).
- The Coral Reef: a sand cay in a coral lagoon with schools of reef fish. It has no walking exit; its only way in or
  out is the canoe from Shell Beach, so it can be reached only from inside its own cluster.
- A world map showing every room as a small picture, grouped and coloured by cluster, with walking links as solid
  lines, boat links as dashed lines and a pulsing frame on the current room. It opens with the WORLD MAP key (M by
  default) or a MAP button, and closes with the same key, Escape or CLOSE.
- A **Show world map** switch in Settings. It is off by default; while it is off the key and the button do nothing.
  The choice is stored in `options.cfg` beside the controls, and Reset Defaults turns it off again.
- A connection audit in the tests: every link agrees with the map grid, gaps on both sides of a link line up, every
  arrival is clear and does not bounce back, every boat trip can be made in reverse, only the island rooms need a
  boat, and the reef is entered only from its own cluster.

### Changed
- The settings screen is a little more compact to fit the extra rows.

## [0.14.0]

### Added
- The Celestial Court: the Long Wall (brick wall, watchtowers and a ceremonial gate), the Vermilion Palace (a
  marble-terraced hall with a gold double roof), the Clay Army (rows of terracotta soldiers in an excavated pit) and
  Mist River (limestone peaks, drifting mist and a bamboo raft to the islands). It joins the Pearl Tomb by an east exit.
- The Sunrise Isles, reached by raft from Mist River: Floating Gate Cove (red gates standing in the tide), the Sacred
  Peak (a snowcapped mountain and a blossom pond), the Castle of the White Heron and the Quiet Garden (raked gravel,
  a tea house and a koi pond with a red bridge).
- Small animations: koi circling in the Quiet Garden pond, mist banks, and falling blossom petals in the Sunrise Isles.
- A Mist River south exit is reserved for the southern lands to come.

## [0.13.0]

### Added
- The Golden River, reached only by boat from Lantern Harbor or Whitewash Harbor: Reed Landing (a river pier and
  reed beds), the Great Peaks (pyramids and a lion-bodied guardian), the Hall of Pillars (a temple gate, painted
  columns and obelisks) and the Valley of Sleepers (rock-cut cliff tombs). Both harbors now ask where to sail.
- The Snow Kingdom completed: the High Meadows gain east and south exits to the Cliff Monastery (stacked white
  terraces and golden roofs), the Pearl Tomb (white marble tomb, minarets and twin reflecting pools) and the Stair
  Ghats (spired temples, river steps and elephants).
- A lotus-green ground theme with marigolds, a south-edge river, soaring kites over the desert and mountains, and
  sand-coloured wind in the desert.

### Changed
- Mountains are now a ground mark rather than a property of the Himalaya theme, so any room can have them.

## [0.12.0]

### Added
- The Marble Dominion: the Grand Forum (now with a south exit), the Sand Arena (a colosseum and a raked sand ring),
  Aqueduct Road (a road passing under a long aqueduct) and Lantern Harbor (a striped lighthouse and a galley).
- The Olive Coast: the High Citadel (now with a south exit), the Stone Theatre (stepped seating and a stage wall),
  Oracle Cliff (a round shrine beside a misty ravine) and Whitewash Harbor (white and blue houses and a pier on the
  east shore).
- A galley ferries the hero between the two harbors; both will gain routes to the Golden River later.
- New sprites (aqueduct with walkable arches, lighthouse, galley, stage wall, round shrine, whitewashed houses,
  arena), new ground features (sand ring, theatre seats, chasm), an east sea, a pulsing lighthouse lamp and fountain
  spray.

## [0.11.0]

The game is now called **Before Now**, a journey through invented lands drawn from old history, art and culture.

### Added
- Clusters of rooms joined by a link table. First two clusters: the Green Hollows (Deep Wood, Mistletoe Grove, Hillfort
  of the Chalk Horse, and the boat-only Ring of Giants) and the Rimelands (Gale Harbor, Mead Hall, Rune Ridge, Ember
  Forge). The marble forum, the high citadel and the high meadows are kept as the first rooms of later clusters.
- Boats. Walk onto a pier and press E (or click the prompt): the hero walks aboard, the boat sails off, the next room
  fades in, the boat glides into the far dock and the hero steps ashore. Docks with several routes ask where to sail.
  New `Use / Board` control.
- Small animations: chimney, forge and campfire smoke, flickering fires and coals, wind streaks, falling leaves,
  circling gulls, grazing sheep, rocking boats.
- Celtic and Viking sprites: ancient oak with mistletoe, standing stones, trilithons, barrow, roundhouse, cauldron,
  feast table, smithy, ship on the slip, bonfire, currach. Ramparts and a chalk horse are painted into the ground.

### Changed
- Renamed from Pixel Quest. Saves still live in the `pixel_quest` folder so existing saves are found.
- Colours are richer and less washed out (a global grade, plus softer highlights in painted sprites).
- The druid is ragged: patched, torn homespun in faded moss and mud, rope belt, wild hair and a bone-trinketed wreath.
- Saves are version 4. Rooms were renumbered, so older saves start in the Deep Wood.
- The settings screen fits the extra control.

## [0.10.0]

### Added
- A room-based world. The hub is a dark forest ringed by impassable trees with seven gaps; each gap leads to a themed
  room and each room has one gap back. Walking out fades to black, shows the new room's name and places the hero at
  the matching entrance.
- Seven themed rooms: a northern fjord with an ocean, pier and longship; a golden desert with pyramids and an oasis;
  a marble city with a colosseum and fountain; a white coast with a temple; a blossom garden with a torii gate,
  pagoda and koi pond; the high meadows at the foot of snowy peaks; and a jungle with a stepped pyramid.
- Collision: trees, rocks, buildings and water block the hero, who slides along them. Piers and bridges are walkable.
- Props are depth-sorted with the hero, so the hero walks behind trees and buildings and in front of them.
- `canvas.rs` (a small pixel painter), `props.rs` (all sprites) and `rooms.rs` (the room layouts).

### Changed
- Saves are version 3 and store the room. Older saves load into the forest and are moved off any tree.
- The stone border and the single grass field are gone; the HUD now sits on translucent bars over the trees.
- The whole world is painted at art resolution (2x2 render pixels), matching the heroes.

## [0.9.0]

### Changed
- Shorter, sturdier heroes: legs are 30% shorter (`rig::LEG_K`, applied to the leg parts in `hero_parts`), the whole
  figure is drawn a little smaller and the head and hands are larger.
- Breathing at rest: the knees ease, the chest and shoulders rise, the head follows a beat late, and the weight shifts
  slowly from foot to foot. It fades out as the hero starts to move.
- New walk cycle: lifted, bent knee during the swing, heel strike and toe push-off, a flexing stance knee, a bounce
  twice per step and a stronger arm swing.
- Sideways walking keeps a wider stance, leans the body into the step and sways the hips.

## [0.8.0]

### Changed
- Flat 2D projection: the rig is rendered side-on with no lighting, no camera tilt and no surface normals. Each
  material is a flat colour with a lit upper-left rim, a shadowed lower-right rim and a glint on metal, like hand-drawn
  sprites.
- Heroes are drawn in 32 quantized facings (like a sprite sheet) instead of a continuously rotating model. Movement and
  weapon aim stay exact.
- The drawn animation is held at 12 frames per second (`Stepper`); the skeleton still eases every frame, and the start
  of a swing or jump is shown immediately.
- Weapons keep their full length: a `Weapon` bone follows the hand but is turned towards the screen, so spears and
  staffs are no longer foreshortened.

## [0.7.0]

### Changed
- Heroes are rendered at half resolution and drawn at twice the size, so every art pixel is a clean 2x2 block that
  matches the world. The hero is snapped to that grid while moving.
- Flatter 2D look: a lower camera, fewer shading bands, thicker dark outlines, and chunkier weapons and faces so
  details survive the lower resolution.
- Menu heroes use the same pixel size (title and save list) or an exact multiple of it (character select).

## [0.6.1]

### Changed
- Smoother movement: velocity now eases up and down instead of jumping to full speed, turning accelerates and settles,
  and the walk cycle is driven by ground speed so the feet no longer skate. Landing keeps a little forward momentum.
- Pixel-art look for the rig: hard three-band shading with a small highlight on metal and gold, stray pixels cleaned up
  into solid clusters, dark lines wherever one part overlaps another, and a larger head and hands.
- The carried weapon is held beside the body, so faces stay visible from the front.

## [0.6.0]

### Changed
- Heroes are no longer pre-drawn sprites. Each hero is a set of solid parts on a skeleton (`rig.rs`, `heroes.rs`) that is
  posed and rendered every frame at any facing angle and then quantised to the pixel palette. The hero turns through
  every angle instead of four views.
- Animation rebuilt (`anim.rs`): a walk cycle with counter-swinging arms, hip sway and torso twist, strafing and
  backwards steps, a crouch, breathing, and a body that trails and leads the head while turning.
- Jump: squat wind-up, take-off, tuck at the top, reach for the ground, deep landing crouch that eases out, plus dust.
- Weapon swings are posed from anticipation, strike and follow-through key poses: the hero plants their feet, twists
  through the hips and torso, and the weapon stays in the hand the whole time, so the arm moves with it. A fading
  swoosh follows the weapon tip.
- The selected hero on the character screen turns slowly and walks on the spot.

### Removed
- The sprite baker, the weapon overlay and the pixel-by-pixel hero drawing routines.

## [0.5.0]

### Added
- Smooth turning: holding Left or Right rotates the facing continuously instead of snapping between eight directions.
  Movement and weapon aim follow the exact angle; the sprite shows the nearest of the eight views.
- Jump animation: a short squat wind-up, a stretched take-off, a tucked apex, a falling stretch, a squash on landing and dust puffs.

### Changed
- Weapons scaled down to fit the heroes (all under 100 px long).
- Attack animation reworked: the hero now plants their feet and swings in place, rocking back before the strike and lunging
  into it, with a faster, more dynamic arm and trail. Walking and jumping are locked while a swing is in progress.
- Saves store the facing as an `angle` in radians. Older saves with the eight-way `facing` key still load.

## [0.4.1]

### Fixed
- Character select: hovering a hero no longer selects it; only a click (or the arrow keys) does, and hovering just highlights the card.

### Changed
- Weapons redrawn with detailed, shaded art: bearded axe, leaf-bladed short sword, bronze sickle sword, crescent-crowned oak staff and tasselled spear.
- Full swing animation: the hero's arm winds up, strikes and recovers with the weapon. Slashing weapons chop overhead with a fading
  motion trail; thrusting weapons draw back and drive forward with a speed streak.

## [0.4.0]

### Added
- Weapon attack on Space (rebindable): axe, short sword, curved sword, staff and spear, each with its own swing or thrust.

### Changed
- Render resolution doubled again to 1920x1080; menus keep their layout and are drawn at twice the sharpness.
- All heroes redrawn at 64x96 pixels with far more detail; the horned raider and the druid are now unmistakable.
- Character select shows names only (the realms are fictional).
- Save files now record version 2; older saves are converted to the new world size when loaded.

## [0.3.0]

### Added
- Settings screen with rebindable controls (two keys per action), saved to `controls.cfg`.
- Project documentation, MIT license, CI workflow and GitHub templates.

### Changed
- All heroes redesigned: Leif, Gaius, Thutmose, Vercingetorix and Alexander. Existing saves keep their slots, but the hero
  stored in a slot now maps to the new roster by index.

## [0.2.0]

### Added
- Doubled resolution (960x540 virtual screen) with scaling and fullscreen toggle.
- Three save slots and character selection.

### Changed
- More detailed sprite art.

## [0.1.0]

### Added
- Player movement, facing, crouch and jump; title, pause and exit screens.
