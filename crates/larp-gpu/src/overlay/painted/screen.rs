//! The counter of the frames shown, F12's (`super::super::perf::counter_shown`), apart from F9's
//! panel: the frames counted as larp-more-better's in-game HUD counts them, the generated ones
//! included; a rough figure, not a measure. At each of the title's frames, the time
//! since the one before divided by the frames frame generation shows for it is one sample; the
//! rate and the frame time are the mean of the last 60 samples, the 1 % low that of the slowest
//! hundredth of the last 600 (at most six). A gap (a load, a pause) starts the count anew, as a
//! load does there. Painted as the small panel is (`super::small`), in the same corner: a dot of
//! the rate's colour ([`colour_of`]), the rate (60 at most) and the frame time, and the 1 % low.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use super::super::panels::{self, Part};
use super::canvas::{Align, Canvas};
use super::paint::{O_LABEL, O_WHITE};
use super::small::scale;

/// The samples the rate and the frame time are the mean of.
const MEAN_OF: usize = 60;
/// The samples the 1 % low is taken from.
const LOW_WINDOW: usize = 600;
/// At most this many slowest samples make the 1 % low.
const WORST_MAX: usize = LOW_WINDOW / 100;
/// How often the counter is painted anew.
const EVERY: Duration = Duration::from_millis(500);
/// A frame this long or longer (a load, a pause, the menu) starts the count anew.
const GAP_MS: f32 = 500.0;
/// After the counter shows or the count starts anew, frames are not counted for this long.
const WARM_MS: f64 = 2000.0;

/// The rate's colours: violet above 60, green from 51, yellow from 46, orange from 41, red under.
const OVER: [u8; 3] = [178, 120, 255];
const GOOD: [u8; 3] = [86, 214, 140];
const FAIR: [u8; 3] = [250, 226, 80];
const LOW: [u8; 3] = [255, 150, 56];
const POOR: [u8; 3] = [255, 92, 88];

/// The highest rate the counter shows.
const SHOWN_MAX: f64 = 60.0;

struct Recorder {
    start: Instant,
    last_frame: Option<Instant>,
    /// The last samples (ms each), the newest at the back.
    samples: VecDeque<f32>,
    /// Frames are counted from then on (ms since `start`).
    counted_from: f64,
    last_paint: f64,
    to_paint: Sender<Shot>,
}

static RECORDER: Mutex<Option<Recorder>> = Mutex::new(None);

/// What the counter is painted from.
#[derive(Clone)]
struct Shot {
    fps: f64,
    frame_ms: f64,
    low1_fps: f64,
    /// Whether any sample counts yet (until then the figures show "--").
    counted: bool,
    height: u32,
}

/// One of the title's frames reached the host's present, while the counter shows.
pub(in crate::overlay) fn frame() {
    let mut held = RECORDER.lock().unwrap_or_else(|e| e.into_inner());
    // (Read again under the lock that hiding the counter takes, as the small panel does.)
    if !super::super::perf::counter_shown() {
        return;
    }
    let r = held.get_or_insert_with(|| Recorder {
        start: Instant::now(),
        last_frame: None,
        samples: VecDeque::with_capacity(LOW_WINDOW + 1),
        counted_from: WARM_MS,
        last_paint: -1e9,
        to_paint: painter(),
    });
    let at = Instant::now();
    let now = at.duration_since(r.start).as_secs_f64() * 1000.0;
    let (times, _, _, _) = super::super::perf::generation();
    if let Some(last) = r.last_frame.replace(at) {
        let ms = at.duration_since(last).as_secs_f32() * 1000.0;
        if ms >= GAP_MS {
            r.samples.clear();
            r.counted_from = now + WARM_MS;
        } else if ms > 0.0 && now >= r.counted_from {
            r.samples.push_back(ms / times.max(1) as f32);
            if r.samples.len() > LOW_WINDOW {
                r.samples.pop_front();
            }
        }
    }
    if now - r.last_paint < EVERY.as_secs_f64() * 1000.0 {
        return;
    }
    r.last_paint = now;
    let shot = r.shot();
    let _ = r.to_paint.send(shot);
}

/// F12 showed or hid the counter: hidden, the record goes with it.
pub(super) fn shown(on: bool) {
    if !on {
        *RECORDER.lock().unwrap_or_else(|e| e.into_inner()) = None;
        super::super::hide_corner();
    }
}

impl Recorder {
    fn shot(&self) -> Shot {
        let (_, height) = super::output();
        let n = self.samples.len().min(MEAN_OF);
        if n == 0 {
            return Shot { fps: 0.0, frame_ms: 0.0, low1_fps: 0.0, counted: false, height };
        }
        let mean = self.samples.iter().rev().take(n).map(|&ms| f64::from(ms)).sum::<f64>() / n as f64;
        Shot {
            fps: 1000.0 / mean,
            frame_ms: mean,
            low1_fps: 1000.0 / worst_mean(&self.samples),
            counted: true,
            height,
        }
    }
}

/// The mean of the slowest hundredth of `samples` (one at least, [`WORST_MAX`] at most).
fn worst_mean(samples: &VecDeque<f32>) -> f64 {
    let k = samples.len().div_ceil(100).clamp(1, WORST_MAX);
    let mut worst = [0.0f32; WORST_MAX];
    for &ms in samples {
        if ms > worst[k - 1] {
            let mut i = k - 1;
            while i > 0 && worst[i - 1] < ms {
                worst[i] = worst[i - 1];
                i -= 1;
            }
            worst[i] = ms;
        }
    }
    worst[..k].iter().map(|&v| f64::from(v)).sum::<f64>() / k as f64
}

/// The dot's colour for a rate, as rounded for showing: violet above 60 (the counter shows 60),
/// green from 51 to 60, yellow from 46, orange from 41, red under 41.
fn colour_of(fps: f64) -> [u8; 3] {
    let n = fps.round();
    if n > SHOWN_MAX {
        OVER
    } else if n >= 51.0 {
        GOOD
    } else if n >= 46.0 {
        FAIR
    } else if n >= 41.0 {
        LOW
    } else {
        POOR
    }
}

/// A rate as shown: rounded, 60 at most.
fn shown_rate(fps: f64) -> f64 {
    fps.round().min(SHOWN_MAX)
}

/// Starts the painting thread; it ends when the recorder (the sender) goes.
fn painter() -> Sender<Shot> {
    let (to, from) = std::sync::mpsc::channel::<Shot>();
    let _ = std::thread::Builder::new()
        .name("larp-shown-counter".into())
        .spawn(move || paint_loop(from));
    to
}

fn paint_loop(from: Receiver<Shot>) {
    while let Ok(mut s) = from.recv() {
        // Only the newest.
        while let Ok(newer) = from.try_recv() {
            s = newer;
        }
        if RECORDER.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
            continue;
        }
        let mut canvas = paint(&s);
        super::shade(&mut canvas.px, canvas.w, |_| 0.9 * panels::opacity());
        let strip = std::sync::Arc::new((canvas.w, canvas.h, super::straight(&canvas.px)));
        // Under the record's lock, which a change of size takes: a picture made as the counter is
        // hidden is not shown after.
        let held = RECORDER.lock().unwrap_or_else(|e| e.into_inner());
        if held.is_some() && super::super::perf::counter_shown() {
            super::super::show_painted_in_corner(super::shows(strip));
        }
    }
}

/// The counter: the dot, "60 FPS · 16.7 ms", and unless hidden "1% 48".
fn paint(s: &Shot) -> Canvas {
    let k = scale(s.height) * panels::scale();
    let dash = |v: String| if s.counted { v } else { "--".into() };
    // (Text, weight, colour, room before it.)
    let mut parts: Vec<(String, i32, [u8; 3], f32)> = vec![
        (dash(format!("{:.0}", shown_rate(s.fps))), 600, O_WHITE, 0.0),
        ("FPS".into(), 400, O_LABEL, 6.0),
        ("·".into(), 400, O_LABEL, 8.0),
        (dash(format!("{:.1}", s.frame_ms)), 600, O_WHITE, 8.0),
        ("ms".into(), 400, O_LABEL, 6.0),
    ];
    if panels::shows(Part::SmallDetail) && s.counted {
        parts.push(("1%".into(), 400, O_LABEL, 14.0));
        parts.push((format!("{:.0}", shown_rate(s.low1_fps)), 600, O_WHITE, 6.0));
    }
    let size = 18.0;
    let pad = 14.0;
    let dot_r = 4.5;
    let h = ((16.0 + 18.0) * k).ceil() as u32;
    let mut c = Canvas::new((1400.0 * k).ceil() as u32, h);
    c.k = k;
    let mid = 8.0 + 9.0;
    let dot = if s.counted { colour_of(s.fps) } else { O_LABEL };
    c.disc((pad + dot_r) * k, mid * k, dot_r * k, dot);
    let mut x = pad + 2.0 * dot_r + 10.0;
    for (t, weight, colour, gap) in &parts {
        x += *gap;
        // (As the small panel: the figures are drawn larger, and Bahnschrift sits lower.)
        let (drawn, lift) = if *weight >= 600 { (size * super::canvas::FIGURES, 1.5) } else { (size, 0.0) };
        let top = mid - lift - drawn * 0.62;
        x += c.text(x * k, top * k, size * k, *weight, *colour, 1.0, Align::Left, t) / k;
    }
    // Cut to what it took: the same room at both ends.
    let w = (((x + pad) * k).ceil() as u32).min(c.w);
    let mut out = Canvas::new(w, h);
    out.k = k;
    for row in 0..h {
        let from = (row * c.w * 4) as usize;
        let to = (row * w * 4) as usize;
        out.px[to..to + (w * 4) as usize].copy_from_slice(&c.px[from..from + (w * 4) as usize]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(values: &[f32]) -> VecDeque<f32> {
        values.iter().copied().collect()
    }

    /// As larp-more-better's: the slowest hundredth, one at least, six at most.
    #[test]
    fn the_low_is_the_slowest_hundredth() {
        assert_eq!(worst_mean(&of(&[10.0, 20.0])), 20.0);
        let mut v: Vec<f32> = vec![10.0; 600];
        for i in 0..6 {
            v[i * 100 + 7] = 50.0;
        }
        assert_eq!(worst_mean(&of(&v)), 50.0);
        v[3] = 100.0;
        assert!((worst_mean(&of(&v)) - (100.0 + 5.0 * 50.0) / 6.0).abs() < 1e-9);
    }

    #[test]
    fn colours_follow_the_rate() {
        assert_eq!(colour_of(66.0), OVER);
        assert_eq!(colour_of(60.4), GOOD);
        assert_eq!(colour_of(51.0), GOOD);
        assert_eq!(colour_of(50.0), FAIR);
        assert_eq!(colour_of(46.0), FAIR);
        assert_eq!(colour_of(45.0), LOW);
        assert_eq!(colour_of(41.0), LOW);
        assert_eq!(colour_of(40.0), POOR);
    }

    #[test]
    fn the_rate_shown_is_60_at_most() {
        assert_eq!(shown_rate(66.4), 60.0);
        assert_eq!(shown_rate(47.6), 48.0);
    }
}
