package com.alexgalhardo.doclip;

import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.InsetDrawable;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.PopupWindow;

import org.json.JSONObject;

/**
 * Floating video window above the bottom navigation. NativeActivity owns the activity surface, so
 * views added to its content are never drawn and the video needs a window of its own. It is not
 * focusable: touches outside it and the back key still reach the app.
 */
final class MiniVideoWindow {
    // Height of the bottom navigation bar in `ui/app.slint`.
    private static final int BOTTOM_NAV_DP = 72;
    private static final int MARGIN_DP = 12;
    private static final int MAX_WIDTH_DP = 200;
    private static final int MIN_WIDTH_DP = 128;
    private static final int MAX_HEIGHT_DP = 150;

    private final DoClipActivity activity;
    private final PlayerSession session;
    private final FrameLayout root;
    private final AspectSurfaceView video;
    private final ImageView playPause;
    private final ImageView repeat;
    private final JSONObject labels;
    private final View.OnLayoutChangeListener relayout =
            (v, l, t, r, b, oldL, oldT, oldR, oldB) -> v.post(this::reposition);
    private PopupWindow popup;
    private int x;
    private int y;

    MiniVideoWindow(DoClipActivity activity, PlayerSession session, JSONObject labels) {
        this.activity = activity;
        this.session = session;
        this.labels = labels;

        root = new FrameLayout(activity);
        GradientDrawable frame = new GradientDrawable();
        frame.setColor(Color.BLACK);
        frame.setCornerRadius(dp(8));
        frame.setStroke(dp(2), PlayerSession.accent(labels));
        root.setBackground(frame);
        root.setPadding(dp(2), dp(2), dp(2), dp(2));
        root.setContentDescription(labels.optString("expand", "Expand player"));
        root.setOnClickListener(v -> session.openFull(false));

        video = new AspectSurfaceView(activity, session);
        root.addView(video, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
                Gravity.CENTER));

        // Added first: on a very wide video the close button wins where the two targets meet.
        repeat = addButton("ic_repeat", "repeatLabel", "Repeat", Gravity.BOTTOM | Gravity.END);
        repeat.setOnClickListener(v -> session.toggleRepeat());
        addButton("ic_fullscreen", "expand", "Expand player", Gravity.TOP | Gravity.START)
                .setOnClickListener(v -> session.openFull(false));
        addButton("ic_close", "stop", "Stop playback", Gravity.TOP | Gravity.END)
                .setOnClickListener(v -> session.stop());
        playPause = addButton("ic_play", "play", "Play", Gravity.CENTER);
        playPause.setOnClickListener(v -> session.toggle());
    }

    /** A 48dp touch target around a smaller dark circle. */
    private ImageView addButton(String icon, String key, String fallback, int gravity) {
        ImageView button = new ImageView(activity);
        button.setImageResource(drawable(icon));
        button.setScaleType(ImageView.ScaleType.CENTER);
        button.setFocusable(true);
        button.setContentDescription(labels.optString(key, fallback));
        GradientDrawable circle = new GradientDrawable();
        circle.setShape(GradientDrawable.OVAL);
        circle.setColor(Color.argb(150, 0, 0, 0));
        button.setBackground(new InsetDrawable(circle, dp(6)));
        button.setPadding(0, 0, 0, 0);
        root.addView(button, new FrameLayout.LayoutParams(dp(48), dp(48), gravity));
        return button;
    }

    private int drawable(String name) {
        return activity.getResources()
                .getIdentifier(name, "drawable", activity.getPackageName());
    }

    void show(int videoWidth, int videoHeight) {
        float aspect = videoHeight > 0 ? (float) videoWidth / videoHeight : 16f / 9f;
        int width = dp(MAX_WIDTH_DP);
        int height = Math.round(width / aspect);
        if (height > dp(MAX_HEIGHT_DP)) {
            height = dp(MAX_HEIGHT_DP);
            width = Math.max(dp(MIN_WIDTH_DP), Math.round(height * aspect));
        }
        video.setVideoSize(videoWidth, videoHeight);
        onPlaying(session.isPlaying());
        showRepeat();

        View decor = activity.getWindow().getDecorView();
        popup = new PopupWindow(root, width, height);
        x = Math.max(0, decor.getWidth() - width - dp(MARGIN_DP));
        y = Math.max(0, decor.getHeight() - height - bottomOffsetPx());
        popup.showAtLocation(decor, Gravity.NO_GRAVITY, x, y);
        decor.addOnLayoutChangeListener(relayout);
        root.post(this::reposition);
    }

    private int bottomOffsetPx() {
        return dp(activity.safeBottomDp() + BOTTOM_NAV_DP + MARGIN_DP);
    }

    /**
     * The origin of popup coordinates differs across Android versions (with or without system
     * bars), so the window is corrected from where it actually landed on screen.
     */
    private void reposition() {
        if (popup == null || !popup.isShowing()) return;
        View decor = activity.getWindow().getDecorView();
        int[] host = new int[2];
        int[] actual = new int[2];
        decor.getLocationOnScreen(host);
        root.getLocationOnScreen(actual);
        int dx = host[0] + decor.getWidth() - popup.getWidth() - dp(MARGIN_DP) - actual[0];
        int dy = host[1] + decor.getHeight() - popup.getHeight() - bottomOffsetPx() - actual[1];
        if (dx == 0 && dy == 0) return;
        x += dx;
        y += dy;
        popup.update(x, y, popup.getWidth(), popup.getHeight());
    }

    void onVideoSize(int width, int height) {
        video.setVideoSize(width, height);
    }

    void showRepeat() {
        boolean on = session.isRepeat();
        repeat.setColorFilter(on ? PlayerSession.accent(labels) : Color.WHITE);
        repeat.setSelected(on);
    }

    void onPlaying(boolean playing) {
        playPause.setImageResource(drawable(playing ? "ic_pause" : "ic_play"));
        playPause.setContentDescription(
                playing ? labels.optString("pause", "Pause") : labels.optString("play", "Play"));
    }

    void dismiss() {
        if (popup == null) return;
        activity.getWindow().getDecorView().removeOnLayoutChangeListener(relayout);
        popup.dismiss();
        popup = null;
    }

    private int dp(int value) {
        return Math.round(value * activity.getResources().getDisplayMetrics().density);
    }
}
