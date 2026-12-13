# Mikado documentation

These documents were written while Mikado was being built, and say what was verified and what still **needs confirmation**.
Nothing has been run on a device yet; read every compatibility statement with that in mind.

| Document | What it covers |
| --- | --- |
| [ANALYSIS.md](ANALYSIS.md) | The reference projects (Zakuro, Zakuroishi, EmblemDS, 3dsrecomp, Termux packages): what each does and how they relate |
| [FEASIBILITY-SMT4.md](FEASIBILITY-SMT4.md) | Shin Megami Tensei IV (USA): title ID, file layout, recompile results, blockers |
| [APOCALYPSE.md](APOCALYPSE.md) | The second title, compared with SMT IV |
| [TITLE-INTEGRATION.md](TITLE-INTEGRATION.md) and [../titles/README.md](../titles/README.md) | How a title is described and how to add another |
| [TOOLCHAIN.md](TOOLCHAIN.md) | Exact tool versions and the Windows build, with the problems hit |
| [ANDROID-APP.md](ANDROID-APP.md) | The app: what changed from EmblemDS, build and verification |
| [FE-REMOVAL-INVENTORY.md](FE-REMOVAL-INVENTORY.md) | What was removed from EmblemDS (a record of the conversion) |
| [SMT4-FEATURES.md](SMT4-FEATURES.md) | SMT IV's optional multipliers, Easy Recruit and alignment display |
| [SETUP-OPTIMIZATIONS.md](SETUP-OPTIMIZATIONS.md) | The object cache, pre-checks and the giant-function files |
| [FPS-60-FEASIBILITY.md](FPS-60-FEASIBILITY.md) | Why a 60 FPS option is not simply a removed frame cap |
| [TEST-PLAN.md](TEST-PLAN.md) | Verifying boot, saves, audio, touch and stability on a device |
| [UPSTREAM-PINS.md](UPSTREAM-PINS.md) | The pinned upstream revisions the references were read at |

"Needs confirmation" marks anything that could not be verified from the code or official documentation.

[`upstream/`](upstream/README.md) holds documents inherited from Zakuroishi. They describe that app, not Mikado.
