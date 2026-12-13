package io.github.zakuro.android;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.view.View;

/**
 * Mikado's device HUD: a thin, semi-transparent bar on the bottom screen with the time on the left and the battery on the
 * right. Game places it (over the space the bottom screen leaves free, else along the bottom edge) and
 * calls {@link #update} once a second.
 */
final class HudBar extends View {
    static final float HEIGHT_DP = 22;

    private final float dp;
    private final Paint text = new Paint(Paint.ANTI_ALIAS_FLAG), line = new Paint(Paint.ANTI_ALIAS_FLAG), fill = new Paint(Paint.ANTI_ALIAS_FLAG), edge = new Paint(Paint.ANTI_ALIAS_FLAG);
    private String time = "", percent = "";
    private int battery = -1;
    private boolean charging;

    HudBar(Context c) {
        super(c);
        dp = c.getResources().getDisplayMetrics().density;
        u = dp; textSp = 12 * c.getResources().getDisplayMetrics().scaledDensity;
        text.setColor(0xF2FFFFFF); text.setTextSize(textSp);
        text.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        line.setStyle(Paint.Style.STROKE); line.setColor(0xF2FFFFFF); line.setStrokeWidth(1.2f * dp); line.setStrokeCap(Paint.Cap.ROUND);
        fill.setColor(0xF2FFFFFF);
        edge.setStyle(Paint.Style.STROKE); edge.setColor(0xFF000000); edge.setStrokeWidth(1.6f * dp); edge.setStrokeJoin(Paint.Join.ROUND);
        setBackgroundColor(0x8C000000);
        setContentDescription("Time and battery");
    }

    /** the size of everything in the bar, in pixels per dp: 1 dp, or more where the screen leaves room (setScale) */
    private float u;
    private final float textSp;

    /** Draws the bar and its contents {@code scale} times their normal size (1 or more). */
    void setScale(float scale) {
        float next = dp * Math.max(1f, scale);
        if (next == u) return;
        u = next;
        text.setTextSize(textSp * Math.max(1f, scale));
        line.setStrokeWidth(1.2f * u); edge.setStrokeWidth(1.6f * u);
        requestLayout(); invalidate();
    }

    /** the size factor setScale chose (1 or more) */
    float scale() { return u / dp; }

    /** the bar's height in pixels at its current scale */
    int barHeight() { return Math.round(HEIGHT_DP * u); }

    /** the width its time takes on the left, at its widest, plus a gap, in pixels */
    float leftSide() { return 10 * u + text.measureText("00:00 PM") + 8 * u; }

    /** the width its battery and percentage take on the right, at their widest, plus a gap, in pixels */
    float rightSide() { return 10 * u + text.measureText("100%") + 5 * u + 20 * u + 8 * u; } // onDraw, drawBattery

    /** Takes the time and battery the game already has (level -1 when unknown). */
    void update(String time, int level, boolean charging) {
        this.time = time; this.battery = level; this.charging = charging;
        this.percent = level >= 0 ? level + "%" : "";
        invalidate();
    }

    @Override protected void onMeasure(int w, int h) {
        setMeasuredDimension(MeasureSpec.getSize(w), barHeight());
    }

    @Override protected void onDraw(Canvas c) {
        float h = getHeight(), mid = h / 2, pad = 10 * u;
        float baseline = mid - (text.descent() + text.ascent()) / 2;
        c.drawText(time, pad, baseline, text);
        // from the right: battery percentage, battery
        float x = getWidth() - pad;
        if (!percent.isEmpty()) {
            x -= text.measureText(percent);
            c.drawText(percent, x, baseline, text);
            x -= 5 * u;
            drawBattery(c, x, mid);
        }
    }

    /** A battery outline filled to the level, a bolt while charging; returns its left edge. */
    private float drawBattery(Canvas c, float right, float mid) {
        float w = 20 * u, h = 10 * u, cap = 2 * u;
        RectF body = new RectF(right - w, mid - h / 2, right - cap, mid + h / 2);
        c.drawRoundRect(body, 2 * u, 2 * u, line);
        c.drawRect(right - cap, mid - h / 5, right, mid + h / 5, fill);
        float inset = 2 * u, level = Math.max(0, Math.min(100, battery)) / 100f;
        int saved = fill.getColor();
        if (battery >= 0 && battery <= 15 && !charging) fill.setColor(0xFFFF6B6B);
        c.drawRect(body.left + inset, body.top + inset, body.left + inset + (body.width() - 2 * inset) * level, body.bottom - inset, fill);
        fill.setColor(saved);
        if (charging) {
            Path bolt = new Path();
            float cx = body.centerX(), t = body.top - 2 * u, b = body.bottom + 2 * u;
            bolt.moveTo(cx + 1.5f * u, t); bolt.lineTo(cx - 3 * u, mid + 0.5f * u); bolt.lineTo(cx, mid + 0.5f * u);
            bolt.lineTo(cx - 1.5f * u, b); bolt.lineTo(cx + 3 * u, mid - 0.5f * u); bolt.lineTo(cx, mid - 0.5f * u); bolt.close();
            c.drawPath(bolt, edge); // dark edge: the bolt shows over a full battery and an empty one
            c.drawPath(bolt, fill);
        }
        return right - w;
    }
}
