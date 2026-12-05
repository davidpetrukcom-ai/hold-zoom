use horizon_mod_sdk::{
    Mod, Registration,
    input::{self, Event},
    render::{self, Zoom},
    storage,
};

const KEY: &str = "zoom";
const FILE: &str = "zoom.txt";
const MIN: f32 = 1.5;
const MAX: f32 = 10.0;
const DEFAULT: f32 = 4.0;

struct HoldZoom {
    factor: f32,
    held: bool,
    latched: bool,
    applied: bool,
    dirty: bool,
}

impl HoldZoom {
    fn active(&self) -> bool {
        self.held || self.latched
    }

    fn apply(&mut self) {
        let on = self.active();
        let (factor, turn) = if on {
            (self.factor, (1.0 / self.factor.sqrt()).clamp(0.1, 1.0))
        } else {
            (1.0, 1.0)
        };
        render::set_zoom(Zoom { factor, smooth: true, turn });
        if on != self.applied {
            input::claim_wheel(on);
            self.applied = on;
        }
        if !on && self.dirty {
            let _ = storage::set(FILE, format!("factor={:.2}\n", self.factor).as_bytes());
            self.dirty = false;
        }
    }
}

fn load() -> f32 {
    storage::get(FILE)
        .and_then(|v| String::from_utf8(v).ok())
        .and_then(|t| {
            t.lines()
                .find_map(|l| l.strip_prefix("factor=").and_then(|v| v.trim().parse::<f32>().ok()))
        })
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(MIN, MAX))
        .unwrap_or(DEFAULT)
}

impl Mod for HoldZoom {
    fn init() -> Result<(Self, Registration), String> {
        input::register_key(KEY, "Zoom (halten)", "key.keyboard.c")?;
        Ok((
            HoldZoom { factor: load(), held: false, latched: false, applied: false, dirty: false },
            Registration::new().command("zoom").on_tick(),
        ))
    }

    fn tick(&mut self, _tick: u64) {
        let mut changed = false;
        for event in input::poll() {
            match event {
                Event::KeyDown(name) if name == KEY => {
                    self.held = true;
                    changed = true;
                }
                Event::KeyUp(name) if name == KEY => {
                    self.held = false;
                    changed = true;
                }
                Event::Wheel(steps) if self.active() => {
                    let steps = if steps.is_finite() { steps.clamp(-3.0, 3.0) } else { 0.0 };
                    self.factor = (self.factor * 1.2f32.powf(steps)).clamp(MIN, MAX);
                    self.dirty = true;
                    changed = true;
                }
                _ => {}
            }
        }
        if changed {
            self.apply();
        }
    }

    fn command(&mut self, _name: &str, args: &str) -> Result<Option<String>, String> {
        match args.trim() {
            "" => self.latched = !self.latched,
            "off" => self.latched = false,
            other => {
                let v: f32 = other
                    .parse()
                    .ok()
                    .filter(|v: &f32| v.is_finite())
                    .ok_or_else(|| "Use /zoom, /zoom off or /zoom <1.5-10>".to_string())?;
                self.factor = v.clamp(MIN, MAX);
                self.latched = true;
                self.dirty = true;
            }
        }
        self.apply();
        Ok(Some(if self.active() {
            format!("Zoom on (x{:.1})", self.factor)
        } else {
            "Zoom off".to_string()
        }))
    }
}

horizon_mod_sdk::export_mod!(HoldZoom);
