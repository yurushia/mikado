package io.github.zakuro.android;

import android.graphics.Bitmap;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;

/**
 * Pictures the native side wrote (a title's logo or backdrop, read from the player's own game file): width and height
 * as little endian ints, then RGBA bytes. Nothing of the game is shipped with the app.
 */
final class Logo {
    private Logo() { }

    /** Width and height (little endian), then RGBA bytes. */
    static Bitmap decode(byte[] data) {
        if (data.length < 8) return null;
        ByteBuffer in = ByteBuffer.wrap(data).order(ByteOrder.LITTLE_ENDIAN);
        int w = in.getInt(), h = in.getInt();
        if (w <= 0 || h <= 0 || w > 4096 || h > 4096 || data.length != 8 + (long) w * h * 4) return null;
        int[] argb = new int[w * h];
        for (int i = 0; i < argb.length; i++) {
            int r = data[8 + i * 4] & 255, g = data[9 + i * 4] & 255, b = data[10 + i * 4] & 255, a = data[11 + i * 4] & 255;
            argb[i] = a << 24 | r << 16 | g << 8 | b;
        }
        return Bitmap.createBitmap(argb, w, h, Bitmap.Config.ARGB_8888);
    }
}
