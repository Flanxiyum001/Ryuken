//! Keeps the wallpaper cheap. It watches what each frame costs and trades sharpness, then frame rate,
//! then motion itself, until the wallpaper uses only a small share of the machine.

/// Share of full resolution, and how many times slower than the chosen frame rate.
const LEVELS: [(f32, f32); 7] = [(1.0, 1.0), (0.75, 1.0), (0.6, 1.0), (0.5, 1.5), (0.4, 2.0), (0.3, 2.0), (0.25, 3.0)];
const TOO_MUCH: f32 = 0.35;
const PLENTY: f32 = 0.18;

pub struct Governor { fps: f32, level: usize, cost: f32, seen: u32, calm: f32, patience: f32, climbed: f32, pub still: bool }

impl Governor {
    /// `start` is where to begin on the ladder: 0 is full quality.
    pub fn new(fps: f32, start: usize) -> Self { Governor { fps, level: start, cost: 0.0, seen: 0, calm: 0.0, patience: 4.0, climbed: f32::MAX, still: fps <= 0.0 } }
    pub fn scale(&self) -> f32 { LEVELS[self.level].0 }
    /// Seconds between frames.
    pub fn interval(&self) -> f32 { LEVELS[self.level].1 / self.fps.max(1.0) }
    /// Tell it what a frame cost in seconds. True when the picture size changed.
    pub fn spent(&mut self, cost: f32) -> bool {
        self.seen += 1;
        // The first frames pay for loading, not drawing.
        if self.seen <= 4 { return false }
        self.cost = if self.seen == 5 { cost } else { self.cost + (cost.min(1.0) - self.cost) * 0.12 };
        let gap = self.interval();
        self.climbed += gap;
        if self.seen < 14 { return false }
        let before = self.scale();
        if self.cost > gap * TOO_MUCH {
            // A climb that did not last means this level is home, so wait longer before trying again.
            if self.climbed < 8.0 { self.patience = (self.patience * 2.0).min(600.0) }
            if self.level + 1 < LEVELS.len() { self.go(self.level + 1) } else if self.cost > gap * 0.7 { self.still = true }
        } else if self.level > 0 {
            let up = LEVELS[self.level - 1];
            let guess = self.cost * (up.0 / before).powi(2) / (up.1 / self.fps.max(1.0));
            self.calm = if guess < PLENTY { self.calm + gap } else { 0.0 };
            if self.calm > self.patience { self.go(self.level - 1); self.climbed = 0.0 }
        }
        self.scale() != before
    }
    fn go(&mut self, level: usize) { self.level = level; self.seen = 0; self.calm = 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A machine where a full-size frame takes `full` seconds.
    fn run(g: &mut Governor, full: f32, seconds: f32) -> f32 { let mut t = 0.0; let mut moves = 0.0; while t < seconds && !g.still { if g.spent(full * g.scale().powi(2)) { moves += 1.0 } t += g.interval() } moves }
    #[test] fn a_fast_machine_stays_sharp() { let mut g = Governor::new(60.0, 0); run(&mut g, 0.002, 60.0); assert_eq!(g.scale(), 1.0) }
    #[test] fn a_slow_machine_settles_under_budget() {
        for full in [0.02, 0.05, 0.1, 0.2] { let mut g = Governor::new(30.0, 0); run(&mut g, full, 60.0); assert!(!g.still && full * g.scale().powi(2) <= g.interval() * TOO_MUCH * 1.05, "{full}"); assert!(run(&mut g, full, 600.0) <= 8.0, "{full} keeps changing") }
    }
    #[test] fn a_hopeless_machine_gets_a_still() { let mut g = Governor::new(30.0, 5); run(&mut g, 3.0, 60.0); assert!(g.still) }
    #[test] fn it_recovers_when_the_machine_is_free_again() { let mut g = Governor::new(30.0, 0); run(&mut g, 0.2, 20.0); assert!(g.scale() < 1.0); run(&mut g, 0.002, 600.0); assert_eq!(g.scale(), 1.0) }
}
