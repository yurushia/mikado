# android/app

The Java frontend that Mikado's package (`android/mikado`) is built from, in `src/main/java/io/github/zakuro/android`.
The package, manifest and resources are in `../mikado`; the title registry is generated into `TitleRegistry.java` by
`../scripts/gen-titles.py` and must not be edited by hand.

- `tests/` holds the host checks (plain `javac` and `java`, no device): `../../scripts/run-java-checks.ps1` compiles and runs
  them; two of them (`ImportPlanCheck`, `NativeLibraryCheck`) fail on this PC, as they did in the EmblemDS code
  this started from, and have not been looked into.
- `settingshosttests/` holds the inherited settings and driver-package checks and their runner (`run.ps1`).

Classes keep the `io.github.zakuro.android` package because the JNI names are shared with the Rust core.
