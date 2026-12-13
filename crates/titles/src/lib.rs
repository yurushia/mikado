//! Mikado's titles: one shared runtime and frontend, and per title only data.
//!
//! Each game is a folder `titles/<TITLE_ID>/` with a `title.toml` and optional `overrides/*.c`;
//! `android/scripts/gen-titles.py` turns them into [`TITLES`] (registry.rs) and the Java side's
//! TitleRegistry. Setup identifies a dump here, compiles the title's overrides into its title.so,
//! and the picker reads its art from the player's own RomFS where the title names some.

pub mod lz;
mod registry;

pub use registry::TITLES;

/// Where a game keeps a picture in its RomFS: the file and the texture in it (a CTPK texture's
/// name, or a BCH texture's offset in its section).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Art {
    pub file: &'static str,
    pub texture: &'static str,
}

/// One title Mikado plays.
#[derive(Debug)]
pub struct Title {
    /// The program ID setup requires (NCCH 0x118).
    pub id: u64,
    pub name: &'static str,
    pub short_name: &'static str,
    /// The release's region: "USA", "EUR", "JPN", ...
    pub region: &'static str,
    /// The product code setup requires as well (NCCH 0x150), "CTR-P-XXXX".
    pub product_code: &'static str,
    /// The library setup builds: always "title.so", the runtime's contract.
    pub native_library: &'static str,
    /// The file kinds setup takes, decrypted: ".3ds", ".cci", ".cia".
    pub containers: &'static [&'static str],
    /// Hand-written C compiled into title.so with the game's code, as (file name, source).
    pub overrides: &'static [(&'static str, &'static str)],
    /// Patches to the generated C at places an override can't reach, as (file name, text): see
    /// third_party/3dsrecomp/src/patches.rs for the format. Applied before compiling.
    pub patches: &'static [(&'static str, &'static str)],
    /// The picker's backdrop and logo, when the title names them.
    pub backdrop: Option<Art>,
    pub logo: Option<Art>,
}

/// The title with this program ID, if Mikado plays it.
pub fn find(program_id: u64) -> Option<&'static Title> {
    TITLES.iter().find(|t| t.id == program_id)
}

/// The titles setup accepts, for messages: "Shin Megami Tensei IV (USA, 00040000000E5C00)".
pub fn supported() -> String {
    TITLES.iter().map(|t| format!("{} ({}, {:016X})", t.name, t.region, t.id)).collect::<Vec<_>>().join(", ")
}

/// Which title a dump is: its program ID and its product code must both be a title's.
pub fn identify(program_id: u64, product_code: &str) -> Result<&'static Title, String> {
    match find(program_id) {
        Some(t) if t.product_code == product_code => Ok(t),
        Some(t) => Err(format!(
            "This file is not the {} release of {} Mikado can set up: its title ID is {program_id:016X} and its product code {product_code}; that release has {:016X} and {}.",
            t.region, t.name, t.id, t.product_code
        )),
        None => Err(format!("Mikado doesn't play this game ({program_id:016X}, {product_code}). It plays {}.", supported())),
    }
}

/// The overrides 3dsrecomp compiles into the title's title.so, as files: none for a title
/// Mikado doesn't play.
pub fn overrides(program_id: u64) -> Vec<(&'static str, &'static str)> {
    find(program_id).map(|t| t.overrides.to_vec()).unwrap_or_default()
}

/// The patches to the generated C for the title, as files: none for a title Mikado doesn't play.
pub fn patches(program_id: u64) -> Vec<(&'static str, &'static str)> {
    find(program_id).map(|t| t.patches.to_vec()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMT4: u64 = 0x0004_0000_000E_5C00;

    #[test]
    fn the_registry_holds_smt4_usa() {
        let t = find(SMT4).expect("SMT IV");
        assert_eq!((t.name, t.region, t.product_code, t.native_library), ("Shin Megami Tensei IV", "USA", "CTR-P-AMXE", "title.so"));
        assert!(t.containers.contains(&".cci"));
    }

    #[test]
    fn every_title_keeps_the_runtime_contract() {
        assert!(!TITLES.is_empty());
        for t in TITLES {
            assert_eq!(t.native_library, "title.so", "{}", t.name);
            assert_eq!(t.id >> 32, 0x0004_0000, "{} is an application", t.name);
            assert_eq!(TITLES.iter().filter(|o| o.id == t.id).count(), 1, "{:016X} listed once", t.id);
        }
    }

    #[test]
    fn identify_needs_the_id_and_the_product_code() {
        assert_eq!(identify(SMT4, "CTR-P-AMXE").map(|t| t.id), Ok(SMT4));
        let wrong_code = identify(SMT4, "CTR-P-AMXJ").unwrap_err();
        assert!(wrong_code.contains("00040000000E5C00") && wrong_code.contains("CTR-P-AMXJ"), "{wrong_code}");
        let unknown = identify(0x0004_0000_000A_0500, "CTR-P-AFEE").unwrap_err();
        assert!(unknown.contains("00040000000A0500") && unknown.contains("Shin Megami Tensei IV"), "{unknown}");
    }

    const APOCALYPSE: u64 = 0x0004_0000_0019_A200;

    #[test]
    fn the_registry_holds_apocalypse_usa_beside_smt4() {
        let t = find(APOCALYPSE).expect("SMT IV: Apocalypse");
        assert_eq!((t.name, t.region, t.product_code, t.native_library), ("Shin Megami Tensei IV: Apocalypse", "USA", "CTR-P-BG4E", "title.so"));
        assert_eq!(identify(APOCALYPSE, "CTR-P-BG4E").map(|t| t.id), Ok(APOCALYPSE));
        // one title's product code with the other's ID is neither title
        assert!(identify(APOCALYPSE, "CTR-P-AMXE").is_err() && identify(SMT4, "CTR-P-BG4E").is_err());
        assert!(supported().contains("Shin Megami Tensei IV (USA") && supported().contains("Apocalypse (USA"));
    }

    #[test]
    fn smt4_has_its_overrides_and_patches_and_apocalypse_has_none() {
        let overrides: Vec<&str> = overrides(SMT4).iter().map(|(name, _)| *name).collect();
        assert_eq!(overrides, ["multipliers.c", "recruit.c"]);
        let patches = patches(SMT4);
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].0, "smt4.patch");
        // every function the patches call is defined by an override
        let c: String = self::overrides(SMT4).iter().map(|(_, text)| *text).collect();
        for called in ["smt4_boost_exp", "smt4_boost_demon_exp", "smt4_talk_debug"] {
            assert!(patches[0].1.contains(called) && c.contains(&format!("uint32_t {called}(")), "{called}");
        }
        // one title's code never goes into another's build
        assert!(self::overrides(0x0004_0000_0019_A200).is_empty() && self::patches(0x0004_0000_0019_A200).is_empty());
    }

    #[test]
    fn a_title_mikado_doesnt_play_gets_no_overrides() {
        assert!(overrides(0x0004_0000_0000_0000).is_empty());
        assert!(overrides(u64::MAX).is_empty());
    }
}
