package io.github.zakuro.android;

import java.util.HashMap;

/**
 * Host-side checks of a title's COMP-menu options (titles/<id>/title.toml, [[features.options]]): SMT IV offers its
 * multipliers, Easy Recruit and alignment display, Apocalypse offers none, a choice turns its option's others off and
 * leaves the other options alone, and each choice is a built-in enhancement the title has. Run with the platform
 * android.jar on the classpath.
 */
public final class TitleOptionsCheck {
    static int checks;

    static void require(boolean ok, String what) { checks++; if (!ok) throw new AssertionError(what); }

    static Titles.Option option(Titles.Entry entry, String label) {
        for (Titles.Option o : entry.options) if (o.label.equals(label)) return o;
        throw new AssertionError(entry.name + " has no option " + label);
    }

    public static void main(String[] args) throws Exception {
        Titles.Entry smt4 = Titles.entry("00040000000E5C00"), apocalypse = Titles.entry("000400000019A200");
        require(smt4.options.length == 7, "SMT IV offers 7 options");
        require(apocalypse.options.length == 0, "Apocalypse offers none: its code is a different build, so smt4's addresses don't apply");
        for (String label : new String[]{"Macca multiplier", "Hero EXP multiplier", "Demon EXP multiplier", "App Points multiplier"}) {
            Titles.Option o = option(smt4, label);
            require(o.choices.length == 3 && o.choices[0][0].equals("x2") && o.choices[2][0].equals("x5"), label + " is x2, x3 or x5");
        }
        for (String label : new String[]{"Easy demon recruiting", "Show Law/Chaos alignment", "Alignment change notices"}) {
            require(option(smt4, label).choices.length == 1, label + " is a switch");
        }

        GameSettings s = GameSettings.from(new HashMap<String, Object>(), "00040000000E5C00");
        Titles.Option macca = option(smt4, "Macca multiplier"), hero = option(smt4, "Hero EXP multiplier"), recruit = option(smt4, "Easy demon recruiting");
        require(Port.optionChoice(s, macca) == 0 && s.enhancements.isEmpty(), "everything is off by default");

        Port.setOptionChoice(s, macca, 2);
        require(Port.optionChoice(s, macca) == 2 && s.enhancements.contains("Macca x3") && s.enhancements.size() == 1, "choice 2 turns on Macca x3");
        Port.setOptionChoice(s, macca, 3);
        require(s.enhancements.contains("Macca x5") && !s.enhancements.contains("Macca x3") && s.enhancements.size() == 1, "another choice replaces it: one multiplier per resource");
        Port.setOptionChoice(s, hero, 1);
        Port.setOptionChoice(s, recruit, 1);
        require(Port.optionChoice(s, macca) == 3 && Port.optionChoice(s, hero) == 1 && Port.optionChoice(s, recruit) == 1, "the options are independent");
        Port.setOptionChoice(s, macca, 0);
        require(Port.optionChoice(s, macca) == 0 && Port.optionChoice(s, hero) == 1 && s.enhancements.contains("Easy Recruit") && !s.enhancements.contains("Macca x5"),
                "Off turns only that option off");
        // an enhancement set some other way (All settings > Game enhancements) is read the same
        s.enhancements.add("Demon EXP x2");
        require(Port.optionChoice(s, option(smt4, "Demon EXP multiplier")) == 1, "a choice made in All settings shows in the menu");

        // the install fingerprint: SMT IV has code of its own built in, Apocalypse has none to be out of date on
        require(smt4.codeVersion.matches("[0-9a-f]{12}"), "SMT IV has a code fingerprint: " + smt4.codeVersion);
        require(apocalypse.codeVersion.isEmpty(), "Apocalypse has no overrides or patches, so no fingerprint");

        // every choice names a different enhancement, and none is shared by two options
        java.util.Set<String> seen = new java.util.HashSet<>();
        for (Titles.Option o : smt4.options) for (String[] c : o.choices) require(seen.add(c[1]), "enhancement " + c[1] + " belongs to one choice");
        System.out.println("TitleOptions: " + checks + " checks passed");
    }
}
