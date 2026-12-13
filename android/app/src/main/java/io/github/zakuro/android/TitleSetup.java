package io.github.zakuro.android;

import android.content.ContentResolver;
import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.os.StatFs;
import android.provider.OpenableColumns;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.util.Locale;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/**
 * Mikado's setup from the player's own files: one of the games it plays (Titles) as a decrypted .3ds/.cci/.cia
 * and, optionally, its DLC .cia. The files are copied into the app; the native side (crates/zakuro-android/src/setup.rs)
 * says which game it is (the title registry, titles/<id>/title.toml) and recompiles the game's code, with the title's
 * own overrides, into title.so with the compiler the APK carries; then the game is installed (GameImport.installBuilt),
 * its first-setup settings applied, and its cartridge art read for the picker. Nothing of any game comes with the app.
 */
final class TitleSetup {
    static { System.loadLibrary("zakuro_android"); }

    private static native String nativeInspect(String rom, String dlc);
    private static native String nativeBuild(String rom, String work, String kit, String programs, String data, String cache);
    private static native int[] nativeProgress();
    static native void nativeCancel();

    /** about what setup needs besides the game and DLC: the C (~200 MB), objects and some room */
    /**
     * Free space a setup or rebuild needs: the game's code as C (up to about 250 MB), its objects, the copy of them the build
     * cache keeps, and the library twice (built, then installed).
     */
    private static final long WORK_BYTES = 3L << 29;

    interface Ui {
        void say(String text);
        /** The player pressed Stop for this job (checked between steps that can be stopped). */
        default boolean cancelled() { return false; }
    }

    private TitleSetup() { }

    /**
     * Where a title's compiled objects are kept between builds (files/build-cache/<title ID>): a setup killed for memory
     * goes on from the files it finished, and a rebuild compiles only what changed. It is not part of the game: the
     * Storage screen lists it and deleting it only makes the next build slower.
     */
    static File buildCache(Context c, String id) { return new File(new File(c.getFilesDir(), "build-cache"), id); }

    static final String BUSY = "Another setup or rebuild is running. Wait for it to finish, then try again.";

    /**
     * The one setup or rebuild this process runs at a time, in work folders of its own: files/setup/job-*, and for a
     * game file going to a microSD card, its .setup/job-*. begin refuses a second job, so whatever is in those folders
     * when one begins is left from a job the app was closed in, and goes. Only the app's main process sets games up.
     * Apart from TitleSetup (no native library) so the host's tests can check it.
     */
    static final class Workspace {
        private static boolean running; // guarded by Workspace.class
        /** the job's folder in the app's files */
        final File dir;
        private File cardDir;

        private Workspace(File dir) { this.dir = dir; }

        static Workspace begin(File root) throws IOException {
            synchronized (Workspace.class) {
                if (running) throw new IOException(BUSY);
                running = true;
            }
            try { return new Workspace(fresh(root)); }
            catch (IOException | RuntimeException e) { synchronized (Workspace.class) { running = false; } throw e; }
        }

        /** The job's folder under root on the microSD card, made once. */
        File onCard(File root) throws IOException {
            if (cardDir == null) cardDir = fresh(root);
            return cardDir;
        }

        private static File fresh(File root) throws IOException {
            GameImport.mkdir(root);
            File[] left = root.listFiles();
            if (left != null) for (File f : left) GameImport.remove(f);
            return Files.createTempDirectory(root.toPath(), "job-").toFile();
        }

        /** Deletes the job's folders; another job can begin. */
        void end() {
            GameImport.remove(dir);
            if (cardDir != null) GameImport.remove(cardDir);
            synchronized (Workspace.class) { running = false; }
        }
    }

    static String displayName(Context c, Uri uri) {
        try (Cursor cursor = c.getContentResolver().query(uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) return cursor.getString(0);
        } catch (Exception ignored) { }
        return uri.getLastPathSegment();
    }

    private static long size(Context c, Uri uri) {
        try (Cursor cursor = c.getContentResolver().query(uri, new String[]{OpenableColumns.SIZE}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst() && !cursor.isNull(0)) return cursor.getLong(0);
        } catch (Exception ignored) { }
        return -1;
    }

    private static void copy(Context c, Uri from, File to, String what, Ui ui) throws IOException {
        long total = size(c, from), done = 0, shown = 0;
        ContentResolver r = c.getContentResolver();
        try (InputStream in = r.openInputStream(from); OutputStream out = new FileOutputStream(to)) {
            if (in == null) throw new IOException("The " + what + " can't be read.");
            byte[] buffer = new byte[1 << 20];
            for (int n; (n = in.read(buffer)) > 0; ) {
                if (ui.cancelled()) throw new IOException("Stopped.");
                out.write(buffer, 0, n);
                done += n;
                long now = System.currentTimeMillis();
                if (now - shown > 250) {
                    shown = now;
                    ui.say(String.format(Locale.ROOT, "Copying the %s… %d%s", what, total > 0 ? done * 100 / total : done >> 20, total > 0 ? "%" : " MB"));
                }
            }
        } catch (IOException e) {
            if (GameImport.outOfSpace(e)) throw new IOException("The device ran out of space while copying the " + what + ".");
            if (GameStorage.tooLarge(e)) throw new IOException(GameStorage.TOO_LARGE);
            throw e;
        }
    }

    /** The compiler's headers and runtime (assets/clang-kit.zip), unpacked once per app version. */
    private static File kit(Context c, Ui ui) throws Exception {
        File kit = new File(c.getFilesDir(), "clang-kit"), stamp = new File(kit, ".version");
        android.content.pm.PackageInfo info = c.getPackageManager().getPackageInfo(c.getPackageName(), 0);
        String version = info.getLongVersionCode() + "/" + info.lastUpdateTime;
        if (stamp.isFile() && version.equals(new String(Files.readAllBytes(stamp.toPath())))) return kit;
        ui.say("Unpacking the compiler…");
        GameImport.remove(kit);
        GameImport.mkdir(kit);
        String root = kit.getCanonicalPath() + File.separator;
        try (ZipInputStream zip = new ZipInputStream(c.getAssets().open("clang-kit.zip"))) {
            byte[] buffer = new byte[1 << 16];
            for (ZipEntry e; (e = zip.getNextEntry()) != null; ) {
                File out = new File(kit, e.getName()).getCanonicalFile();
                if (!out.getPath().startsWith(root)) throw new IOException("Bad compiler kit");
                if (e.isDirectory()) { GameImport.mkdir(out); continue; }
                GameImport.mkdir(out.getParentFile());
                try (OutputStream o = new FileOutputStream(out)) { for (int n; (n = zip.read(buffer)) > 0; ) o.write(buffer, 0, n); }
            }
        }
        Files.write(stamp.toPath(), version.getBytes());
        return kit;
    }

    private static String stage(int[] p) {
        switch (p[0]) {
            case 3: return "Writing the game's code as C… (about a minute)";
            case 4: return String.format(Locale.ROOT, "Compiling the game's code for this device… %d of %d files", p[1], p[2]);
            case 5: return "Linking the game's code…";
            default: return null;
        }
    }

    /**
     * Builds the game's code from game into setup/work/title.so for the mods switched on (their code patches and
     * modules are staged in a folder of the build's own, so the game's live one is left alone).
     */
    private static void build(Context c, String id, File game, File setup, Ui ui) throws Exception {
        // the compile needs every byte of memory it can get: a game left open (its process stays cached after the player
        // leaves it) is ended first, as starting another game does. The player left the game through its menu, which
        // warned about unsaved progress, so nothing is lost that wasn't already.
        if (GamePicker.processId(c) != -1) {
            ui.say("Closing the open game to free memory for the build…");
            GamePicker.endGame(c);
        }
        SetupPrecheck.Result check = SetupPrecheck.check(c);
        if (check.refusal != null) throw new IOException(check.refusal);
        if (check.note != null) ui.say(check.note);
        File kit = kit(c, ui);
        // the native build starts with its own cancel flag cleared: a Stop pressed before it is looked at here
        if (ui.cancelled()) throw new IOException("Stopped.");
        File work = new File(setup, "work"), data = new File(setup, "data");
        GameImport.mkdir(work);
        File mods = GameImport.modsDir(setup, id);
        GameImport.mkdir(mods);
        Port.stage(c, id, mods, true);

        // progress from the native side while it builds
        String[] error = {null};
        Thread builder = new Thread(() -> error[0] = nativeBuild(game.getAbsolutePath(), work.getAbsolutePath(), kit.getAbsolutePath(),
                c.getApplicationInfo().nativeLibraryDir, data.getAbsolutePath(), buildCache(c, id).getAbsolutePath()), "mikado-setup-build");
        long started = System.currentTimeMillis();
        builder.start();
        while (builder.isAlive()) {
            builder.join(500);
            String text = stage(nativeProgress());
            long minutes = (System.currentTimeMillis() - started) / 60000;
            if (text != null) ui.say(text + (minutes > 0 ? "\n" + minutes + " min so far" : ""));
        }
        if (error[0] != null) throw new IOException(error[0]);
    }

    /** After a build was installed: the mods' romfs and code go into the new game folder, and the library matches them. */
    private static void finish(Context c, String id) throws Exception {
        Port.apply(c, id, true);
        Port.markCodeBuilt(c, id);
    }

    /**
     * Builds the game's code again from the mods switched on now (Port.codePending says when that is due), keeping the
     * game, its DLC, saves and settings. Blocking: a worker thread.
     */
    static void rebuild(Context c, String id, Ui ui) throws Exception {
        Workspace job = Workspace.begin(new File(c.getFilesDir(), "setup"));
        File setup = job.dir;
        boolean installed = false;
        try {
            File version = GameImport.active(c, id);
            File rom = new File(version, "game/game.3ds"), dlc = new File(version, "dlc/dlc.cia");
            if (!rom.isFile()) throw new IOException("The game's file is missing. Set the game up again.");
            long free = new StatFs(c.getFilesDir().getAbsolutePath()).getAvailableBytes();
            if (free < WORK_BYTES) throw new IOException(String.format(Locale.ROOT, "Rebuilding needs about %.1f GB free; this device has %.1f GB.", WORK_BYTES / 1e9, free / 1e9));
            // the installed game's own files go into the new version: on internal storage a link (nothing is copied);
            // on a microSD card they stay where they are and the new version links them
            File card = GameStorage.cardFolder(version);
            File romFile, dlcFile;
            if (card != null) {
                romFile = rom.getCanonicalFile();
                dlcFile = dlc.isFile() ? dlc.getCanonicalFile() : null;
            } else {
                romFile = new File(setup, "game.3ds");
                dlcFile = dlc.isFile() ? new File(setup, "dlc.cia") : null;
                link(rom, romFile);
                if (dlcFile != null) link(dlc, dlcFile);
            }
            ui.say("Checking the mods…");
            build(c, id, romFile, setup, ui);
            ui.say("Installing…");
            Titles.setSetupUnfinished(c, id, true);
            GameImport.installBuilt(c, id, Titles.entry(id).name, romFile, new File(setup, "work/title.so"), dlcFile, card);
            Titles.setCodeCurrent(c, Titles.entry(id));
            installed = true;
            finish(c, id);
            Titles.setSetupUnfinished(c, id, false);
        } finally {
            // failed before the new version was active: the game is as it was
            if (!installed) Titles.setSetupUnfinished(c, id, false);
            job.end();
        }
    }

    private static void link(File from, File to) throws IOException {
        try { Files.createLink(to.toPath(), from.toPath()); }
        catch (IOException | UnsupportedOperationException e) { Files.copy(from.toPath(), to.toPath()); }
    }

    /**
     * Sets up whichever supported title the file is; gives its title ID. Blocking: a worker thread.
     */
    static String run(Context c, Uri rom, Uri dlc, Ui ui) throws Exception { return run(c, rom, dlc, false, null, ui); }

    /**
     * toCard: keep the game's files on the microSD card (GameStorage): the game file and DLC are copied straight
     * there, and its other files follow once it is installed. A game set up again stays where it is. expected: the title
     * ID of the game being set up again (the file must be that game), or null to take whichever game the file is.
     */
    static String run(Context c, Uri rom, Uri dlc, boolean toCard, String expected, Ui ui) throws Exception {
        File cardGames = toCard ? GameStorage.card(c) : null;
        if (toCard && cardGames == null) throw new IOException(GameStorage.NO_CARD);
        Workspace job = Workspace.begin(new File(c.getFilesDir(), "setup"));
        File setup = job.dir;
        // the game file's copy, beside where it goes on the card (the card's own volume), or in setup
        File cardSetup = null;
        String id = null;
        boolean installed = false;
        try {
            long files = Math.max(0, size(c, rom)) + (dlc == null ? 0 : Math.max(0, size(c, dlc)));
            long free = new StatFs(c.getFilesDir().getAbsolutePath()).getAvailableBytes();
            long need = (cardGames == null ? files : 0) + WORK_BYTES;
            if (free < need) throw new IOException(String.format(Locale.ROOT, "Setup needs about %.1f GB free; this device has %.1f GB.", need / 1e9, free / 1e9));
            if (cardGames != null) {
                long cardFree = GameStorage.cardFree(c), cardNeed = files + GameImport.margin(files);
                if (cardFree < cardNeed) throw new IOException(String.format(Locale.ROOT, "The game needs about %.1f GB free on the microSD card; it has %.1f GB.", cardNeed / 1e9, cardFree / 1e9));
                cardSetup = job.onCard(new File(cardGames, ".setup"));
            }
            File from = cardSetup != null ? cardSetup : setup;
            File romFile = new File(from, "game.3ds"), dlcFile = dlc == null ? null : new File(from, "dlc.cia");
            copy(c, rom, romFile, "game", ui);
            if (dlc != null) copy(c, dlc, dlcFile, "DLC", ui);
            if (ui.cancelled()) throw new IOException("Stopped.");
            ui.say("Checking the game…");
            // the title ID when the files can be used, else why not
            String answer = nativeInspect(romFile.getAbsolutePath(), dlcFile == null ? "" : dlcFile.getAbsolutePath());
            if (answer == null || !answer.matches("[0-9A-F]{16}")) throw new IOException(answer == null ? "The game file can't be checked." : answer);
            Titles.Entry game = Titles.setupEntry(answer, expected);
            id = answer;
            ui.say("This is " + game.name + ".");
            // set up again: the game stays where its files are now
            File card = null;
            if (Titles.installed(c).contains(id)) {
                File current = GameStorage.cardFolder(GameImport.pointed(c, id));
                if (current != null && !current.isDirectory()) throw new IOException(GameStorage.CARD_OUT);
                if (current != null) card = current;
                else if (cardSetup != null) throw new IOException(game.name + " is set up on internal storage. Set it up there again, or move it to the microSD card from the game list.");
            } else if (cardSetup != null) card = new File(cardGames, id);
            if (card != null && cardSetup == null) throw new IOException(game.name + " is kept on the microSD card. Set it up again with the card chosen.");
            build(c, id, romFile, setup, ui);
            ui.say("Installing…");
            Titles.setSetupUnfinished(c, id, true);
            GameImport.installBuilt(c, id, game.name, romFile, new File(setup, "work/title.so"), dlcFile, card);
            Titles.setCodeCurrent(c, game);
            installed = true;
            finish(c, id);
            if (card != null) {
                // its mods follow the game file onto the card
                ui.say("Moving the game's other files to the microSD card…");
                GameStorage.move(c, id, true, null);
            }
            Port.firstSetup(c, id);
            CartArt.refresh(c, id);
            Titles.setSetupUnfinished(c, id, false);
            Titles.setLaunchFailed(c, id, false);
            Titles.setCurrent(c, id);
            return id;
        } finally {
            job.end();
            // failed before the new version was active: the game is as it was
            if (!installed && id != null) Titles.setSetupUnfinished(c, id, false);
            // a first setup that failed after its game file went to the card: that copy goes too
            if (!installed && id != null && cardGames != null && !Titles.installed(c).contains(id)) GameImport.remove(new File(cardGames, id));
        }
    }
}
