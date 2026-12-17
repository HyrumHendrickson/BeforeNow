//! The teachers: one entry each, saying what they offer, what they ask, how the hero's task stands, and what they
//! teach. Talking to anyone runs through `App::talk_to`, which picks the words from the entry's `stage`.
//! A new teacher is one more entry here (and the task's own code beside it).

use super::talk::{Cue, Line};
use crate::characters::{
    DANCER, ELDER, LEIF, MERLIN, MONK, PRIEST, RIDER, SAGE, SENATOR, SENSEI, SHAMAN, THINKER, YOUTH,
};
use crate::druid::DRUID;
use crate::*;

/// How far the hero has come with a teacher.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// Nothing asked yet: the teacher makes the offer, ending in a question.
    Fresh,
    /// The task is taken and not yet done.
    Asked,
    /// The task is done (or there is none): the teacher teaches.
    Ready,
    /// Already taught.
    Taught,
}

pub struct Teacher {
    pub ch: usize,
    pub stage: fn(&App) -> Stage,
    /// The offer, the last line being the question.
    pub offer: &'static [&'static str],
    /// The answer to the question was yes: the task begins.
    pub yes: fn(&mut App),
    /// The answer was no.
    pub no: &'static str,
    pub progress: fn(&App) -> String,
    pub teach: fn(&mut App),
    pub after: fn(&App) -> String,
}

pub fn find(ch: usize) -> Option<&'static Teacher> {
    TEACHERS.iter().find(|t| t.ch == ch)
}

/// For teachers who never ask, or never wait on a task.
fn none(_: &mut App) {}
fn silent(_: &App) -> String {
    String::new()
}

/// The question the druid asks.
const PROMISE: &str =
    "WILL YOU PROMISE ME TO SEEK WISDOM FROM THE WISEST OF MEN ACROSS ALL THE WORLD, AND LEARN FROM THEM?";

/// Seconds of exercise or stillness the philosopher and the monk ask for.
const TASK_SECS: u16 = 60;

pub static TEACHERS: &[Teacher] = &[
    // the old druid of the Mistletoe Grove: the club, and a promise to seek the wise
    Teacher {
        ch: DRUID,
        stage: |a| {
            if a.pr.has(Flag::Promise) {
                Stage::Taught
            } else if a.pr.get(Count::Arms) == 0 {
                Stage::Ready
            } else {
                Stage::Fresh
            }
        },
        offer: &[PROMISE],
        yes: |a| {
            a.pr.set(Flag::Promise);
            a.say_as(DRUID, "THEN GO. YOU HAVE GIVEN YOUR WORD, AND THE OAK WILL REMEMBER IT.");
        },
        no: "THE ROAD WILL STILL BE THERE. ASK ME AGAIN WHEN YOU ARE READY TO GIVE YOUR WORD.",
        progress: silent,
        teach: |a| {
            a.say_lines(vec![
                Line::new(DRUID, "YOU WALK THE OLD ROADS WITH EMPTY HANDS. THE WOODS ARE NOT ALWAYS KIND."),
                Line::new(DRUID, "TAKE THIS OAK CLUB. IT WAS CUT FROM A TREE THE LIGHTNING STRUCK.").cue(Cue::GiveClub),
                Line::new(DRUID, PROMISE).cue(Cue::Ask),
            ])
        },
        after: |_| "THE OAK REMEMBERS YOUR PROMISE. SEEK THE WISE, AND WALK GENTLY, TRAVELLER.".into(),
    },
    // Leif of the Gale Harbor: three wolves for his hunting knife
    Teacher {
        ch: LEIF,
        stage: |a| {
            if a.pr.has(Flag::Knife) {
                Stage::Taught
            } else if a.pr.get(Count::Wolves) >= 3 {
                Stage::Ready
            } else if a.pr.has(Flag::WolfOn) {
                Stage::Asked
            } else {
                Stage::Fresh
            }
        },
        offer: &[
            "WOLVES HAVE BEEN EATING OUR SHEEP, AND WE ARE TIRED OF IT. KILL THE THREE THAT HAUNT THIS HILL, AND MY HUNTING KNIFE IS YOURS. WILL YOU HUNT THEM?",
        ],
        yes: |a| {
            a.pr.set(Flag::WolfOn);
            a.here.encounter_due = true;
            a.say_as(
                LEIF,
                "GOOD. THEY COME DOWN FROM THE HILLS AT DUSK, AND IT IS NEARLY DUSK. WATCH YOURSELF: THEY BITE.",
            );
        },
        no: "THE SHEEP WILL KEEP DYING, STRANGER. COME BACK WHEN YOU ARE READY TO HUNT.",
        progress: |a| {
            format!("THE WOLVES STILL PROWL THESE HILLS. {} MORE TO KILL.", 3 - a.pr.get(Count::Wolves).min(3))
        },
        teach: |a| {
            a.pr.set(Flag::Knife);
            a.say_lines(vec![
                Line::new(LEIF, "THE SHEEP WILL SLEEP SOUNDLY TONIGHT. YOU HAVE A STRONG ARM AND A QUICK EYE."),
                Line::new(LEIF, "TAKE MY HUNTING KNIFE. IT HAS SKINNED A HUNDRED BEASTS.").cue(Cue::GiveKnife),
                Line::new(
                    LEIF,
                    "WHEN A BEAST LIES FALLEN, STAND BESIDE IT AND HOLD R. A TAP STILL LIFTS IT ONTO YOUR SHOULDERS.",
                ),
                Line::new(
                    LEIF,
                    "THE KNIFE TAKES THE MEAT AND LEAVES THE BONES. ASK ME AND I WILL TELL YOU HOW MUCH YOU CARRY.",
                ),
            ])
        },
        after: |a| match a.pr.get(Count::Meat) {
            0 => "YOU CARRY NO MEAT. HUNT, THEN HOLD R BESIDE THE FALLEN BEAST.".into(),
            1 => "YOU CARRY 1 PIECE OF MEAT.".into(),
            m => format!("YOU CARRY {m} PIECES OF MEAT."),
        },
    },
    // the senator on the Triumphal Way: meat for the hungry, then the law
    Teacher {
        ch: SENATOR,
        stage: |a| {
            if a.pr.has(Flag::Law) {
                Stage::Taught
            } else if a.pr.get(Count::Meat) >= super::trials::FEED_NEED {
                Stage::Ready
            } else {
                Stage::Asked
            }
        },
        offer: &[],
        yes: none,
        no: "",
        progress: |a| {
            let (need, have) = (super::trials::FEED_NEED, a.pr.get(Count::Meat));
            let knife =
                if a.pr.has(Flag::Knife) { "" } else { " YOU WILL NEED A KNIFE: THE SEAFARER IN THE NORTH HAS ONE." };
            format!(
                "THE POOR OF THIS CITY GO HUNGRY, AND A CITY THAT LETS ITS PEOPLE STARVE IS NOT A REPUBLIC. BRING ME {need} PORTIONS OF MEAT: HUNT BEASTS AND BUTCHER THEM.{knife} YOU CARRY {have}."
            )
        },
        teach: |a| {
            a.pr.put(Count::Meat, a.pr.get(Count::Meat) - super::trials::FEED_NEED);
            a.pr.set(Flag::Law);
            a.say_all(
                SENATOR,
                &[
                    "THIS WILL FEED A HUNDRED FAMILIES TONIGHT. YOU HAVE DONE WHAT THE SENATE TALKED OF AND NEVER DID.",
                    "THE RIGHTS OF THE CITIZEN COME FROM GOD, NOT MAN.",
                    "THOSE WHO LEAD MUST REMEMBER THAT THEIR PURPOSE IS TO DEFEND THE RIGHTS OF MAN.",
                    "EACH CITIZEN HAS NOT ONLY RIGHTS, BUT RESPONSIBILITIES TO HIS FELLOWS.",
                ],
            );
        },
        after: |_| "REMEMBER: RIGHTS AND RESPONSIBILITIES GO TOGETHER, CITIZEN.".into(),
    },
    // the philosopher of the Running Field: a minute of exercise (`training_step` teaches when it is done)
    Teacher {
        ch: THINKER,
        stage: |a| {
            if a.pr.has(Flag::Wise) {
                Stage::Taught
            } else if a.pr.has(Flag::TrainOn) {
                Stage::Asked
            } else {
                Stage::Fresh
            }
        },
        offer: &[
            "A HEALTHY MIND NEEDS A HEALTHY BODY. EXERCISE ON MY FIELD FOR A FULL MINUTE, THE WAY THE GREAT GAMES DEMAND, AND I WILL TELL YOU WHAT I KNOW. WILL YOU EXERCISE?",
        ],
        yes: |a| {
            a.pr.set(Flag::TrainOn);
            a.say_as(
                THINKER,
                "GOOD. RUN THE TRACK, LEAP AND TUMBLE ON MY FIELD, AND I WILL KEEP COUNT. DO NOT STOP FOR LONG.",
            );
        },
        no: "THE FIELD WILL STILL BE HERE WHEN YOU ARE READY.",
        progress: |a| {
            let left = TASK_SECS - a.pr.get(Count::Train).min(TASK_SECS);
            format!("KEEP MOVING. RUN, LEAP AND TUMBLE ON MY FIELD: {left} MORE SECONDS.")
        },
        teach: none,
        after: |_| "STRIVE TO AVOID KILLING, IF YOU CAN. MEN ARE GIVEN LIFE BY GOD.".into(),
    },
    // the monk of the Lamp Temple: a minute of stillness (`training_step` teaches when it is done)
    Teacher {
        ch: MONK,
        stage: |a| {
            if a.pr.has(Flag::Destiny) {
                Stage::Taught
            } else if a.pr.has(Flag::StillOn) {
                Stage::Asked
            } else {
                Stage::Fresh
            }
        },
        offer: &["TO KNOW YOUR DESTINY YOU MUST FIRST LEARN TO BE STILL. WILL YOU LEARN?"],
        yes: |a| {
            a.pr.set(Flag::StillOn);
            let key = a.controls.hint(Action::Crouch);
            let line = format!("SIT BESIDE THESE STEPS AND HOLD {key}. LET YOUR BREATH SLOW AND YOUR BODY FALL QUIET.");
            a.say_all(
                MONK,
                &[&line, "WHEN YOU HAVE BEEN STILL FOR A WHOLE MINUTE, COME BACK TO THESE STEPS, AND I WILL SPEAK."],
            );
        },
        no: "STILLNESS IS PATIENT. IT WILL FIND YOU AGAIN.",
        progress: |a| {
            let key = a.controls.hint(Action::Crouch);
            let left = TASK_SECS - a.pr.get(Count::Still).min(TASK_SECS);
            format!("SIT STILL BESIDE THESE STEPS AND HOLD {key}: {left} MORE SECONDS.")
        },
        teach: none,
        after: |_| "BE YE THEREFORE PERFECT. WALK ON, PILGRIM.".into(),
    },
    // the priest of the Hall of Pillars: the tombs cleansed and the treasures returned, then religion
    Teacher {
        ch: PRIEST,
        stage: |a| {
            if a.pr.has(Flag::Religion) {
                Stage::Taught
            } else if a.pr.get(Count::Delivered) == 7 {
                Stage::Ready
            } else if a.pr.has(Flag::TombOn) {
                Stage::Asked
            } else {
                Stage::Fresh
            }
        },
        offer: &[
            "ROBBERS HAVE BROKEN INTO THE TOMBS OF THE DEAD. THE GODS WILL NOT SPEAK THROUGH ME WHILE THEIR HOUSES ARE DEFILED. WILL YOU CLEANSE THEM?",
        ],
        yes: |a| a.priest_yes(),
        no: "THE GODS ARE PATIENT. COME BACK WHEN YOU WISH TO LISTEN.",
        progress: |a| {
            if a.pr.get(Count::Tombs) == 3 {
                "THE ROBBERS SPLIT THREE WAYS WITH THE TREASURE: TO THE DELTA, THE GREAT RIVER, AND THE PILLARS. BRING EACH BACK TO THE VALLEY OF THE SLEEPERS.".into()
            } else {
                "THE ROBBERS STILL DEFILE THE TOMBS. CLEANSE THE GREAT PEAKS AND THE VALLEY OF THE SLEEPERS.".into()
            }
        },
        teach: |a| {
            a.pr.set(Flag::Religion);
            let mut lines = vec![
                "YOU HAVE GIVEN THE DEAD BACK THEIR TREASURE, AND ASKED NOTHING FOR IT. THE GODS SEE THIS.",
                "YOU WILL RETURN YOUR PEOPLE TO SAVE THEM.",
                "THIS IS IN SIMILITUDE OF THE GOD WHO WILL SAVE ALL MEN.",
            ];
            if a.pr.get(Count::Arms) < 2 {
                lines.push("YOU MUST CLAIM YOUR INHERITANCE ON THE ISLE OF THE GIANTS.");
            }
            a.say_all(PRIEST, &lines);
        },
        after: |a| {
            if a.pr.get(Count::Arms) < 2 {
                "YOU MUST CLAIM YOUR INHERITANCE ON THE ISLE OF THE GIANTS.".into()
            } else {
                "THE GODS WALK WITH YOU, KING. GO IN PEACE.".into()
            }
        },
    },
    // the sage of the Mist River: the dragon's lair, then the flute lesson (run by `lesson_step`)
    Teacher {
        ch: SAGE,
        stage: |a| {
            if a.pr.has(Flag::Flute) {
                Stage::Taught
            } else if a.pr.has(Flag::DragonDone) {
                Stage::Ready
            } else if a.pr.has(Flag::DragonOn) {
                Stage::Asked
            } else {
                Stage::Fresh
            }
        },
        offer: &["THE FLUTE IS MORE THAN WOOD AND BREATH, AND ITS SONG MUST BE WON FROM THE DRAGON. WILL YOU SEEK IT?"],
        yes: |a| {
            a.pr.set(Flag::DragonOn);
            a.say_all(
                SAGE,
                &[
                    "MUSIC IS THE TAMING OF FIRE AND BREATH. THE ANCIENT DRAGON KNOWS THE OLDEST SONG, AND IT SLEEPS TO THE NORTH OF THE LONG WALL.",
                    "GO TO ITS LAIR. THE DRAGON WILL BREATHE FIRE DOWN THE LANES, SO WATCH THE GLOW ON THE GROUND AND MOVE. LEAP OR ROLL TO PASS THROUGH FLAME.",
                    "TOUCH THE DRAGON, THEN ESCAPE ALIVE. COME BACK TO ME, AND I WILL TEACH YOU.",
                ],
            );
        },
        no: "THE FLUTE WILL WAIT. THE RIVER IS PATIENT.",
        progress: |_| {
            "THE DRAGON SLEEPS NORTH OF THE LONG WALL. TOUCH IT AND ESCAPE ALIVE, AND I WILL TEACH YOU.".into()
        },
        teach: |a| {
            if let Some(f) = a.folk_of(SAGE) {
                f.lesson = Some(0.0);
            }
        },
        after: |_| "THE WIND IS IN YOUR FLUTE NOW. PLAY IT WELL, TRAVELLER.".into(),
    },
    // the master of the White Heron castle: a flower carried and planted unharmed, then fighting
    Teacher {
        ch: SENSEI,
        stage: |a| {
            if a.pr.has(Flag::Fight) {
                Stage::Taught
            } else if a.pr.has(Flag::Planted) {
                Stage::Ready
            } else if a.pr.has(Flag::FlowerOn) {
                Stage::Asked
            } else {
                Stage::Fresh
            }
        },
        offer: &[
            "A BLOW IS WON BEFORE IT IS STRUCK, BY THE FEET AND THE BREATH. BUT FIRST, WILL YOU DO ME A SERVICE OF GENTLENESS?",
        ],
        yes: |a| {
            a.pr.set(Flag::FlowerOn);
            a.say_all(
                SENSEI,
                &[
                    "A FIST WITHOUT GENTLENESS IS ONLY NOISE. TAKE A FLOWER FROM THE PATCH BESIDE ME.",
                    "CARRY IT TO THE ISLAND OF YOUR FOREFATHERS, THE RING OF GIANTS, AND PLANT IT THERE. IT IS DELICATE: ONE BLOW AND IT DIES, AND YOU BEGIN AGAIN.",
                    "PRESS THE GRAB KEY AT THE PATCH TO PICK IT, AND AT THE RING TO PLANT IT.",
                ],
            );
        },
        no: "THE PATH OF THE SWORD IS LONG. COME BACK WHEN YOU ARE READY TO WALK IT.",
        progress: |_| "TAKE A FLOWER FROM THE PATCH, AND PLANT IT IN THE RING OF GIANTS. KEEP IT FROM HARM.".into(),
        teach: |a| {
            a.pr.set(Flag::Fight);
            a.say_all(
                SENSEI,
                &[
                    "YOU CARRIED SOMETHING DELICATE ACROSS THE WORLD WITHOUT BREAKING IT. THAT IS STRENGTH.",
                    "STAND LOW. LET THE WEIGHT FALL INTO YOUR HEELS, AND STRIKE FROM THE HIPS, NOT FROM THE ARM.",
                    "WATCH YOUR ENEMY'S SHOULDERS, NOT HIS BLADE. THE BODY ANNOUNCES THE BLOW BEFORE THE WEAPON DOES.",
                    "YOUR BLOWS NOW FALL HARDER. A TRUE BLADE WILL ADD TO THEM AGAIN.",
                ],
            );
        },
        after: |_| "YOUR ARM IS TRAINED. NOW LET YOUR HEART BE TRAINED AS WELL.".into(),
    },
    // the elder of Shell Beach: the sharks driven out, then sailing
    Teacher {
        ch: ELDER,
        stage: |a| {
            if a.pr.has(Flag::Sail) {
                Stage::Taught
            } else if a.pr.get(Count::Sharks) >= super::sea::NEED {
                Stage::Ready
            } else if a.pr.has(Flag::SharkOn) {
                Stage::Asked
            } else {
                Stage::Fresh
            }
        },
        offer: &[
            "I READ THE WIND AND THE TIDE FOR MY PEOPLE, BUT SHARKS HAVE COME INTO THE SHALLOWS AND NO CHILD CAN GATHER SHELLS. WILL YOU DRIVE THEM OUT?",
        ],
        yes: |a| a.elder_yes(),
        no: "THE SHARKS WILL WAIT FOR YOU. ASK AGAIN WHEN YOU ARE READY.",
        progress: |a| {
            let left = super::sea::NEED - a.pr.get(Count::Sharks).min(super::sea::NEED);
            format!("THE SHARKS STILL HUNT THE SHALLOWS. {left} MORE. WADE IN, BUT WATCH YOUR LEGS.")
        },
        teach: |a| {
            a.pr.set(Flag::Sail);
            a.say_all(
                ELDER,
                &[
                    "THE SHALLOWS ARE SAFE AGAIN, AND THE CHILDREN MAY GATHER SHELLS. YOU HAVE EARNED THE SEA.",
                    "WATCH THE WATER, NOT THE SHORE. THE SEA ALWAYS TELLS YOU WHERE IT WANTS TO GO.",
                    "STAND AT THE END OF A PIER BESIDE A BOAT AND PRESS E. CHOOSE YOUR SHORE, AND THE WIND WILL DO THE REST.",
                    "YOU ARE A SAILOR NOW. GO WELL.",
                ],
            );
        },
        after: |_| "THE SEA REMEMBERS YOU. GO WELL, SAILOR.".into(),
    },
    // the young Maya of the Plaza of Steps: the revolt against the tyrant king, then thanks
    Teacher {
        ch: YOUTH,
        stage: |a| {
            if a.tasks.thanks_due {
                Stage::Ready
            } else if a.pr.has(Flag::Free) {
                Stage::Taught
            } else {
                Stage::Fresh
            }
        },
        offer: &[
            "THE KING TAKES OUR HARVEST AND OUR SONS FOR HIS WARS, AND NO ONE DARES SPEAK. WILL YOU HELP US OVERTHROW HIM?",
        ],
        yes: |a| a.start_revolt(),
        no: "I UNDERSTAND. THE KING STILL RULES, AND MY PEOPLE STILL WAIT.",
        progress: silent,
        teach: |a| a.thank_hero(),
        after: |_| "WE ARE FREE, AND WE WILL NOT FORGET WHO MADE US SO. YOU ARE WELCOME IN OUR PLAZA ALWAYS.".into(),
    },
    // the Maori elder of Tide Landing: the haka (run by `lesson_step`)
    Teacher {
        ch: DANCER,
        stage: |a| if a.pr.has(Flag::Dance) { Stage::Taught } else { Stage::Fresh },
        offer: &["OUR PEOPLE DANCE TO WELCOME FRIENDS AND TO FRIGHTEN ENEMIES. WOULD YOU LEARN TO DANCE?"],
        yes: |a| {
            if let Some(f) = a.folk_of(DANCER) {
                f.lesson = Some(0.0);
            }
        },
        no: "THE EARTH WILL WAIT FOR YOUR FEET.",
        progress: silent,
        teach: none,
        after: |_| "THE EARTH HEARS YOUR FEET, WARRIOR.".into(),
    },
    // the horse master of the Glazed Gate: the warlord's keep broken, then riding
    Teacher {
        ch: RIDER,
        stage: |a| {
            if a.pr.has(Flag::Ride) {
                Stage::Taught
            } else if a.pr.get(Count::Keep) == 7 {
                Stage::Ready
            } else if a.pr.has(Flag::KeepOn) {
                Stage::Asked
            } else {
                Stage::Fresh
            }
        },
        offer: &[
            "I BREED THE FASTEST HORSES BETWEEN THE TWO RIVERS, BUT THE WARLORD SHAMASH-DAN TAKES THEM, AND TAXES MY PEOPLE TO RUIN. WILL YOU BREAK HIS KEEP?",
        ],
        yes: |a| a.rider_yes(),
        no: "THE KEEP WILL STILL STAND WHEN YOU ARE READY. THE HORSES ARE PATIENT.",
        progress: |_| {
            "THE WARLORD SHAMASH-DAN STILL SITS IN HIS KEEP, SOUTH OF THE BULL PALACE. FIGHT YOUR WAY THROUGH THE GATE AND THE BARRACKS TO HIS THRONE HALL.".into()
        },
        teach: |a| a.teach_riding(),
        after: |_| "TREAT HER WELL, AND SHE WILL CARRY YOU TO THE EDGE OF THE WORLD.".into(),
    },
    // the medicine man of the Spirit Field: the graves held for a minute, then fire
    Teacher {
        ch: SHAMAN,
        stage: |a| {
            if a.pr.has(Flag::Fire) {
                Stage::Taught
            } else if a.tasks.raid_won {
                Stage::Ready
            } else {
                Stage::Fresh
            }
        },
        offer: &[
            "I KEEP THE SACRED GRAVES OF MY PEOPLE. A RIVAL TRIBE HAS BEEN RAIDING MY STORES, AND NOW THEY EYE THE GRAVES. PROTECT THE GRAVEYARD FROM THEM FOR A MINUTE AND I WILL TEACH YOU THE SECRET OF FIRE. WILL YOU?",
        ],
        yes: |a| a.start_raid(),
        no: "THE GRAVES WILL WAIT. COME BACK WHEN YOUR HEART IS READY.",
        progress: silent,
        teach: |a| a.teach_fire(),
        after: |_| "THE FIRE IS YOURS NOW. FEED IT, AND IT WILL KEEP YOU.".into(),
    },
    // Merlin, in the clearing once the hero has learned from everyone: the crowning
    Teacher {
        ch: MERLIN,
        stage: |a| if a.pr.has(Flag::Crowned) { Stage::Taught } else { Stage::Ready },
        offer: &[],
        yes: none,
        no: "",
        progress: silent,
        teach: |a| a.begin_coronation(),
        after: |_| "GO, KING ARTHUR. YOUR PEOPLE ARE WAITING.".into(),
    },
];
