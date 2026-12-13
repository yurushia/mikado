//! Shin Megami Tensei IV (USA, code build rev0): shows the hero's Law/Chaos alignment, which the game keeps hidden.
//!
//! Alignment is a signed 16-bit number in the save data, Law positive and Chaos negative. Event scripts change it
//! through script native 0x007D, f_002F5FE4, which calls f_00334064(delta): that adds delta to the halfword at
//! `save + 0x74`, where `save` is f_002B66EC(), `[0x0043E2A8 + 4] + 0x90`. The endings take +9 and up as Law, -9 and
//! down as Chaos, Neutral between. (smt4-recomp's docs/ALIGNMENT.md, in this workspace's upstream/ copy, has how
//! it was found.)
//!
//! Two enhancements turn it on: "Show Alignment" keeps it in a corner, "Alignment Notices" shows a notice each time a
//! choice changes it. They are read from the settings when the game starts, so a change applies after Apply and
//! restart.

use super::{GuestMemory, OverlayText, TitleOverlay};

/// Shin Megami Tensei IV, USA. Another title's memory is never read.
pub const PROGRAM_ID: u64 = 0x0004_0000_000E_5C00;
/// the global whose second word points at the game's state.
const STATE: u32 = 0x0043_E2A8;
/// where alignment is from that pointer: + 0x90 to the save, + 0x74 in it.
const ALIGNMENT: u32 = 0x90 + 0x74;
/// a change bigger than any one choice makes, a save loaded or a new game, which is taken as the new value without a
/// notice.
const MOST_ONE_CHOICE: i32 = 30;
/// the endings' thresholds.
const LAW: i32 = 9;
const CHAOS: i32 = -9;

pub struct Alignment {
    show: bool,
    notices: bool,
    last: Option<i32>,
}

/// the side of the endings a value is on.
pub fn side(value: i32) -> &'static str {
    if value >= LAW {
        "Law"
    } else if value <= CHAOS {
        "Chaos"
    } else {
        "Neutral"
    }
}

/// "Law (+12)", "Neutral (0)", "Chaos (-15)".
pub fn describe(value: i32) -> String {
    let number = if value > 0 { format!("+{value}") } else { value.to_string() };
    format!("{} ({number})", side(value))
}

/// what a change from before to now says, or none when it shouldn't be told.
pub fn notice(before: i32, now: i32) -> Option<String> {
    let delta = now - before;
    if delta == 0 || delta.abs() > MOST_ONE_CHOICE {
        return None;
    }
    let toward = if delta > 0 { "toward Law" } else { "toward Chaos" };
    let delta = if delta > 0 { format!("+{delta}") } else { delta.to_string() };
    Some(format!("Alignment {delta} {toward}: {}", describe(now)))
}

/// the alignment, once the game has its state in memory.
fn alignment(memory: &mut dyn GuestMemory) -> Option<i32> {
    let state = memory.peek32(STATE + 4);
    // the heap the state is made in; before it's made the pointer is 0
    if !(0x0800_0000..0x1000_0000).contains(&state) {
        return None;
    }
    let mut half = [0u8; 2];
    memory.read_bytes(state + ALIGNMENT, &mut half);
    Some(i16::from_le_bytes(half) as i32)
}

impl Alignment {
    /// None when neither enhancement is on.
    pub fn new(enabled: &[String]) -> Option<Alignment> {
        let on = |name: &str| enabled.iter().any(|enabled| enabled == name);
        let (show, notices) = (on("Show Alignment"), on("Alignment Notices"));
        (show || notices).then_some(Alignment { show, notices, last: None })
    }
}

impl TitleOverlay for Alignment {
    fn frame(&mut self, memory: &mut dyn GuestMemory) -> OverlayText {
        let mut text = OverlayText::default();
        let Some(now) = alignment(memory) else {
            self.last = None;
            return text;
        };
        if self.show {
            text.corner = format!("Alignment: {}", describe(now));
        }
        if self.notices {
            if let Some(before) = self.last {
                text.notice = notice(before, now);
            }
        }
        self.last = Some(now);
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// a guest memory of a few words and bytes, and how often it was read
    #[derive(Default)]
    struct Fake {
        words: HashMap<u32, u32>,
        bytes: HashMap<u32, u8>,
        reads: u32,
    }
    impl GuestMemory for Fake {
        fn peek32(&mut self, address: u32) -> u32 {
            self.reads += 1;
            *self.words.get(&address).unwrap_or(&0)
        }
        fn read_bytes(&mut self, address: u32, out: &mut [u8]) {
            self.reads += 1;
            for (i, byte) in out.iter_mut().enumerate() {
                *byte = *self.bytes.get(&(address + i as u32)).unwrap_or(&0);
            }
        }
    }
    impl Fake {
        /// the game's state at `state`, holding `alignment`
        fn with(state: u32, alignment: i16) -> Fake {
            let mut fake = Fake::default();
            fake.words.insert(STATE + 4, state);
            fake.set(state, alignment);
            fake
        }
        fn set(&mut self, state: u32, alignment: i16) {
            for (i, byte) in alignment.to_le_bytes().into_iter().enumerate() {
                self.bytes.insert(state.wrapping_add(ALIGNMENT + i as u32), byte);
            }
        }
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn sides_follow_the_endings() {
        assert_eq!(describe(9), "Law (+9)");
        assert_eq!(describe(8), "Neutral (+8)");
        assert_eq!(describe(0), "Neutral (0)");
        assert_eq!(describe(-8), "Neutral (-8)");
        assert_eq!(describe(-9), "Chaos (-9)");
    }

    #[test]
    fn notices_tell_choices_not_loads() {
        assert_eq!(notice(3, 8).as_deref(), Some("Alignment +5 toward Law: Neutral (+8)"));
        assert_eq!(notice(-5, -15).as_deref(), Some("Alignment -10 toward Chaos: Chaos (-15)"));
        assert_eq!(notice(4, 4), None);
        assert_eq!(notice(0, 60), None);
    }

    #[test]
    fn nothing_is_made_or_read_unless_an_enhancement_asks_for_it() {
        assert!(Alignment::new(&[]).is_none());
        assert!(Alignment::new(&names(&["60 FPS", "Macca x2"])).is_none());
        assert!(super::super::for_title(PROGRAM_ID, &[]).is_none());
        assert!(Alignment::new(&names(&["Show Alignment"])).is_some() && Alignment::new(&names(&["Alignment Notices"])).is_some());
    }

    #[test]
    fn another_title_never_gets_this_reader() {
        // Apocalypse's code is a different build: SMT IV's addresses would read garbage there
        assert!(super::super::for_title(0x0004_0000_0019_A200, &names(&["Show Alignment", "Alignment Notices"])).is_none());
        assert!(super::super::for_title(0x0004_0000_0005_5D00, &names(&["Show Alignment"])).is_none());
        assert!(super::super::for_title(PROGRAM_ID, &names(&["Show Alignment"])).is_some());
    }

    #[test]
    fn the_corner_shows_the_current_alignment_and_follows_it() {
        let mut overlay = Alignment::new(&names(&["Show Alignment"])).unwrap();
        let mut memory = Fake::with(0x0900_0000, 12);
        assert_eq!(overlay.frame(&mut memory).corner, "Alignment: Law (+12)");
        memory.set(0x0900_0000, -15);
        assert_eq!(overlay.frame(&mut memory).corner, "Alignment: Chaos (-15)");
        memory.set(0x0900_0000, 0);
        let text = overlay.frame(&mut memory);
        assert_eq!((text.corner.as_str(), text.notice), ("Alignment: Neutral (0)", None), "notices are off, so none comes");
    }

    #[test]
    fn notices_come_once_per_change_and_not_for_loads() {
        let mut overlay = Alignment::new(&names(&["Alignment Notices"])).unwrap();
        let mut memory = Fake::with(0x0900_0000, 3);
        let first = overlay.frame(&mut memory);
        assert!(first.corner.is_empty() && first.notice.is_none(), "no corner line, and nothing to compare with yet");
        assert_eq!(overlay.frame(&mut memory).notice, None, "unchanged: no notice");
        memory.set(0x0900_0000, 8);
        assert_eq!(overlay.frame(&mut memory).notice.as_deref(), Some("Alignment +5 toward Law: Neutral (+8)"));
        assert_eq!(overlay.frame(&mut memory).notice, None, "told once");
        memory.set(0x0900_0000, 70);
        assert_eq!(overlay.frame(&mut memory).notice, None, "a jump of more than one choice is a save loaded");
        memory.set(0x0900_0000, 61);
        assert_eq!(overlay.frame(&mut memory).notice.as_deref(), Some("Alignment -9 toward Chaos: Law (+61)"));
    }

    #[test]
    fn nothing_is_shown_before_the_game_has_made_its_state() {
        let mut overlay = Alignment::new(&names(&["Show Alignment", "Alignment Notices"])).unwrap();
        for state in [0u32, 0x0020_0000, 0x1000_0000, 0xFFFF_FFFF] {
            let mut memory = Fake::with(state, 40);
            assert_eq!(overlay.frame(&mut memory), OverlayText::default(), "state {state:#x}");
        }
        // and it starts comparing afresh once the state appears, so the first value is no "change"
        let mut memory = Fake::with(0x0900_0000, -4);
        let text = overlay.frame(&mut memory);
        assert_eq!((text.corner.as_str(), text.notice), ("Alignment: Neutral (-4)", None));
    }

    #[test]
    fn it_reads_two_things_a_frame() {
        let mut overlay = Alignment::new(&names(&["Show Alignment"])).unwrap();
        let mut memory = Fake::with(0x0900_0000, 1);
        overlay.frame(&mut memory);
        assert_eq!(memory.reads, 2, "the state's pointer, then the halfword");
    }
}
