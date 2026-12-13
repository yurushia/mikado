package io.github.zakuro.android;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.LayerDrawable;
import android.graphics.drawable.StateListDrawable;
import android.util.TypedValue;
import android.view.View;
import android.widget.TextView;

/**
 * The look of Mikado's front end (the game picker, both its screens, and a game's page): dark glass over a game's
 * blurred backdrop. Every panel is a near-black tint with a faint sheen from the top, a fine light edge and the same
 * corners; rows are lighter glass that turns to the accent when chosen. The in-game menu keeps its own look (Palette).
 *
 * <p>The glass is not a live blur: the backdrop behind it was blurred once when it was read (Backdrop), so a
 * panel over it only has to tint it. Nothing here costs anything per frame.
 */
final class Glass {
    private Glass() { }

    /** The ground when a game has no backdrop: dark grey, deepening to black downward. */
    static final int GROUND_TOP = 0xFF1B1B1E, GROUND_BOTTOM = 0xFF060607;
    /** Over a backdrop, so that light text reads on any game's colours. */
    static final int SCRIM_TOP = 0x8C060607, SCRIM_BOTTOM = 0xD9040405;
    static final int TINT = 0x660E0E10;
    static final int SHEEN_TOP = 0x2EFFFFFF, SHEEN_BOTTOM = 0x0AFFFFFF;
    static final int EDGE = 0x47FFFFFF;
    // rows keep a visible edge on black so each touch target reads as one
    static final int ROW = 0x14FFFFFF, ROW_EDGE = 0x2EFFFFFF;
    static final int CHOSEN = 0x3D7CCBEB, CHOSEN_EDGE = Port.ACCENT;
    static final int DIM = 0x0AFFFFFF;
    static final int INK = Port.INK, MUTED = Port.MUTED, FAINT = 0xFF8C8D93, ACCENT = Port.ACCENT;
    static final int PANEL_RADIUS = 22, ROW_RADIUS = 16, CHIP_RADIUS = 12;

    static int dp(Context c, float v) { return Math.round(v * c.getResources().getDisplayMetrics().density); }

    private static GradientDrawable fill(Context c, int top, int bottom, int radius) {
        GradientDrawable g = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM, new int[]{top, bottom});
        g.setCornerRadius(dp(c, radius));
        return g;
    }

    private static GradientDrawable edge(Context c, int color, float width, int radius) {
        GradientDrawable g = new GradientDrawable();
        g.setColor(0);
        g.setCornerRadius(dp(c, radius));
        g.setStroke(Math.max(1, dp(c, width)), color);
        return g;
    }

    /** A pane of glass: tint, sheen, edge. */
    static Drawable panel(Context c) { return panel(c, PANEL_RADIUS); }

    static Drawable panel(Context c, int radius) {
        GradientDrawable tint = new GradientDrawable();
        tint.setColor(TINT);
        tint.setCornerRadius(dp(c, radius));
        return new LayerDrawable(new Drawable[]{tint, fill(c, SHEEN_TOP, SHEEN_BOTTOM, radius), edge(c, EDGE, 1.2f, radius)});
    }

    /** A row of a list on glass: lighter glass, accent glass with an accent edge when chosen (activated), focused or pressed. */
    static Drawable row(Context c, boolean enabled) {
        StateListDrawable states = new StateListDrawable();
        Drawable chosen = new LayerDrawable(new Drawable[]{fill(c, CHOSEN, 0x247CCBEB, ROW_RADIUS), edge(c, CHOSEN_EDGE, 2f, ROW_RADIUS)});
        states.addState(new int[]{android.R.attr.state_activated}, chosen);
        states.addState(new int[]{android.R.attr.state_focused}, chosen);
        states.addState(new int[]{android.R.attr.state_pressed}, chosen);
        states.addState(new int[]{}, new LayerDrawable(new Drawable[]{
                fill(c, enabled ? ROW : DIM, enabled ? 0x08FFFFFF : 0x04FFFFFF, ROW_RADIUS), edge(c, ROW_EDGE, 1f, ROW_RADIUS)}));
        return states;
    }

    /** The main button of a page: solid accent with dark text, lighter with a white edge when focused. */
    static Drawable primary(Context c) {
        StateListDrawable states = new StateListDrawable();
        Drawable lit = new LayerDrawable(new Drawable[]{fill(c, 0xFFC6EAF7, 0xFF8FD3EE, ROW_RADIUS), edge(c, 0xFFFFFFFF, 2f, ROW_RADIUS)});
        states.addState(new int[]{android.R.attr.state_focused}, lit);
        states.addState(new int[]{android.R.attr.state_pressed}, lit);
        states.addState(new int[]{}, fill(c, 0xFFA9DDF1, 0xFF73C1E3, ROW_RADIUS));
        return states;
    }

    /** A small pill of glass (a fact about a game: "16:9", "On microSD card"). */
    static TextView chip(Context c, String text, boolean accent) {
        TextView t = new TextView(c);
        t.setText(text);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        t.setTextColor(accent ? ACCENT : INK);
        t.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        t.setSingleLine(true);
        t.setPadding(dp(c, 12), dp(c, 5), dp(c, 12), dp(c, 5));
        t.setBackground(new LayerDrawable(new Drawable[]{
                fill(c, accent ? 0x267CCBEB : 0x1FFFFFFF, accent ? 0x147CCBEB : 0x0DFFFFFF, CHIP_RADIUS),
                edge(c, accent ? 0x8C7CCBEB : 0x38FFFFFF, 1f, CHIP_RADIUS)}));
        return t;
    }

    /** A small accent heading in capitals with wide spacing. */
    static TextView heading(Context c, String text) {
        TextView t = new TextView(c);
        t.setText(text.toUpperCase(java.util.Locale.ROOT));
        t.setTextColor(ACCENT);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setLetterSpacing(0.16f);
        return t;
    }

    /** The app's version name (AndroidManifest versionName), "0" if it can't be read. */
    static String version(Context c) {
        try { return c.getPackageManager().getPackageInfo(c.getPackageName(), 0).versionName; } catch (Exception e) { return "0"; }
    }

    /** The app's name as a heading, followed by its version, smaller and muted ("MIKADO  v0.1"). */
    static TextView brand(Context c) {
        TextView t = heading(c, "Mikado");
        String name = t.getText().toString(), version = "  v" + version(c);
        android.text.SpannableString s = new android.text.SpannableString(name + version);
        int end = s.length();
        s.setSpan(new android.text.style.ForegroundColorSpan(MUTED), name.length(), end, 0);
        s.setSpan(new android.text.style.StyleSpan(Typeface.NORMAL), name.length(), end, 0);
        t.setText(s);
        return t;
    }

    static TextView text(Context c, String text, float sp, int color, boolean bold) {
        TextView t = new TextView(c);
        t.setText(text);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, sp);
        t.setTextColor(color);
        if (bold) t.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
        return t;
    }

    /**
     * The ground behind the glass: a game's blurred backdrop scaled to cover the view (cut to its shape) under a
     * scrim, or the plain dark ground without one. Draws one bitmap and one gradient: as cheap as a plain background.
     */
    static final class Ground extends Drawable {
        private final Paint picture = new Paint(Paint.FILTER_BITMAP_FLAG | Paint.DITHER_FLAG);
        private final Paint shade = new Paint(Paint.DITHER_FLAG);
        private final Matrix matrix = new Matrix();
        private Bitmap backdrop;
        private float scrim = 1f;

        /** The backdrop to show (null: the dark ground). The caller owns the bitmap and lets it go. */
        void set(Bitmap backdrop) { this.backdrop = backdrop; shaders(); invalidateSelf(); }

        /** How dark the scrim is, 0..1 (1: normal). */
        void scrim(float amount) { scrim = amount; shaders(); invalidateSelf(); }

        @Override protected void onBoundsChange(android.graphics.Rect b) { shaders(); }

        private void shaders() {
            android.graphics.Rect b = getBounds();
            if (b.isEmpty()) return;
            shade.setShader(backdrop == null
                    ? new LinearGradient(0, b.top, 0, b.bottom, GROUND_TOP, GROUND_BOTTOM, Shader.TileMode.CLAMP)
                    : new LinearGradient(0, b.top, 0, b.bottom, scale(SCRIM_TOP, scrim), scale(SCRIM_BOTTOM, scrim), Shader.TileMode.CLAMP));
        }

        private static int scale(int argb, float amount) {
            return Color.argb(Math.round(Math.min(255, Color.alpha(argb) * amount)), Color.red(argb), Color.green(argb), Color.blue(argb));
        }

        @Override public void draw(Canvas canvas) {
            android.graphics.Rect b = getBounds();
            if (b.isEmpty()) return;
            Bitmap shown = backdrop;
            if (shown != null && !shown.isRecycled()) {
                float s = Math.max((float) b.width() / shown.getWidth(), (float) b.height() / shown.getHeight());
                matrix.setScale(s, s);
                matrix.postTranslate(b.left + (b.width() - shown.getWidth() * s) / 2, b.top + (b.height() - shown.getHeight() * s) / 2);
                canvas.drawBitmap(shown, matrix, picture);
            }
            canvas.drawRect(b, shade);
        }

        @Override public void setAlpha(int alpha) { }
        @Override public void setColorFilter(android.graphics.ColorFilter f) { }
        @Override public int getOpacity() { return android.graphics.PixelFormat.OPAQUE; }
    }

    /** Fades a view's content in (a quick crossfade where the picker changes what it shows). */
    static void fadeIn(View v) {
        v.setAlpha(0f);
        v.animate().alpha(1f).setDuration(220).start();
    }
}
