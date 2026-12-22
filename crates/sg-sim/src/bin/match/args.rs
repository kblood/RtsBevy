use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};

pub struct Args(Vec<String>);
impl Args {
    pub fn new() -> Args {
        Args(std::env::args().skip(1).collect())
    }
    pub fn flag(&self, name: &str) -> bool {
        self.0.iter().any(|a| a == name)
    }
    /// All words after `name` up to the next `--`.
    pub fn words(&self, name: &str) -> &[String] {
        let Some(at) = self.0.iter().position(|a| a == name) else { return &[] };
        let rest = &self.0[at + 1..];
        &rest[..rest.iter().position(|a| a.starts_with("--")).unwrap_or(rest.len())]
    }
    pub fn text(&self, name: &str) -> Option<&str> {
        self.words(name).first().map(String::as_str)
    }
    pub fn list(&self, name: &str) -> Vec<&str> {
        self.words(name).iter().flat_map(|w| w.split(',')).map(str::trim).filter(|w| !w.is_empty()).collect()
    }
    pub fn number(&self, name: &str, otherwise: u32) -> u32 {
        self.text(name).and_then(|t| t.parse().ok()).unwrap_or(otherwise)
    }
    /// Half of the machine, unless told otherwise.
    pub fn threads(&self) -> usize {
        let half = std::thread::available_parallelism().map_or(2, |n| n.get().div_ceil(2)) as u32;
        self.number("--threads", half).max(1) as usize
    }
}

/// Does `one` for each number below `many`, several at once; the answers in order.
pub fn side_by_side<T: Send>(many: usize, threads: usize, one: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, T)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads.min(many) {
            s.spawn(|| {
                loop {
                    let nr = next.fetch_add(1, Ordering::Relaxed);
                    if nr >= many {
                        break;
                    }
                    let answer = one(nr);
                    if let Ok(mut d) = done.lock() {
                        d.push((nr, answer));
                    }
                }
            });
        }
    });
    let mut all = done.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner);
    all.sort_by_key(|a| a.0);
    all.into_iter().map(|a| a.1).collect()
}
