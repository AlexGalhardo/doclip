package com.alexgalhardo.doclip;

import android.app.Dialog;
import android.content.pm.ActivityInfo;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.SeekBar;
import android.widget.TextView;

import org.json.JSONObject;

import java.util.Locale;

/**
 * Full player surface of the {@link PlayerSession}: a seekable timeline, 0..100 volume, speed pills
 * and an on-demand immersive fullscreen. Outside fullscreen it keeps clear of the status and nav
 * bars. Leaving it hands the media over to the mini player.
 */
final class PlayerDialog {
    private static final float[] SPEEDS = {0.5f, 1.0f, 1.25f, 1.5f, 2.0f};
    private static final String[] SPEED_LABELS = {"0.5x", "1x", "1.25x", "1.5x", "2x"};

    private final DoClipActivity activity;
    private final PlayerSession session;
    private final JSONObject labels;
    private final int accent;
    private final int onAccent;
    private final Dialog dialog;

    private LinearLayout root;
    private LinearLayout header;
    private View divider;
    private LinearLayout speedBar;
    private FrameLayout videoContainer;
    private LinearLayout controls;
    private AspectSurfaceView videoView;
    private SeekBar timeline;
    private TextView clock;
    private Button playPauseBtn;
    private Button muteBtn;
    private SeekBar volumeBar;
    private TextView volumeValue;
    private Button fullscreenBtn;

    private boolean fullscreen;
    private boolean fullscreenRequested;
    private boolean scrubbing;
    private int windowedOrientation;

    PlayerDialog(DoClipActivity activity, PlayerSession session, JSONObject labels) {
        this.activity = activity;
        this.session = session;
        this.labels = labels;
        this.accent = PlayerSession.accent(labels);
        this.onAccent = PlayerSession.onAccent(labels);
        this.dialog = new Dialog(activity, android.R.style.Theme_Material_NoActionBar);
    }

    void show(String title) {
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
        activity.configureNonFullscreenSystemBars(dialog.getWindow());

        root = new LinearLayout(activity);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.BLACK);
        root.setFitsSystemWindows(true);
        root.setOnApplyWindowInsetsListener((view, insets) -> {
            int[] safe = fullscreen ? new int[]{0, 0} : activity.extractSafeInsetsPx(insets);
            view.setPadding(0, safe[0], 0, safe[1]);
            return insets;
        });

        buildHeader(title);
        buildSpeedBar();
        buildVideoStage();
        buildControls();
        applyWindowedLayout();
        showVolume();
        showPlaying(session.isPlaying());
        if (session.isPrepared()) onPrepared();

        dialog.setContentView(root);
        dialog.setOnKeyListener((d, keyCode, event) -> {
            if (keyCode != KeyEvent.KEYCODE_BACK || !fullscreen) return false;
            if (event.getAction() == KeyEvent.ACTION_UP) setFullscreen(false);
            return true;
        });
        dialog.setOnDismissListener(d -> {
            if (fullscreen) activity.setRequestedOrientation(windowedOrientation);
            session.onFullClosed(this);
        });
        dialog.show();
        root.requestApplyInsets();
    }

    void dismiss() {
        dialog.dismiss();
    }

    /** Applied once the media is prepared, since its shape decides the orientation. */
    void requestFullscreen() {
        fullscreenRequested = true;
        if (session.isPrepared()) enterRequestedFullscreen();
    }

    void onPrepared() {
        timeline.setMax(session.duration());
        onVideoSize(session.videoWidth(), session.videoHeight());
        // Audio-only files have no picture to enlarge.
        fullscreenBtn.setVisibility(session.isVideo() ? View.VISIBLE : View.GONE);
        onPosition(session.position());
        enterRequestedFullscreen();
    }

    private void enterRequestedFullscreen() {
        if (!fullscreenRequested || !session.isVideo()) return;
        fullscreenRequested = false;
        setFullscreen(true);
    }

    void onVideoSize(int width, int height) {
        videoView.setVideoSize(width, height);
    }

    void onPosition(int positionMs) {
        if (scrubbing) return;
        timeline.setProgress(positionMs);
        showClock(positionMs);
    }

    void onPlaying(boolean playing, boolean completed) {
        showPlaying(playing);
        if (completed) {
            onPosition(session.duration());
            playPauseBtn.setContentDescription(labels.optString("replay", "Replay"));
        }
    }

    private void buildHeader(String title) {
        header = new LinearLayout(activity);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setPadding(dp(16), dp(12), dp(16), dp(12));
        header.setBackgroundColor(Color.BLACK);
        header.setGravity(Gravity.CENTER_VERTICAL);

        TextView titleView = new TextView(activity);
        titleView.setText(title == null || title.isEmpty() ? "DoClip Preview" : title);
        titleView.setTextColor(Color.WHITE);
        titleView.setTextSize(15f);
        titleView.setSingleLine(true);
        titleView.setLayoutParams(new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button closeBtn = button(labels.optString("minimize", "Minimize"), 12f);
        closeBtn.setTextColor(Color.BLACK);
        closeBtn.setBackground(roundedBox(Color.WHITE, 0, 8));
        closeBtn.setPadding(dp(16), dp(6), dp(16), dp(6));
        closeBtn.setMinimumHeight(dp(34));
        closeBtn.setMinHeight(dp(34));
        closeBtn.setOnClickListener(v -> dialog.dismiss());

        header.addView(titleView);
        header.addView(closeBtn);
        root.addView(header);

        divider = new View(activity);
        divider.setBackgroundColor(Color.parseColor("#1F1F1F"));
        divider.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, Math.max(1, dp(1))));
        root.addView(divider);
    }

    private void buildSpeedBar() {
        speedBar = new LinearLayout(activity);
        speedBar.setOrientation(LinearLayout.HORIZONTAL);
        speedBar.setPadding(dp(12), dp(10), dp(12), dp(10));
        speedBar.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams wrap = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        wrap.setMargins(dp(16), dp(10), dp(16), dp(10));
        speedBar.setLayoutParams(wrap);
        speedBar.setBackground(roundedBox(Color.parseColor("#0A0A0A"), Color.parseColor("#262626"), 10));

        final Button[] pills = new Button[SPEEDS.length];
        for (int i = 0; i < SPEEDS.length; i++) {
            final float value = SPEEDS[i];
            Button pill = button(SPEED_LABELS[i], 11f);
            pill.setPadding(dp(4), dp(4), dp(4), dp(4));
            pill.setMinimumHeight(dp(32));
            pill.setMinHeight(dp(32));
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(0, dp(32), 1f);
            lp.setMargins(dp(3), 0, dp(3), 0);
            pill.setLayoutParams(lp);
            pill.setOnClickListener(v -> {
                session.setSpeed(value);
                stylePills(pills);
            });
            pills[i] = pill;
            speedBar.addView(pill);
        }
        stylePills(pills);
        root.addView(speedBar);
    }

    private void stylePills(Button[] pills) {
        for (int i = 0; i < pills.length; i++) {
            boolean active = SPEEDS[i] == session.speed();
            pills[i].setBackground(active
                    ? roundedBox(accent, 0, 7)
                    : roundedBox(Color.parseColor("#121212"), Color.parseColor("#333333"), 7));
            pills[i].setTextColor(active ? onAccent : Color.WHITE);
        }
    }

    private void buildVideoStage() {
        videoContainer = new FrameLayout(activity);
        videoContainer.setClipToPadding(true);

        videoView = new AspectSurfaceView(activity, session);
        videoView.setLayoutParams(new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
                Gravity.CENTER));

        // In fullscreen a tap reveals the controls; otherwise it toggles playback.
        videoContainer.setOnClickListener(v -> {
            if (fullscreen) {
                controls.setVisibility(
                        controls.getVisibility() == View.VISIBLE ? View.GONE : View.VISIBLE);
            } else {
                session.toggle();
            }
        });
        videoContainer.addView(videoView);
        root.addView(videoContainer);
    }

    private void buildControls() {
        controls = new LinearLayout(activity);
        controls.setOrientation(LinearLayout.VERTICAL);
        controls.setPadding(dp(8), dp(8), dp(8), dp(8));

        LinearLayout timelineRow = row();
        timeline = slider(labels.optString("seek", "Seek"));
        timeline.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar bar, int progress, boolean fromUser) {
                if (!fromUser) return;
                showClock(progress);
                if (!scrubbing) session.seekTo(progress);
            }

            @Override
            public void onStartTrackingTouch(SeekBar bar) {
                scrubbing = true;
            }

            @Override
            public void onStopTrackingTouch(SeekBar bar) {
                scrubbing = false;
                session.seekTo(bar.getProgress());
            }
        });
        clock = caption();
        timelineRow.addView(timeline);
        timelineRow.addView(clock);
        showClock(0);

        LinearLayout buttonRow = row();
        playPauseBtn = iconButton("\u25B6", labels.optString("play", "Play"));
        playPauseBtn.setOnClickListener(v -> session.toggle());

        muteBtn = iconButton("\uD83D\uDD0A", labels.optString("mute", "Mute"));
        muteBtn.setOnClickListener(v -> {
            session.toggleMute();
            showVolume();
        });

        volumeBar = slider(labels.optString("volumeLabel", "Volume"));
        volumeBar.setMax(100);
        volumeBar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar bar, int progress, boolean fromUser) {
                if (!fromUser) return;
                session.setVolume(progress);
                showVolume();
            }

            @Override
            public void onStartTrackingTouch(SeekBar bar) {
            }

            @Override
            public void onStopTrackingTouch(SeekBar bar) {
                session.saveVolume();
            }
        });
        volumeValue = caption();
        volumeValue.setMinWidth(dp(28));

        fullscreenBtn = iconButton("\u2922", labels.optString("fullscreen", "Fullscreen"));
        fullscreenBtn.setOnClickListener(v -> setFullscreen(!fullscreen));

        buttonRow.addView(playPauseBtn);
        buttonRow.addView(muteBtn);
        buttonRow.addView(volumeBar);
        buttonRow.addView(volumeValue);
        buttonRow.addView(fullscreenBtn);

        controls.addView(timelineRow);
        controls.addView(buttonRow);
        root.addView(controls);
    }

    private void showPlaying(boolean playing) {
        playPauseBtn.setText(playing ? "\u275A\u275A" : "\u25B6");
        playPauseBtn.setContentDescription(
                playing ? labels.optString("pause", "Pause") : labels.optString("play", "Play"));
    }

    private void showVolume() {
        int shown = session.shownVolume();
        volumeBar.setProgress(shown);
        volumeValue.setText(String.valueOf(shown));
        muteBtn.setText(shown == 0 ? "\uD83D\uDD07" : "\uD83D\uDD0A");
        muteBtn.setContentDescription(shown == 0
                ? labels.optString("unmute", "Unmute")
                : labels.optString("mute", "Mute"));
    }

    private void showClock(int positionMs) {
        clock.setText(formatClock(positionMs) + " / " + formatClock(timeline.getMax()));
    }

    private void setFullscreen(boolean on) {
        if (fullscreen == on) return;
        fullscreen = on;
        if (on) {
            windowedOrientation = activity.getRequestedOrientation();
            boolean portraitVideo = session.videoHeight() > session.videoWidth();
            activity.setRequestedOrientation(portraitVideo
                    ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
                    : ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE);
            applyFullscreenLayout();
        } else {
            activity.setRequestedOrientation(windowedOrientation);
            applyWindowedLayout();
        }
        setImmersive(on);
        fullscreenBtn.setContentDescription(on
                ? labels.optString("exitFullscreen", "Exit fullscreen")
                : labels.optString("fullscreen", "Fullscreen"));
        root.requestApplyInsets();
    }

    private void applyFullscreenLayout() {
        header.setVisibility(View.GONE);
        divider.setVisibility(View.GONE);
        speedBar.setVisibility(View.GONE);
        root.setPadding(0, 0, 0, 0);

        videoContainer.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));
        videoContainer.setBackgroundColor(Color.BLACK);

        controls.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        controls.setBackgroundColor(Color.BLACK);
    }

    private void applyWindowedLayout() {
        header.setVisibility(View.VISIBLE);
        divider.setVisibility(View.VISIBLE);
        speedBar.setVisibility(View.VISIBLE);
        controls.setVisibility(View.VISIBLE);

        LinearLayout.LayoutParams stage = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f);
        stage.setMargins(dp(16), 0, dp(16), dp(12));
        videoContainer.setLayoutParams(stage);
        videoContainer.setBackground(
                roundedBox(Color.parseColor("#090909"), Color.parseColor("#333333"), 12));

        LinearLayout.LayoutParams bar = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        bar.setMargins(dp(16), 0, dp(16), dp(16));
        controls.setLayoutParams(bar);
        controls.setBackground(
                roundedBox(Color.parseColor("#0A0A0A"), Color.parseColor("#262626"), 12));
    }

    private void setImmersive(boolean on) {
        Window window = dialog.getWindow();
        if (window == null) return;
        if (!on) activity.configureNonFullscreenSystemBars(window);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            if (on) window.setDecorFitsSystemWindows(false);
            WindowInsetsController bars = window.getInsetsController();
            if (bars == null) return;
            if (on) {
                bars.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                bars.hide(WindowInsets.Type.systemBars());
            } else {
                bars.show(WindowInsets.Type.systemBars());
            }
        } else {
            if (on) window.addFlags(WindowManager.LayoutParams.FLAG_FULLSCREEN);
            window.getDecorView().setSystemUiVisibility(on
                    ? View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    : View.SYSTEM_UI_FLAG_VISIBLE);
        }
    }

    private LinearLayout row() {
        LinearLayout line = new LinearLayout(activity);
        line.setOrientation(LinearLayout.HORIZONTAL);
        line.setGravity(Gravity.CENTER_VERTICAL);
        line.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        return line;
    }

    private SeekBar slider(String description) {
        SeekBar bar = new SeekBar(activity);
        bar.setContentDescription(description);
        bar.setProgressTintList(ColorStateList.valueOf(accent));
        bar.setThumbTintList(ColorStateList.valueOf(accent));
        bar.setLayoutParams(new LinearLayout.LayoutParams(0, dp(40), 1f));
        return bar;
    }

    private TextView caption() {
        TextView text = new TextView(activity);
        text.setTextColor(Color.WHITE);
        text.setTextSize(12f);
        text.setGravity(Gravity.CENTER);
        return text;
    }

    private Button button(String text, float textSize) {
        Button btn = new Button(activity);
        btn.setText(text);
        btn.setAllCaps(false);
        btn.setTextSize(textSize);
        return btn;
    }

    private Button iconButton(String glyph, String description) {
        Button btn = button(glyph, 14f);
        btn.setContentDescription(description);
        btn.setTextColor(Color.WHITE);
        btn.setBackground(roundedBox(Color.parseColor("#121212"), Color.parseColor("#333333"), 9));
        btn.setPadding(0, 0, 0, 0);
        btn.setMinWidth(0);
        btn.setMinimumWidth(0);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(dp(46), dp(42));
        lp.setMargins(dp(4), 0, dp(4), 0);
        btn.setLayoutParams(lp);
        return btn;
    }

    private GradientDrawable roundedBox(int fillColor, int strokeColor, int radiusDp) {
        float density = activity.getResources().getDisplayMetrics().density;
        GradientDrawable gd = new GradientDrawable();
        gd.setColor(fillColor);
        gd.setCornerRadius(radiusDp * density);
        if (strokeColor != 0) {
            gd.setStroke(Math.max(1, Math.round(density)), strokeColor);
        }
        return gd;
    }

    private int dp(int value) {
        return Math.round(value * activity.getResources().getDisplayMetrics().density);
    }

    private static String formatClock(int millis) {
        int total = Math.max(0, millis) / 1000;
        int hours = total / 3600;
        int minutes = (total % 3600) / 60;
        int seconds = total % 60;
        return hours > 0
                ? String.format(Locale.US, "%d:%02d:%02d", hours, minutes, seconds)
                : String.format(Locale.US, "%02d:%02d", minutes, seconds);
    }
}
