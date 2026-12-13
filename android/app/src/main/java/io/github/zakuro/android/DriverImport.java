package io.github.zakuro.android;

import android.content.Context;
import android.net.Uri;
import java.io.File;
import java.util.Comparator;
import java.util.UUID;

/**
 * Importing a custom Vulkan driver from a ZIP the player chose (the COMP menu's GPU driver page): checks that it holds an
 * Android ARM64 shared library, extracts it under files/drivers and selects it for the game. It runs native code inside
 * the app once chosen: see SECURITY.md.
 */
final class DriverImport {
    private DriverImport() { }

    /** Returns the text for the success dialog: the driver library's SHA-256. */
    static String installDriver(Context context, String id, Uri uri) throws Exception {
        String report = null;
        File home = new File(context.getFilesDir(),"drivers");
        if (!home.isDirectory() && !home.mkdirs()) throw new java.io.IOException("Cannot create driver storage");
        String key = UUID.randomUUID().toString();
        File stage = new File(home,key+".stage"), target = new File(home,key);
        if (!stage.mkdir()) throw new java.io.IOException("Cannot stage driver");
        boolean installed = false;
        try {
            try (java.io.InputStream input = context.getContentResolver().openInputStream(uri)) {
                if (input == null) throw new java.io.IOException("Cannot read driver ZIP");
                extractDriver(input,stage);
            }
            String library = GameSettings.driverLibrary(stage);
            try (java.io.InputStream input = new java.io.FileInputStream(new File(stage,library))) {
                byte[] header = Streams.readUpTo(input, 64);
                if (!arm64Driver(header)) throw new java.io.IOException("Driver library must be an Android ARM64 shared library");
            }
            report = GameImport.identity("the driver library (" + library + ")", GameImport.sha256(new File(stage,library)));
            if (!stage.renameTo(target)) throw new java.io.IOException("Cannot install driver");
            installed = true;
            if (!GameSettings.preferences(context).edit().putString(id+".driver",key).putBoolean(id+".advanced.custom_driver",true).commit())
                throw new java.io.IOException("Driver imported but selection could not be saved. Choose it in Performance settings.");
        } finally {
            if (!installed) try (java.util.stream.Stream<java.nio.file.Path> paths = java.nio.file.Files.walk(stage.toPath())) {
                for (java.nio.file.Path path : (Iterable<java.nio.file.Path>)paths.sorted(Comparator.reverseOrder())::iterator) java.nio.file.Files.deleteIfExists(path);
            }
        }
        return report;
    }
    static boolean arm64Driver(byte[] h) {
        return h.length >= 64 && h[0]==127 && h[1]=='E' && h[2]=='L' && h[3]=='F'
                && h[4]==2 && h[5]==1 && h[16]==3 && h[17]==0 && (h[18]&255)==183 && h[19]==0;
    }
    static void extractDriver(java.io.InputStream input, File stage) throws java.io.IOException {
        String root = stage.getCanonicalPath()+File.separator;
        long total=0; int count=0; byte[] buffer=new byte[32768];
        try (java.util.zip.ZipInputStream zip = new java.util.zip.ZipInputStream(input)) {
            java.util.zip.ZipEntry entry;
            while ((entry=zip.getNextEntry())!=null) {
                String name=entry.getName();
                if (++count>512 || name.isEmpty() || name.startsWith("/") || name.contains("\\") || name.contains(":")) throw new java.io.IOException("Unsafe driver ZIP entry");
                File output=new File(stage,name);
                if (!output.getCanonicalPath().startsWith(root)) throw new java.io.IOException("Driver ZIP escapes its folder");
                if (entry.isDirectory()) { if(!output.isDirectory() && !output.mkdirs()) throw new java.io.IOException("Cannot create driver directory"); continue; }
                if (output.exists()) throw new java.io.IOException("Duplicate driver ZIP entry");
                if (!output.getParentFile().isDirectory() && !output.getParentFile().mkdirs()) throw new java.io.IOException("Cannot create driver directory");
                long size=0;
                try (java.io.FileOutputStream stream=new java.io.FileOutputStream(output)) {
                    if (!output.setReadOnly()) throw new java.io.IOException("Cannot protect imported driver file");
                    int n;
                    while ((n=zip.read(buffer))!=-1) {
                        total+=n; size+=n;
                        if (total>256L*1024*1024 || size>128L*1024*1024) throw new java.io.IOException("Driver ZIP exceeds size limits");
                        stream.write(buffer,0,n);
                    }
                    stream.getFD().sync();
                }
            }
        }
        if(count==0) throw new java.io.IOException("Driver ZIP is empty");
    }
}
