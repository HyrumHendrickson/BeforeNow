//! Talk: lines said by people one after another, things that happen as a line is shown (`Cue`), and yes or no questions.
//! What each teacher says and does is in `teachers.rs`.

use super::teachers::{self, Stage};
use crate::*;

/// Something that happens as a line is shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    /// The line is a question: the YES and NO buttons come up.
    Ask,
    /// The druid hands over the oak club.
    GiveClub,
    /// Leif hands over his hunting knife.
    GiveKnife,
    /// The medicine man strikes a fire for the hero to see.
    ShowFire,
}

/// The talk going on: the line on screen (text, seconds left) and the lines to come, who is speaking (None: a stranger
/// whose name is not known yet), the key hint shown, whether the use key was spent this frame ending a talk, the
/// question being asked (who asks, 0 yes / 1 no selected), and seconds into a hand-over.
#[derive(Default)]
pub struct Talk {
    pub line: Option<(String, f32)>,
    pub queue: Vec<Line>,
    pub who: Option<usize>,
    pub hint: Option<String>,
    pub cancel: bool,
    pub ask: Option<(usize, usize)>,
    pub give: Option<f32>,
}

/// One line: who says it, what, and what happens as it shows.
pub struct Line {
    pub who: usize,
    pub text: String,
    pub cue: Option<Cue>,
}

impl Line {
    pub fn new(who: usize, text: &str) -> Line {
        Line { who, text: text.to_owned(), cue: None }
    }

    pub fn cue(mut self, cue: Cue) -> Line {
        self.cue = Some(cue);
        self
    }
}

/// Where the two answer buttons of a question stand.
pub(crate) fn ask_rects() -> [(f32, f32, f32, f32); 2] {
    [(VW / 2.0 - 140.0, VH - 92.0, 130.0, 32.0), (VW / 2.0 + 10.0, VH - 92.0, 130.0, 32.0)]
}

impl App {
    /// The figure `ch` says `text`. A name is only heard once: the first time, they begin with "I AM <NAME>.", and
    /// until then the box says STRANGER.
    pub(crate) fn say_as(&mut self, ch: usize, text: &str) {
        let known = self.pr.met.has(ch);
        let full = if known { text.to_owned() } else { format!("I AM {}. {}", CHARS[ch].name, text) };
        self.pr.met.set(ch);
        self.talk.who = known.then_some(ch);
        let secs = (2.5 + full.len() as f32 * 0.06).min(9.0);
        self.talk.line = Some((full.trim().to_owned(), secs));
    }

    /// Lines said one after the other, each once the last has been read.
    pub(crate) fn say_lines(&mut self, lines: Vec<Line>) {
        self.talk.queue = lines;
        self.talk.queue.reverse();
        self.next_line();
    }

    /// Several lines by one figure.
    pub(crate) fn say_all(&mut self, ch: usize, lines: &[&str]) {
        self.say_lines(lines.iter().map(|l| Line::new(ch, l)).collect());
    }

    /// The next queued line, once the last one has been read.
    pub(crate) fn next_line(&mut self) {
        if self.talk.line.is_some() {
            return;
        }
        let Some(line) = self.talk.queue.pop() else { return };
        match line.cue {
            Some(Cue::Ask) => self.talk.ask = Some((line.who, 0)),
            Some(Cue::GiveClub) => {
                self.talk.give = Some(0.0);
                self.pr.put(Count::Arms, self.pr.get(Count::Arms).max(1));
            }
            Some(Cue::GiveKnife) => self.talk.give = Some(0.0),
            Some(Cue::ShowFire) => {
                if let Some(f) = self.here.folk.iter().find(|f| f.ch == line.who) {
                    self.here.fires.push(f.pos + vec2(-16.0, 14.0));
                }
            }
            None => {}
        }
        self.say_as(line.who, &line.text);
    }

    /// The use key ends the talk (or skips to the next line; on a question it answers no). Spent for this frame.
    pub(crate) fn talk_cancel_step(&mut self) {
        self.talk.cancel = false;
        if self.talk.line.is_some() && self.fade.is_none() && self.controls.pressed(Action::Use) {
            self.talk.cancel = true;
            self.talk.line = None;
            if let Some((ch, _)) = self.talk.ask.take() {
                self.answer(ch, false);
            }
        }
    }

    /// The hero talks to figure `ch`: what they say depends on where the hero is in their task.
    pub(crate) fn talk_to(&mut self, ch: usize) {
        let Some(t) = teachers::find(ch) else {
            self.say_as(ch, "");
            return;
        };
        match (t.stage)(self) {
            Stage::Fresh => {
                // the offer ends in the question
                let mut lines: Vec<Line> = t.offer.iter().map(|l| Line::new(ch, l)).collect();
                if let Some(last) = lines.pop() {
                    lines.push(last.cue(Cue::Ask));
                }
                self.say_lines(lines);
            }
            Stage::Asked => {
                let text = (t.progress)(self);
                self.say_as(ch, &text);
            }
            Stage::Ready => (t.teach)(self),
            Stage::Taught => {
                let text = (t.after)(self);
                self.say_as(ch, &text);
            }
        }
    }

    /// Figure `ch` has walked up to the hero: they speak only if they have something to give.
    pub(crate) fn arrive(&mut self, ch: usize) {
        if teachers::find(ch).is_some_and(|t| (t.stage)(self) == Stage::Ready) {
            self.talk_to(ch);
        }
    }

    /// The hero answers `ch`'s question.
    fn answer(&mut self, ch: usize, yes: bool) {
        let Some(t) = teachers::find(ch) else { return };
        if yes {
            (t.yes)(self);
        } else {
            self.say_as(ch, t.no);
        }
    }

    /// Answering a question: mouse, Y and N, or the arrows and Enter.
    pub(crate) fn ask_step(&mut self, mouse: Vec2, click: bool) {
        let Some((ch, mut sel)) = self.talk.ask else { return };
        if let Some(t) = self.talk.line.as_mut() {
            t.1 = 99.0;
        }
        let rects = ask_rects();
        for (n, r) in rects.iter().enumerate() {
            if in_rect(mouse, r.0, r.1, r.2, r.3) {
                sel = n;
            }
        }
        let k = |c| is_key_pressed(c);
        if k(KeyCode::Left) || k(KeyCode::Right) || k(KeyCode::Up) || k(KeyCode::Down) {
            sel = 1 - sel;
        }
        let hover = rects.iter().any(|r| in_rect(mouse, r.0, r.1, r.2, r.3));
        let answer = if k(KeyCode::Y) {
            Some(0)
        } else if k(KeyCode::N) {
            Some(1)
        } else if k(KeyCode::Enter) || k(KeyCode::Space) || (click && hover) {
            Some(sel)
        } else {
            None
        };
        self.talk.ask = Some((ch, sel));
        if let Some(a) = answer {
            self.talk.ask = None;
            self.talk.line = None;
            self.answer(ch, a == 0);
        }
    }

    /// The figure `ch` standing in this room, if any.
    pub(crate) fn folk_of(&mut self, ch: usize) -> Option<&mut folk::Folk> {
        self.here.folk.iter_mut().find(|f| f.ch == ch)
    }
}
