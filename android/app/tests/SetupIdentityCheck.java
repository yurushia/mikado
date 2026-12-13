package io.github.zakuro.android;

import java.io.IOException;

/**
 * Host-side checks of which game a setup may take (Titles.setupEntry): a title with no entry is refused with its
 * ID, and setting a game up again refuses another game's file, naming both. Run with the platform android.jar on the
 * classpath. The titles are the registry's (TitleRegistry, generated from titles/<id>/title.toml).
 */
public final class SetupIdentityCheck {
    static int checks;

    static void require(boolean ok, String what) { checks++; if (!ok) throw new AssertionError(what); }

    static String refusal(String found, String expected) {
        try { Titles.setupEntry(found, expected); } catch (IOException e) { return e.getMessage(); }
        throw new AssertionError("setupEntry(" + found + ", " + expected + ") was accepted");
    }

    public static void main(String[] args) throws Exception {
        Titles.Entry smt4 = Titles.entry("00040000000E5C00");
        require(smt4 != null && smt4.code.equals("CTR-P-AMXE") && smt4.name.equals("Shin Megami Tensei IV"), "the SMT IV entry");
        require(Titles.ALL.length >= 1 && Titles.playable(smt4), "SMT IV is listed");
        for (Titles.Entry e : Titles.ALL) {
            require(e.id.matches("00040000[0-9A-F]{8}") && e.nativeLibrary.equals("title.so"), "every title keeps the runtime's contract: " + e.id);
            require(Titles.setupEntry(e.id, null) == e, "a first setup takes " + e.name);
        }
        require(Titles.setupEntry(smt4.id.toLowerCase(), null) == smt4, "title IDs match in any case");
        require(Titles.setupEntry(smt4.id, smt4.id) == smt4, "set up again with the same game");
        require(smt4.region().equals("USA") && smt4.regionBadge().equals("NA"), "US release");
        require(smt4.wide == null && smt4.frameRates.length == 0 && !smt4.hdMovies, "no 16:9, frame-rate choices or HD movies yet");
        boolean dual = false;
        for (Object[] d : smt4.defaults) if (d[0].equals("dual_display") && Boolean.TRUE.equals(d[1])) dual = true;
        require(dual, "its first setup turns the second display on");

        // the second title: its own entry, and set up again only with its own file
        Titles.Entry apocalypse = Titles.entry("000400000019A200");
        require(apocalypse != null && apocalypse.code.equals("CTR-P-BG4E") && apocalypse != smt4, "the Apocalypse entry");
        require(Titles.setupEntry(apocalypse.id, null) == apocalypse, "a first setup takes Apocalypse");
        String swapped = refusal(apocalypse.id, smt4.id);
        require(swapped.contains(apocalypse.name) && swapped.contains(smt4.name), "one title's file can't set up the other: " + swapped);

        String unknown = refusal("0004000000179A00", null);
        require(unknown.contains("0004000000179A00"), "an unknown title is named: " + unknown);
        // the Fire Emblem titles EmblemDS played have no entry
        for (String fe : new String[]{"00040000000A0500", "000400000009F100", "00040000001B4000", "0004000000179800"}) {
            String refused = refusal(fe, null);
            require(refused.contains(fe), "a title outside the registry is refused and named: " + refused);
        }
        String other = refusal("0004000000FEED00", smt4.id);
        require(other.contains("0004000000FEED00"), "set up again with another game's file is refused: " + other);
        System.out.println("SetupIdentity: " + checks + " checks passed");
    }
}
