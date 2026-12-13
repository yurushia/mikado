package io.github.zakuro.android;

import android.content.Context;
import android.content.SharedPreferences;
import java.io.File;
import java.util.ArrayList;
import java.util.List;
import java.util.SortedSet;

/**
 * The titles Mikado plays, in the picker's order, and which of them is the current one. The list itself is
 * TitleRegistry, generated from titles/<id>/title.toml (android/scripts/gen-titles.py); setup's native side
 * (crates/titles) is generated from the same files, so both recognise the same titles.
 *
 * <p>Setup reads a game's title ID from the player's file and accepts only these IDs, so every installed title has an
 * entry. Everything a title keeps (saves, mods, cheats, states, texture packs, settings) is under its title ID.
 */
final class Titles {
    private Titles() { }

    /**
     * A choice a title offers in the COMP menu (titles/<id>/title.toml, [[features.options]]): one or more built-in
     * enhancements of that title, at most one on. With one choice it is a switch; with several, a menu with an Off entry.
     */
    static final class Option {
        final String label;
        /** {choice label, enhancement name} for each choice. */
        final String[][] choices;

        Option(String label, String[][] choices) { this.label = label; this.choices = choices; }
    }

    static final class Entry {
        /** The title ID (16 uppercase hex digits). */
        final String id;
        final String name;
        /** Its name where there is little room. */
        final String shortName;
        /** The few words the picker writes under it before it is set up. */
        final String note;
        /** The product code, printed on the back of its cart in the picker ("CTR-P-AMXE"). */
        final String code;
        /** The release's region: "USA", "EUR", "JPN"... */
        final String region;
        /** The native library setup builds for it: "title.so", the runtime's contract. */
        final String nativeLibrary;
        /** The built-in enhancement that widens its 3D scene to 16:9, or null. */
        final String wide;
        /** Frame-rate choices beyond the game's own, as {menu label, enhancement name}. */
        final String[][] frameRates;
        /** Whether HD movie import is offered for it. */
        final boolean hdMovies;
        /** What else the COMP menu offers for it: multipliers, switches, each an enhancement of this title. */
        final Option[] options;
        /**
         * A fingerprint of the overrides and patches built into this title's code (gen-titles.py), empty when it has
         * none. Setup records it (TitleSetup); an install that recorded another predates them.
         */
        final String codeVersion;
        /** Settings its first setup applies, as {GameSettings key, Boolean/Float/String}. */
        final Object[][] defaults;

        Entry(String id, String name, String shortName, String note, String code, String region, String nativeLibrary, String wide,
                String[][] frameRates, boolean hdMovies, Option[] options, String codeVersion, Object[][] defaults) {
            this.id = id; this.name = name; this.shortName = shortName; this.note = note; this.code = code; this.region = region;
            this.nativeLibrary = nativeLibrary; this.wide = wide; this.frameRates = frameRates; this.hdMovies = hdMovies; this.options = options; this.codeVersion = codeVersion; this.defaults = defaults;
        }

        String region() { return region; }

        /** The release's badge in the showcase: "NA", "EUR", "JPN". */
        String regionBadge() { return region.equals("USA") ? "NA" : region; }
    }

    /** The titles setup and the picker take, in the picker's order. */
    static final Entry[] ALL = TitleRegistry.ALL;

    /** Releases host tests add for lookups only (a mod's region in ModLayout); never set in the app. */
    private static final List<Entry> TEST_ONLY = new ArrayList<>();
    static void addForTest(Entry e) { TEST_ONLY.add(e); }

    /** Whether setup may take this entry: it is one of ALL. */
    static boolean playable(Entry e) { for (Entry a : ALL) if (a == e) return true; return false; }

    /** The title's name where there is little room. */
    static String shortName(Entry e) { return e.shortName; }

    /** Whether the installed game's code was built with this title's current overrides and patches (true when it has none). */
    static boolean codeCurrent(Context c, Entry e) {
        return e.codeVersion.isEmpty() || e.codeVersion.equals(prefs(c).getString(e.id + ".code_version", ""));
    }
    /** Setup built the game's code with the title's current overrides and patches. */
    static void setCodeCurrent(Context c, Entry e) { prefs(c).edit().putString(e.id + ".code_version", e.codeVersion).commit(); }

    /** The installed games' title IDs. */
    static SortedSet<String> installed(Context c) { return GameImport.importedIds(c.getFilesDir()); }

    /** The entry a title ID belongs to, or null for a title Mikado doesn't play. */
    static Entry entry(String id) {
        if (id == null) return null;
        for (Entry e : ALL) if (id.equalsIgnoreCase(e.id)) return e;
        for (Entry e : TEST_ONLY) if (id.equalsIgnoreCase(e.id)) return e;
        return null;
    }

    /**
     * The entry of the title setup found in the player's file. expected: the title ID of the game being set up again,
     * which the file must be; null for a first setup, which takes whichever game the file is.
     */
    static Entry setupEntry(String found, String expected) throws java.io.IOException {
        Entry e = entry(found);
        if (e != null && !playable(e)) e = null;
        if (e == null) throw new java.io.IOException("Setup found title " + found + ", which Mikado has no entry for. Nothing was changed.");
        Entry wanted = entry(expected);
        if (expected != null && wanted != null && wanted != e && wanted.name.equals(e.name)) throw new java.io.IOException("This file is the "
                + e.region() + " release of " + e.name + " (" + found + "), not the " + wanted.region() + " release (" + expected + ") being set up"
                + " again. Choose that release's file, or set up the " + e.region() + " release from its own cart in the game list. Nothing was changed.");
        if (expected != null && !found.equalsIgnoreCase(expected)) throw new java.io.IOException("This file is " + e.name + " (" + found + "), not "
                + (wanted != null ? wanted.name + " (" + expected + ")" : expected) + ". Choose that game's file to set it up again, or set up "
                + e.name + " from the game list. Nothing was changed.");
        return e;
    }

    /** The installed title of an entry, or null when it isn't set up. */
    static String installedId(Context c, Entry e) {
        for (String id : installed(c)) if (entry(id) == e) return id;
        return null;
    }

    /** The games in the picker's order, each with its installed title ID (null when not set up). */
    static List<String> installedIds(Context c) {
        List<String> ids = new ArrayList<>();
        for (Entry e : ALL) ids.add(installedId(c, e));
        return ids;
    }

    // ---- the current game: the one played last ----

    private static SharedPreferences prefs(Context c) { return Port.prefs(c); }

    /** The game played last if it is still installed, else the first installed one, else null. */
    static String current(Context c) {
        SortedSet<String> ids = installed(c);
        String last = prefs(c).getString("last_game", null);
        if (last != null && ids.contains(last)) return last;
        for (Entry e : ALL) { String id = installedId(c, e); if (id != null) return id; }
        return null;
    }

    static void setCurrent(Context c, String id) { prefs(c).edit().putString("last_game", id).commit(); }

    /** Whether opening the app starts the game played last instead of the picker (with one game it always does). */
    static boolean autoStart(Context c) { return prefs(c).getBoolean("auto_start_last", false); }
    static void setAutoStart(Context c, boolean on) { prefs(c).edit().putBoolean("auto_start_last", on).apply(); }

    // ---- a setup that was cut short (per game) ----

    /**
     * Set before a setup can make its new version active and cleared after its last step (mods, the move to a card).
     * Still set when the player returns means the app was closed or failed in between: the game's files may be
     * incomplete, so the game page offers only setting it up again.
     */
    static boolean setupUnfinished(Context c, String id) { return prefs(c).getBoolean("setup_unfinished_" + id, false); }
    static void setSetupUnfinished(Context c, String id, boolean unfinished) { prefs(c).edit().putBoolean("setup_unfinished_" + id, unfinished).commit(); }

    // ---- a game's start failed last time (per game) ----

    /**
     * Whether the game's start failed last time: it reported an error, or it began starting (setLaunchAttempt) and the
     * app's game process went away before the start was done, as a native crash does without reporting anything.
     */
    static boolean launchFailed(Context c, String id) {
        return prefs(c).getBoolean("launch_failed_" + id, false) || prefs(c).getBoolean("launch_attempt_" + id, false);
    }
    static void setLaunchFailed(Context c, String id, boolean failed) {
        android.content.SharedPreferences.Editor edit = prefs(c).edit().putBoolean("launch_failed_" + id, failed);
        if (!failed) edit.putBoolean("launch_attempt_" + id, false);
        edit.commit();
    }
    /** The game began starting (set) or got far enough to count as started, or ended on purpose (cleared). */
    static void setLaunchAttempt(Context c, String id, boolean attempting) { prefs(c).edit().putBoolean("launch_attempt_" + id, attempting).commit(); }

    /** The installed game's folder, or null. */
    static File version(Context c, String id) {
        try { return GameImport.active(c, id); } catch (Exception e) { return null; }
    }
}
