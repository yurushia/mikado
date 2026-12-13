# Security

Mikado builds native code on your device from your own copy of a game and runs it. This page says what that means and
what the app does and does not check. It is early software and has **not been audited**.

## What you are trusting

These run or load with the app's own access (its private files, including every game's saves) and nothing more:

- **A game's `title.so`.** It is machine code that executes inside the app's `:game` process. Mikado builds it on your
  device from your own game file and the title's code in this repository (`titles/`), with the compiler it carries. You
  can also replace it with a library you built yourself ("Replace native game code"): use only a library you built or
  got from someone you trust.
- **A custom Vulkan driver ZIP.** It is loaded into the same process as a graphics driver.
- **Mods.** Code mods (`code.ips`, `code.bps`, `code.bin`) change the code the game runs, and file mods change its files.
- **Frame generation.** The shaders it uses are translated on the device from your own `Lossless.dll`. The output is
  stored and run as GPU code.

## What the app checks

Structure, not safety. Import checks that a ROM header, ELF exports and ABI value, PNG chunks and driver metadata are
well formed and fit the free space, before copying anything. A file that passes is not shown to be harmless: the app
never runs a library to inspect it, and a well-formed library can still do anything the app can do.

## What it cannot check

- Whether a `title.so`, driver or mod is malicious.
- Whether a `title.so` was built from the ROM you imported, or with the generator you think you used.
- Whether a `Lossless.dll` is the genuine one.

## Permissions

`android/mikado/AndroidManifest.xml` declares **no permissions**: no `INTERNET`, no network state, no package
installation, no storage access beyond what Android's file pickers grant for the files you choose. The update checker,
the opt-in diagnostics upload and the HUD's network indicator inherited from EmblemDS were removed, so the app's Java code opens no network
connection (the runtime's desktop-only multiplayer rooms are not used by the Android core, and Android would block them
without `INTERNET`). A malicious `title.so`, driver or mod therefore cannot send your files away from
the device, but Android's sandbox is all that limits what else it can do: it can still damage or delete what the app can
reach, such as saves and imported games, or crash the device's graphics driver.

## Saves and the file picker

Each game's in-game saves are offered as **Mikado saves** in Android's file picker, for save editors. The provider needs
a system permission, so only the picker can open it, and you choose each file. An app you give a save file to can read and
change that save. Writes are refused while the game runs; files cannot be created, renamed or deleted from the picker.
The app keeps the 3 newest backups as `user.backup-<ms>`, shown read-only under `:backups` in the picker. Export a ZIP
first if the save matters.

## Builds and signing

There are no published builds yet. Build it yourself ([docs/TOOLCHAIN.md](docs/TOOLCHAIN.md)): the build generates its own
signing key in `<out>/private-signing/`. A self-built APK has a different key from any other and will not update over
one; never commit the key (`.gitignore` excludes it).

## Report a problem

Open an issue on this repository. For a security problem, say so in the title and leave out exploit details, keys and
personal data; a way to share the details privately can be arranged in the issue. Do not attach game files.
