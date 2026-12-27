package com.alexgalhardo.doclip;

import android.app.Dialog;
import android.content.pm.ActivityInfo;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.util.TypedValue;
import android.os.Build;
import android.text.TextUtils;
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
import android.widget.ImageButton;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.SeekBar;
import android.widget.TextView;

import org.json.JSONObject;

import java.util.Locale;

/**
 * Full player surface of the {@link PlayerSession}: a seekable timeline, 0..100 volume, a button
 * that steps through the speeds and an on-demand immersive fullscreen. Outside fullscreen it keeps clear of the status and nav
 * bars. Leaving it hands the media over to the mini player.
 */
final class PlayerDialog {
    private static final float[] SPEEDS = {0.5f, 1.0f, 1.25f, 1.5f, 2.0f};
    // Dark tokens of `shared/design.rs`: the player is dark in both themes.
    private static final int BG = 0xFF0B0D10;
    private static final int TEXT = 0xFFF4F6F8;
    private static final int MUTED = 0xFFA3ADBA;

    private final DoClipActivity activity;
    private final PlayerSession session;
    private final JSONObject labels;
    private final int accent;
    private final Dialog dialog;

    private LinearLayout root;
    private LinearLayout header;
    private TextView titleView;
    private Button speedBtn;
    private FrameLayout videoContainer;
    private LinearLayout controls;
    private AspectSurfaceView videoView;
    private SeekBar timeline;
    private TextView clock;
    private ImageButton playPauseBtn;
    private ImageButton muteBtn;
    private SeekBar volumeBar;
    private TextView volumeValue;
    private ImageButton fullscreenBtn;
    private ImageButton repeatBtn;

    private boolean fullscreen;
    private boolean fullscreenRequested;
    private boolean scrubbing;
    private int windowedOrientation;

    PlayerDialog(DoClipActivity activity, PlayerSession session, JSONObject labels) {
        this.activity = activity;
        this.session = session;
        this.labels = labels;
        this.accent = PlayerSession.accent(labels);
        this.dialog = new Dialog(activity, android.R.style.Theme_Material_NoActionBar);
    }

    void show(String title) {
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
        configureSystemBars(dialog.getWindow());

        root = new LinearLayout(activity);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(BG);
        root.setFitsSystemWindows(true);
        root.setOnApplyWindowInsetsListener((view, insets) -> {
            int[] safe = fullscreen ? new int[]{0, 0} : activity.extractSafeInsetsPx(insets);
            view.setPadding(0, safe[0], 0, safe[1]);
            return insets;
        });

        buildHeader();
        buildVideoStage();
        buildTitle(title);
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

    private void buildHeader() {
        header = row();
        header.setPadding(dp(4), dp(8), dp(16), dp(8));

        ImageButton back = iconButton("ic_back", labels.optString("minimize", "Minimize"));
        back.setOnClickListener(v -> dialog.dismiss());

        TextView heading = new TextView(activity);
        heading.setText(labels.optString("nowPlaying", "Now playing"));
        heading.setTextColor(TEXT);
        heading.setTextSize(20f);
        heading.setTypeface(heading.getTypeface(), Typeface.BOLD);
        heading.setSingleLine(true);
        heading.setEllipsize(TextUtils.TruncateAt.END);
        heading.setPadding(dp(8), 0, 0, 0);
        heading.setLayoutParams(new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        header.addView(back);
        header.addView(heading);
        root.addView(header);
    }

    private void buildTitle(String title) {
        titleView = new TextView(activity);
        titleView.setText(title == null || title.isEmpty() ? "DoClip" : title);
        titleView.setTextColor(TEXT);
        titleView.setTextSize(18f);
        titleView.setTypeface(titleView.getTypeface(), Typeface.BOLD);
        titleView.setMaxLines(2);
        titleView.setEllipsize(TextUtils.TruncateAt.END);
        titleView.setPadding(dp(16), dp(12), dp(16), dp(4));
        root.addView(titleView);
    }

    private void buildVideoStage() {
        videoContainer = new FrameLayout(activity);
        videoContainer.setClipToPadding(true);
        videoContainer.setBackgroundColor(Color.BLACK);
        videoContainer.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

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
        controls.setPadding(dp(8), dp(4), dp(8), dp(8));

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
        repeatBtn = iconButton("ic_repeat", labels.optString("repeatLabel", "Repeat"));
        repeatBtn.setOnClickListener(v -> session.toggleRepeat());
        showRepeat();
        timelineRow.addView(timeline);
        timelineRow.addView(clock);
        timelineRow.addView(repeatBtn);
        showClock(0);

        LinearLayout buttonRow = row();
        playPauseBtn = iconButton("ic_play", labels.optString("play", "Play"));
        playPauseBtn.setOnClickListener(v -> session.toggle());

        muteBtn = iconButton("ic_volume", labels.optString("mute", "Mute"));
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

        speedBtn = button("", 14f);
        speedBtn.setTextColor(TEXT);
        speedBtn.setTypeface(speedBtn.getTypeface(), Typeface.BOLD);
        speedBtn.setBackgroundResource(ripple());
        speedBtn.setPadding(0, 0, 0, 0);
        speedBtn.setMinWidth(0);
        speedBtn.setMinimumWidth(0);
        speedBtn.setLayoutParams(new LinearLayout.LayoutParams(dp(56), dp(48)));
        speedBtn.setOnClickListener(v -> {
            session.setSpeed(nextSpeed());
            showSpeed();
        });
        showSpeed();

        fullscreenBtn = iconButton("ic_fullscreen", labels.optString("fullscreen", "Fullscreen"));
        fullscreenBtn.setOnClickListener(v -> setFullscreen(!fullscreen));

        buttonRow.addView(playPauseBtn);
        buttonRow.addView(muteBtn);
        buttonRow.addView(volumeBar);
        buttonRow.addView(volumeValue);
        buttonRow.addView(speedBtn);
        buttonRow.addView(fullscreenBtn);

        controls.addView(timelineRow);
        controls.addView(buttonRow);
        root.addView(controls);
    }

    private void showPlaying(boolean playing) {
        playPauseBtn.setImageResource(drawable(playing ? "ic_pause" : "ic_play"));
        playPauseBtn.setContentDescription(
                playing ? labels.optString("pause", "Pause") : labels.optString("play", "Play"));
    }

    void showRepeat() {
        boolean on = session.isRepeat();
        repeatBtn.setColorFilter(on ? accent : TEXT);
        repeatBtn.setSelected(on);
    }

    private void showVolume() {
        int shown = session.shownVolume();
        volumeBar.setProgress(shown);
        volumeValue.setText(String.valueOf(shown));
        muteBtn.setImageResource(drawable(shown == 0 ? "ic_muted" : "ic_volume"));
        muteBtn.setContentDescription(shown == 0
                ? labels.optString("unmute", "Unmute")
                : labels.optString("mute", "Mute"));
    }

    private float nextSpeed() {
        for (float speed : SPEEDS) {
            if (speed > session.speed()) return speed;
        }
        return SPEEDS[0];
    }

    private void showSpeed() {
        float speed = session.speed();
        String number = speed == Math.rint(speed)
                ? String.valueOf((int) speed) : String.valueOf(speed);
        String shown = number.replace(".", labels.optString("decimal", ".")) + "x";
        speedBtn.setText(shown);
        speedBtn.setContentDescription(labels.optString("speed", "Speed") + " " + shown);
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
        fullscreenBtn.setImageResource(drawable(on ? "ic_exit_fullscreen" : "ic_fullscreen"));
        fullscreenBtn.setContentDescription(on
                ? labels.optString("exitFullscreen", "Exit fullscreen")
                : labels.optString("fullscreen", "Fullscreen"));
        root.requestApplyInsets();
    }

    private void applyFullscreenLayout() {
        header.setVisibility(View.GONE);
        titleView.setVisibility(View.GONE);
        root.setPadding(0, 0, 0, 0);
        root.setBackgroundColor(Color.BLACK);
    }

    private void applyWindowedLayout() {
        header.setVisibility(View.VISIBLE);
        titleView.setVisibility(View.VISIBLE);
        controls.setVisibility(View.VISIBLE);
        root.setBackgroundColor(BG);
    }

    private void setImmersive(boolean on) {
        Window window = dialog.getWindow();
        if (window == null) return;
        if (!on) configureSystemBars(window);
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

    private void configureSystemBars(Window window) {
        activity.configureNonFullscreenSystemBars(window, BG, BG, false);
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
        bar.setLayoutParams(new LinearLayout.LayoutParams(0, dp(48), 1f));
        return bar;
    }

    private TextView caption() {
        TextView text = new TextView(activity);
        text.setTextColor(MUTED);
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

    private ImageButton iconButton(String icon, String description) {
        ImageButton btn = new ImageButton(activity);
        btn.setImageResource(drawable(icon));
        btn.setScaleType(ImageView.ScaleType.CENTER);
        btn.setContentDescription(description);
        btn.setBackgroundResource(ripple());
        btn.setLayoutParams(new LinearLayout.LayoutParams(dp(48), dp(48)));
        return btn;
    }

    /** The touch and focus feedback of the system for a control without a frame. */
    private int ripple() {
        TypedValue value = new TypedValue();
        activity.getTheme().resolveAttribute(
                android.R.attr.selectableItemBackgroundBorderless, value, true);
        return value.resourceId;
    }

    private int drawable(String name) {
        return activity.getResources()
                .getIdentifier(name, "drawable", activity.getPackageName());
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
