//! Keeps what the program warns of, so that `smoke.json` can tell: nobody reads the whole log of a farm run.

use bevy::{
    app::App,
    log::{
        BoxedLayer, Level,
        tracing::{Event, Subscriber, field::Field, field::Visit},
        tracing_subscriber::layer::{Context, Layer},
    },
};
use std::{collections::BTreeMap, fmt::Debug, sync::Mutex};

/// Different ones only, and how often each came.
static HEARD: Mutex<BTreeMap<(Level, String), u32>> = Mutex::new(BTreeMap::new());
/// A message with a number in it may come in a thousand forms.
const MOST: usize = 60;

struct Ear;
impl<S: Subscriber> Layer<S> for Ear {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let level = *event.metadata().level();
        if level != Level::ERROR && level != Level::WARN {
            return;
        }
        let mut text = Text(String::new());
        event.record(&mut text);
        let mut text = text.0;
        if let Some((cut, _)) = text.char_indices().nth(400) {
            text.truncate(cut);
        }
        if let Ok(mut heard) = HEARD.lock() {
            let key = (level, text);
            if heard.len() < MOST || heard.contains_key(&key) {
                *heard.entry(key).or_default() += 1;
            }
        }
    }
}
struct Text(String);
impl Visit for Text {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" {
            self.0.insert_str(0, &format!("{value:?} "));
        } else if !field.name().starts_with("log.") {
            self.0.push_str(&format!("{}={value:?} ", field.name()));
        }
    }
}

/// For `LogPlugin::custom_layer`.
pub fn ear(_: &mut App) -> Option<BoxedLayer> {
    Some(Box::new(Ear))
}
/// `3x something went wrong`.
pub fn heard(level: Level) -> Vec<String> {
    let Ok(heard) = HEARD.lock() else { return Vec::new() };
    heard.iter().filter(|(k, _)| k.0 == level).map(|((_, text), n)| format!("{n}x {}", text.trim())).collect()
}
