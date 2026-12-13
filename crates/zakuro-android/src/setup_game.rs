//! Which title a dump is, for setup (setup.rs): apart from the setup itself so the host's tests
//! can check it. The titles are the registry's (crates/titles, from titles/*/title.toml); setup
//! takes a dump only when its program ID and product code are both a title's.

/// A dump setup accepts: the title it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Game {
    pub(crate) title: &'static titles::Title,
}

impl PartialEq for Game {
    fn eq(&self, other: &Self) -> bool { self.title.id == other.title.id }
}

impl Game {
    #[cfg_attr(not(target_os = "android"), allow(dead_code))] // called by setup.rs, on Android only
    pub(crate) fn of(title: &zakuro_fs::Title) -> Result<Game, String> {
        Self::identify(title.program_id(), title.ncch.product_code.trim_end_matches('\0'))
    }

    fn identify(program_id: u64, product_code: &str) -> Result<Game, String> {
        titles::identify(program_id, product_code).map(|title| Game { title })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMT4: u64 = 0x0004_0000_000E_5C00;

    #[test]
    fn smt4_needs_its_title_id_and_product_code() {
        assert_eq!(Game::identify(SMT4, "CTR-P-AMXE").map(|g| g.title.id), Ok(SMT4));
        // the product code alone (another title ID) and the title ID alone are both refused, naming what was found
        let code_only = Game::identify(0x0004_0000_000E_5D00, "CTR-P-AMXE").unwrap_err();
        assert!(code_only.contains("00040000000E5D00") && code_only.contains("CTR-P-AMXE"), "{code_only}");
        let id_only = Game::identify(SMT4, "CTR-P-AMXJ").unwrap_err();
        assert!(id_only.contains("00040000000E5C00") && id_only.contains("CTR-P-AMXJ"), "{id_only}");
    }

    #[test]
    fn titles_outside_the_registry_are_refused() {
        for (id, code) in [(0x0004_0000_000A_0500, "CTR-P-AFEE"), (0x0004_0000_0005_5D00, "CTR-P-EKJA"), (0, "")] {
            let refused = Game::identify(id, code).unwrap_err();
            assert!(refused.contains(&format!("{id:016X}")) && refused.contains("Shin Megami Tensei IV"), "{refused}");
        }
    }

    #[test]
    fn every_registry_title_is_accepted_with_its_own_code() {
        for t in titles::TITLES {
            assert_eq!(Game::identify(t.id, t.product_code).map(|g| g.title.id), Ok(t.id), "{}", t.name);
        }
    }
}
