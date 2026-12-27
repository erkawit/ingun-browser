package com.erkawit.ingunbrowser;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Shader;
import android.os.SystemClock;
import android.view.View;

/** The line that fills from red over orange to green while a file arrives. */
final class Meter extends View {
    private static final int[] COLORS = {0xffe2342d, 0xfff5a300, 0xff1f9d4d};
    private static final float ROUND = 1400;

    private final Paint fill = new Paint();
    private final Paint rest = new Paint();
    private final Path shape = new Path();
    /** Less than nothing while the size of the file is unknown. */
    private float share = -1;

    Meter(Context context, int color) {
        super(context);
        rest.setColor(color);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
    }

    void set(float share) {
        if (share == this.share) return;
        this.share = share;
        invalidate();
    }

    @Override
    protected void onSizeChanged(int width, int height, int oldWidth, int oldHeight) {
        fill.setShader(new LinearGradient(0, 0, width, 0, COLORS, null, Shader.TileMode.CLAMP));
        shape.reset();
        shape.addRoundRect(0, 0, width, height, height / 2f, height / 2f, Path.Direction.CW);
    }

    @Override
    protected void onDraw(Canvas canvas) {
        int width = getWidth(), height = getHeight();
        canvas.clipPath(shape);
        canvas.drawRect(0, 0, width, height, rest);
        if (share >= 0) {
            canvas.drawRect(0, 0, width * share, height, fill);
            return;
        }
        // A piece of the line moves along.
        boolean moves = ValueAnimator.areAnimatorsEnabled();
        float at = moves ? SystemClock.uptimeMillis() % (long) ROUND / ROUND : .5f;
        float start = width * (at * 1.3f - .3f);
        canvas.drawRect(start, 0, start + width * .3f, height, fill);
        if (moves) postInvalidateOnAnimation();
    }
}
