package io.github.zakuro.android;

/** SetupPrecheck.decide: what stops a setup, what it only warns about, and that a good device is told nothing. */
public final class SetupPrecheckCheck {
    private static int checks;
    private static void require(boolean ok, String what) { checks++; if (!ok) throw new AssertionError(what); }

    public static void main(String[] args) {
        final long GB = 1L << 30;
        SetupPrecheck.Result good = SetupPrecheck.decide(6 * GB, true, 80);
        require(good.refusal == null && good.note == null, "plenty of memory, charging: nothing said");
        require(SetupPrecheck.decide(-1, true, -1).refusal == null && SetupPrecheck.decide(-1, true, -1).note == null, "unknown readings are not held against the player");

        SetupPrecheck.Result low = SetupPrecheck.decide(GB / 2, true, 80);
        require(low.refusal != null && low.refusal.contains("Close other apps"), "under 1 GB of memory stops it: " + low.refusal);
        require(SetupPrecheck.decide(SetupPrecheck.REFUSE_MEMORY, true, 80).refusal == null, "exactly 1 GB is allowed");

        SetupPrecheck.Result tight = SetupPrecheck.decide(2 * GB, true, 80);
        require(tight.refusal == null && tight.note != null && tight.note.contains("Memory is tight"), "1 to 3 GB works with a note: " + tight.note);
        require(SetupPrecheck.decide(3 * GB, true, 80).note == null, "3 GB needs no note");

        SetupPrecheck.Result empty = SetupPrecheck.decide(6 * GB, false, 10);
        require(empty.refusal != null && empty.refusal.contains("connect the charger") && empty.refusal.contains("10%"), "a low battery off the charger stops it: " + empty.refusal);
        require(SetupPrecheck.decide(6 * GB, true, 10).refusal == null, "a low battery on the charger is fine");
        require(SetupPrecheck.decide(6 * GB, false, SetupPrecheck.REFUSE_BATTERY).refusal == null, "25% off the charger is allowed");
        SetupPrecheck.Result unplugged = SetupPrecheck.decide(6 * GB, false, 60);
        require(unplugged.refusal == null && unplugged.note.contains("Keep the charger connected"), "off the charger but charged: a note");
        SetupPrecheck.Result both = SetupPrecheck.decide(2 * GB, false, 60);
        require(both.note.contains("Keep the charger") && both.note.contains("Memory is tight"), "both notes together: " + both.note);
        require(SetupPrecheck.decide(GB / 2, false, 10).refusal.contains("memory is free"), "memory is judged first when both are wrong");
        require(SetupPrecheck.decide(GB / 2, true, 80).refusal.contains("0.5 GB"), "the free memory is told in GB: " + SetupPrecheck.decide(GB / 2, true, 80).refusal);
        System.out.println("SetupPrecheck: " + checks + " checks passed");
    }
}
