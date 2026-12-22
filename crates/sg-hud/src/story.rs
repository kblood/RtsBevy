//! Lessons and chapters on the screen: who speaks now, and the list of what to do. What it all means is known in `sg-story`.

use crate::{clicks::Do, words as say};
use sg_canvas::{Aim, Aims, Speech, Tip};
use sg_contract::Words;
use sg_story::{Face, GoalNow, Say};
use sg_view::Game;
use std::collections::VecDeque;

/// Lines wait for each other; the first one is on the screen.
#[derive(Default)]
pub(crate) struct Talk {
    /// Seconds each still stays.
    lines: VecDeque<(Face, Words, f32)>,
}
impl Talk {
    /// `gone`: seconds since the last frame, 0 while the game stands still. True if there is something new to show.
    pub fn hear(&mut self, game: &Game, gone: f32) -> bool {
        let before = self.lines.len();
        for says in &game.says {
            if let Say::Line { who, words, secs } = says {
                self.lines.push_back((*who, *words, *secs as f32));
            }
        }
        let new = before != self.lines.len();
        let Some(first) = self.lines.front_mut() else { return new };
        first.2 -= gone;
        if first.2 <= 0.0 {
            self.lines.pop_front();
            return true;
        }
        new
    }
    pub fn hush(&mut self) {
        self.lines.pop_front();
    }
    pub fn speech(&self, lang: usize) -> Option<Speech<Do>> {
        let (who, words, _) = self.lines.front()?;
        Some(Speech {
            icon: who.portrait().map_or_else(|| "ui.tide".into(), |key| format!("kind.{key}")),
            name: who.name()[lang].into(),
            text: words[lang].into(),
            act: Some(Do::Hush),
            tip: Tip::new("", say::HUSH[lang]),
        })
    }
}

/// What this step asks for, and the extra ones of earlier steps that are still open.
pub(crate) fn aims(game: &Game, lang: usize) -> Option<Aims<Do>> {
    let tale = game.tale.as_ref()?;
    let chapter = tale.chapter()?;
    let now = |g: &GoalNow| chapter.goals.get(g.nr).is_some_and(|c| c.step == tale.step()) || g.extra && !g.done;
    let row = |g: GoalNow| {
        let count = match () {
            _ if g.done => String::new(),
            _ if g.clock => {
                let left = (g.need - g.have).max(0);
                format!("{}:{:02}", left / 60, left % 60)
            }
            _ if g.need > 1 => format!("{}/{}", g.have, g.need),
            _ => String::new(),
        };
        Aim {
            text: g.text[lang].into(),
            count,
            done: g.done,
            extra: g.extra,
            act: g.place.map(|p| Do::Next(vec![p.0])),
            tip: Tip::new("", if g.extra { say::EXTRA[lang] } else { "" }),
        }
    };
    let rows: Vec<Aim<Do>> = tale.goals().into_iter().filter(now).map(row).collect();
    (!rows.is_empty()).then(|| Aims { title: chapter.name[lang].into(), rows })
}
