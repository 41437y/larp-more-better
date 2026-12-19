//! The title's first-person view, which no control of its reaches
//! (`larp_game::hooks::FirstPerson`): the settings' `first_person`, its
//! row of the menu, or F7.
//!
//! The title's own test for that view is true when its view mode is 2; its
//! camera selector then picks the first-person camera. While the option is
//! on, the mode is kept at 2 from the selector's entry ([`selecting`]),
//! which runs on the title's camera thread; switched off, the value found
//! there is put back. A short black cut, as when the title changes view.
//! The hook: `apps/larp` `hooks.rs` `first_person`.
//!
//! Its aim (the settings' `first_person_aim`): how each on-foot aim starts
//! while the view is on, applied to the pad by `gameinput::fp_aim`.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

const FIRST_PERSON: u32 = 2;

static ON: AtomicBool = AtomicBool::new(false);
/// The mode is ours, and what the title's was.
static HELD: AtomicBool = AtomicBool::new(false);
static SAVED: AtomicU32 = AtomicU32::new(0);

/// The option's value (`crate::settings`).
pub fn set(on: bool) {
    ON.store(on, Ordering::Release);
}

pub fn on() -> bool {
    ON.load(Ordering::Acquire)
}

/// How an aim starts in the first-person view: Classic, the title's own
/// start (assisted aim); the layer presses nothing.
pub const AIM_CLASSIC: u8 = 0;
/// Ironsight: every aim starts precise.
pub const AIM_IRONSIGHT: u8 = 1;
/// Remember: each aim starts in the mode the last one ended in.
pub const AIM_REMEMBER: u8 = 2;

static AIM: AtomicU8 = AtomicU8::new(AIM_CLASSIC);

/// The `first_person_aim` option's value (`crate::settings`): 0 to 2.
pub fn set_aim(mode: u8) {
    AIM.store(mode.min(AIM_REMEMBER), Ordering::Release);
}

/// The aim is in its precise state now (`gameinput::fp_aim` follows the
/// title's aim state changes), and when that last changed (ms since start).
static PRECISE_NOW: AtomicBool = AtomicBool::new(false);
static PRECISE_CHANGED_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static START: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);

/// Notes whether the aim is precise now (`gameinput::fp_aim`).
pub fn set_aim_precise(precise: bool) {
    if PRECISE_NOW.swap(precise, Ordering::AcqRel) != precise {
        PRECISE_CHANGED_MS.store(START.elapsed().as_millis() as u64, Ordering::Release);
    }
}

/// Whether the aim is precise now, and how long since it last switched.
pub fn aim_precise() -> (bool, std::time::Duration) {
    let now = START.elapsed().as_millis() as u64;
    let since = now.saturating_sub(PRECISE_CHANGED_MS.load(Ordering::Acquire));
    (PRECISE_NOW.load(Ordering::Acquire), std::time::Duration::from_millis(since))
}

/// How an aim starts while the view is on.
pub fn aim() -> u8 {
    AIM.load(Ordering::Acquire)
}

/// The first-person view in the title's camera cycle (F10, the settings'
/// `first_person_cycle`; `gameinput::fp_cycle`).
static CYCLE: AtomicBool = AtomicBool::new(false);

pub fn set_cycle(on: bool) {
    CYCLE.store(on, Ordering::Release);
}

pub fn cycle() -> bool {
    CYCLE.load(Ordering::Acquire)
}

/// At the entry of the title's camera selector: the view mode at `mode`
/// is made first person while the option is on, and the title's own again
/// once it is off.
///
/// # Safety
/// `mode` is the title's view mode, readable and writable, on the thread
/// that selects the camera.
pub unsafe fn selecting(mode: *mut u32) {
    // SAFETY: the caller's view mode.
    let now = unsafe { mode.read_unaligned() };
    if on() {
        if now != FIRST_PERSON {
            if !HELD.swap(true, Ordering::Relaxed) {
                SAVED.store(now, Ordering::Relaxed);
            }
            // SAFETY: as above.
            unsafe { mode.write_unaligned(FIRST_PERSON) };
        }
    } else if HELD.swap(false, Ordering::Relaxed) {
        // SAFETY: as above.
        unsafe { mode.write_unaligned(SAVED.load(Ordering::Relaxed)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_first_person_and_gives_the_titles_mode_back() {
        let mut mode = 1u32;
        // SAFETY: a u32 of the test's own.
        let mut select = || unsafe {
            selecting(&mut mode);
            mode
        };
        assert_eq!(select(), 1);
        set(true);
        assert_eq!(select(), FIRST_PERSON);
        // Held: a second look does not take 2 for the title's mode.
        assert_eq!(select(), FIRST_PERSON);
        set(false);
        assert_eq!(select(), 1);
        assert_eq!(select(), 1);
    }
}
