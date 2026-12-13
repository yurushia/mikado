package io.github.zakuro.android;

import android.app.ActivityManager;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.os.BatteryManager;
import java.util.Locale;

/**
 * What a setup or rebuild looks at before it starts, because it takes tens of minutes at full processor load and
 * needs a good share of the device's memory: stopping with a reason now is better than being ended by Android at the
 * end of the longest files. The rules are plain (decide) so a host test covers them; check() reads the device.
 */
final class SetupPrecheck {
    /** Below this the longest files cannot compile at all (the largest need a few GB; 3dsrecomp builds one at a time). */
    static final long REFUSE_MEMORY = 1L << 30;
    /** Below this it works, slowly: only one compiler fits, and the other apps are the memory worth freeing. */
    static final long WARN_MEMORY = 3L << 30;
    /** Not on a charger and below this share of the battery, setup does not start. */
    static final int REFUSE_BATTERY = 25;

    static final class Result {
        /** Why setup must not start, or null. */
        final String refusal;
        /** What the player should know while it runs, or null. */
        final String note;
        Result(String refusal, String note) { this.refusal = refusal; this.note = note; }
    }

    private SetupPrecheck() { }

    /** availableMemory: bytes the system has to give (-1 if unknown); percent: battery 0 to 100 (-1 if unknown). */
    static Result decide(long availableMemory, boolean charging, int percent) {
        if (availableMemory >= 0 && availableMemory < REFUSE_MEMORY)
            return new Result(String.format(Locale.ROOT, "Only %.1f GB of memory is free, and building the game's code needs more than %.0f GB. Close other apps, including a game left open in the background, then try again.", availableMemory / 1073741824.0, REFUSE_MEMORY / 1073741824.0), null);
        if (!charging && percent >= 0 && percent < REFUSE_BATTERY)
            return new Result(String.format(Locale.ROOT, "The battery is at %d%% and not charging. Building the game's code takes a long time at full processor load: connect the charger, then try again.", percent), null);
        StringBuilder note = new StringBuilder();
        if (!charging) note.append("Keep the charger connected: this takes a while at full processor load.");
        if (availableMemory >= 0 && availableMemory < WARN_MEMORY) {
            if (note.length() > 0) note.append(' ');
            note.append(String.format(Locale.ROOT, "Memory is tight (%.1f GB free): closing other apps makes it faster.", availableMemory / 1073741824.0));
        }
        return new Result(null, note.length() == 0 ? null : note.toString());
    }

    static Result check(Context c) {
        long memory = -1;
        ActivityManager manager = (ActivityManager) c.getSystemService(Context.ACTIVITY_SERVICE);
        if (manager != null) {
            ActivityManager.MemoryInfo info = new ActivityManager.MemoryInfo();
            manager.getMemoryInfo(info);
            memory = info.availMem;
        }
        boolean charging = true;
        int percent = -1;
        Intent battery = c.registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        if (battery != null) {
            charging = battery.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != 0;
            int level = battery.getIntExtra(BatteryManager.EXTRA_LEVEL, -1), scale = battery.getIntExtra(BatteryManager.EXTRA_SCALE, -1);
            if (level >= 0 && scale > 0) percent = level * 100 / scale;
        }
        return decide(memory, charging, percent);
    }
}
