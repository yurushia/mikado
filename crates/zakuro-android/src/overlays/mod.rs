//! Per-title overlays: small readouts a title's own memory can feed, drawn by the Android frontend (Game.java
//! `updateTitleOverlay`) over the game. A title that has one is named here by its program ID and reads what it needs
//! from guest memory after each frame; nothing of the game's code or screens is touched. A title that has none gets
//! no overlay at all, and the readers of one title never run for another (the addresses differ per game build).
//!
//! The reader of SMT IV's hidden Law/Chaos alignment was ported from smt4-recomp's src/alignment.rs (MIT).

pub mod smt4_alignment;

/// what an overlay shows after a frame.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct OverlayText {
    /// a line kept in a corner of the picture, empty for none.
    pub corner: String,
    /// a notice shown for a moment, only on the frame it comes.
    pub notice: Option<String>,
}

/// the guest memory an overlay reads.
pub trait GuestMemory {
    fn peek32(&mut self, address: u32) -> u32;
    fn read_bytes(&mut self, address: u32, out: &mut [u8]);
}

pub trait TitleOverlay {
    fn frame(&mut self, memory: &mut dyn GuestMemory) -> OverlayText;
}

/// the overlay for a title, when it has one and `enabled` (the names of the enhancements the player turned on) asks
/// for it.
pub fn for_title(program_id: u64, enabled: &[String]) -> Option<Box<dyn TitleOverlay>> {
    match program_id {
        smt4_alignment::PROGRAM_ID => smt4_alignment::Alignment::new(enabled).map(|overlay| Box::new(overlay) as Box<dyn TitleOverlay>),
        _ => None,
    }
}
