package com.erkawit.ingunbrowser;

import android.content.Context;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.content.res.ColorStateList;
import android.content.res.Configuration;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.ImageButton;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

/** Small helpers for building views in code, which avoids a layout library. */
final class Ui {
    static final int MATCH = ViewGroup.LayoutParams.MATCH_PARENT;
    static final int WRAP = ViewGroup.LayoutParams.WRAP_CONTENT;

    final Context context;
    private final float density;

    Ui(Context context) {
        this.context = context;
        density = context.getResources().getDisplayMetrics().density;
    }

    /** Gives an activity the theme from the settings. Call it before the activity gets its context. */
    static void applyTheme(android.app.Activity activity, Context base) {
        String theme = base.getSharedPreferences("settings", Context.MODE_PRIVATE).getString("theme", "system");
        if (theme.equals("system")) return;
        Configuration config = new Configuration();
        config.uiMode = theme.equals("dark") ? Configuration.UI_MODE_NIGHT_YES : Configuration.UI_MODE_NIGHT_NO;
        activity.applyOverrideConfiguration(config);
    }

    boolean isDark() {
        return (context.getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
    }

    int dp(float value) {
        return Math.round(value * density);
    }

    int color(int id) {
        return context.getColor(id);
    }

    GradientDrawable rounded(int color, float radius) {
        GradientDrawable shape = new GradientDrawable();
        shape.setColor(color);
        shape.setCornerRadius(dp(radius));
        return shape;
    }

    RippleDrawable ripple(GradientDrawable shape) {
        GradientDrawable mask = shape == null ? rounded(0xffffffff, 10) : null;
        return new RippleDrawable(ColorStateList.valueOf(color(R.color.accent) & 0x33ffffff), shape, mask);
    }

    LinearLayout column() {
        LinearLayout layout = new LinearLayout(context);
        layout.setOrientation(LinearLayout.VERTICAL);
        return layout;
    }

    LinearLayout row() {
        LinearLayout layout = new LinearLayout(context);
        layout.setGravity(Gravity.CENTER_VERTICAL);
        return layout;
    }

    TextView text(CharSequence value, float size, int colorId) {
        TextView view = new TextView(context);
        view.setText(value);
        view.setTextSize(size);
        view.setTextColor(color(colorId));
        return view;
    }

    TextView line(CharSequence value, float size, int colorId) {
        TextView view = text(value, size, colorId);
        view.setSingleLine();
        view.setEllipsize(TextUtils.TruncateAt.END);
        return view;
    }

    ImageButton button(int icon, int label, View.OnClickListener click) {
        ImageButton view = new ImageButton(context);
        view.setImageResource(icon);
        view.setImageTintList(ColorStateList.valueOf(color(R.color.ink)));
        view.setScaleType(ImageView.ScaleType.CENTER);
        view.setBackground(ripple(null));
        view.setContentDescription(context.getString(label));
        view.setTooltipText(context.getString(label));
        view.setOnClickListener(click);
        view.setLayoutParams(new LinearLayout.LayoutParams(dp(48), dp(48)));
        return view;
    }

    static LinearLayout.LayoutParams fill() {
        return new LinearLayout.LayoutParams(0, WRAP, 1);
    }

    static LinearLayout.LayoutParams rest() {
        return new LinearLayout.LayoutParams(MATCH, 0, 1);
    }

    static LinearLayout.LayoutParams wide(int height) {
        return new LinearLayout.LayoutParams(MATCH, height);
    }

    static FrameLayout.LayoutParams cover() {
        return new FrameLayout.LayoutParams(MATCH, MATCH);
    }
}
