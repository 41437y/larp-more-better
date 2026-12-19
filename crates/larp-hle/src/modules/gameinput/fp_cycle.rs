//! The first-person view in the title's camera cycle (F10, the settings'
//! `first_person_cycle`; `crate::firstperson`), build 1.0.2.1 only.
//!
//! The view button (Back, when the game's options have it change the
//! camera) cycles the title's three cameras. With the option on, the
//! presses are counted, on foot and in a vehicle apart: the press after the
//! third camera switches the first-person view on instead (it is kept from
//! the title, which would go back to its first camera), and the next one
//! switches it off and is given to the title, which then goes to its first
//! camera. The switch goes through the menu, as F7's does, so the menu's
//! option follows. Switching the first-person view off otherwise (F7, the
//! menu) starts the count again: on the title's first camera, F7 twice puts
//! a count that went out of step right.
//!
//! Not with the view button held with Start or the shoulders (the settings
//! menu's chords), out of play, or with the menu open.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use super::{LEFT_SHOULDER, MENU, PadState, RIGHT_SHOULDER, VIEW};

/// The title's cameras in its cycle.
const CAMERAS: u8 = 3;

/// The view button was down at the last poll.
static WAS: AtomicBool = AtomicBool::new(false);
/// The press being swallowed (until the button is let go).
static SWALLOW: AtomicBool = AtomicBool::new(false);
/// A switch of the first-person view for the menu to make.
static SWITCH: AtomicBool = AtomicBool::new(false);
/// The first-person view was on at the last poll.
static WAS_ON: AtomicBool = AtomicBool::new(false);
/// The title's camera, counted from its first (0): on foot, in a vehicle.
static AT: [AtomicU8; 2] = [AtomicU8::new(0), AtomicU8::new(0)];

/// For the menu's poll: whether to switch the first-person view now (once).
pub(super) fn take_switch() -> bool {
    SWITCH.swap(false, Ordering::AcqRel)
}

/// The first pad of this poll: a press of the view button may switch the
/// first-person view.
pub(super) fn filter(pad: &mut PadState) {
    let on = crate::firstperson::on();
    let in_play = crate::vehicle::in_play_known();
    let slot = &AT[usize::from(in_play && !crate::vehicle::on_foot_in_play())];
    if WAS_ON.swap(on, Ordering::Relaxed) && !on {
        // Off (by us, the title then on its first camera; or by F7).
        slot.store(0, Ordering::Relaxed);
    }
    let view = pad.buttons & VIEW != 0;
    let was = WAS.swap(view, Ordering::Relaxed);
    if !view {
        SWALLOW.store(false, Ordering::Relaxed);
        return;
    }
    if SWALLOW.load(Ordering::Relaxed) {
        pad.buttons &= !VIEW;
        return;
    }
    let chord = pad.buttons & (MENU | LEFT_SHOULDER | RIGHT_SHOULDER) != 0;
    if was || chord || !crate::firstperson::cycle() || crate::settings::menu_open() || !in_play {
        return;
    }
    if on {
        // Off, and the press goes on to the title: its first camera.
        SWITCH.store(true, Ordering::Release);
        return;
    }
    let next = slot.load(Ordering::Relaxed) + 1;
    if next >= CAMERAS {
        SWITCH.store(true, Ordering::Release);
        SWALLOW.store(true, Ordering::Relaxed);
        pad.buttons &= !VIEW;
    } else {
        slot.store(next, Ordering::Relaxed);
    }
}
