package com.alexgalhardo.doclip;

import android.content.Context;
import android.graphics.Color;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.media.MediaPlayer;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.view.SurfaceHolder;

import org.json.JSONObject;

import java.io.IOException;

/**
 * The single playback session. One {@link MediaPlayer} is shared by the full player
 * ({@link PlayerDialog}), the floating video window ({@link MiniVideoWindow}) and the audio bar
 * drawn by Slint, so moving between them never restarts the media. UI thread only.
 */
final class PlayerSession {
    // Mirrors the `player-mode` property in `ui/app.slint`.
    private static final int MODE_IDLE = 0;
    private static final int MODE_AUDIO_BAR = 1;
    private static final int MODE_VIDEO_WINDOW = 2;
    private static final int MODE_FULL = 3;

    private static final long FULL_TICK_MS = 250;
    private static final long BAR_TICK_MS = 500;

    private final DoClipActivity activity;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final AudioManager audioManager;
    private final AudioAttributes audioAttributes = new AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA)
            .setContentType(AudioAttributes.CONTENT_TYPE_MOVIE)
            .build();

    private MediaPlayer player;
    private AudioFocusRequest focusRequest;
    private SurfaceHolder display;
    private PlayerDialog full;
    private MiniVideoWindow mini;
    private JSONObject labels = new JSONObject();
    private String source = "";
    private String title = "";
    private boolean prepared;
    private boolean playing;
    private boolean completed;
    private boolean muted;
    private boolean suppressed;
    private boolean pauseWhenHidden;
    private boolean primingFrame;
    private boolean repeat;
    private int volumePct = 100;
    private float speed = 1.0f;

    private final Runnable finishPrime = () -> {
        if (!primingFrame) return;
        primingFrame = false;
        if (player != null && prepared && !playing) {
            player.pause();
        }
        applyVolume();
        applyRepeat();
    };

    private final Runnable tick = new Runnable() {
        @Override
        public void run() {
            if (!playing) return;
            if (full != null) {
                full.onPosition(position());
                handler.postDelayed(this, FULL_TICK_MS);
            } else if (mode() == MODE_AUDIO_BAR) {
                publish();
                handler.postDelayed(this, BAR_TICK_MS);
            }
        }
    };

    PlayerSession(DoClipActivity activity) {
        this.activity = activity;
        this.audioManager = (AudioManager) activity.getSystemService(Context.AUDIO_SERVICE);
    }

    /** Opens the full player, keeping the position when the same media is already loaded. */
    void play(String pathOrUrl, String mediaTitle, JSONObject options) {
        labels = options;
        if (player == null || !prepared || !source.equals(pathOrUrl)) {
            release();
            volumePct = clampPct(options.optInt("volume", 100));
            repeat = options.optBoolean("repeat");
            title = mediaTitle == null || mediaTitle.isEmpty() ? "DoClip" : mediaTitle;
            if (!load(pathOrUrl)) return;
        }
        openFull(options.optBoolean("startFullscreen", false));
    }

    private boolean load(String pathOrUrl) {
        source = pathOrUrl;
        MediaPlayer next = new MediaPlayer();
        player = next;
        try {
            next.setAudioAttributes(audioAttributes);
            if (pathOrUrl.startsWith("http://") || pathOrUrl.startsWith("https://")) {
                next.setDataSource(activity, Uri.parse(pathOrUrl));
            } else {
                next.setDataSource(pathOrUrl);
            }
            next.setOnPreparedListener(mp -> onPrepared());
            next.setOnCompletionListener(mp -> onCompletion());
            next.setOnVideoSizeChangedListener((mp, width, height) -> onVideoSize(width, height));
            next.setOnErrorListener((mp, what, extra) -> {
                fail("MediaPlayer error what=" + what + " extra=" + extra);
                return true;
            });
            next.prepareAsync();
            return true;
        } catch (IOException | IllegalArgumentException | IllegalStateException
                 | SecurityException ex) {
            // The message would carry the file path, so only the exception type goes along.
            fail(ex.getClass().getName());
            return false;
        }
    }

    private void fail(String detail) {
        stop();
        activity.reportPlayerError(
                "Unable to play this file in native player.", "@mobile.err_playback", detail);
    }

    private void onPrepared() {
        prepared = true;
        applyVolume();
        applyRepeat();
        if (display != null && isVideo()) player.setScreenOnWhilePlaying(true);
        if (full != null) full.onPrepared();
        start();
        applySpeed();
    }

    private void onCompletion() {
        if (primingFrame) {
            cancelPriming(false);
            return;
        }
        playing = false;
        completed = true;
        handler.removeCallbacks(tick);
        notifyState();
    }

    private void onVideoSize(int width, int height) {
        if (full != null) full.onVideoSize(width, height);
        if (mini != null) mini.onVideoSize(width, height);
    }

    void openFull(boolean startFullscreen) {
        if (player == null || activity.isFinishing() || activity.isDestroyed()) return;
        dismissMini();
        if (full == null) {
            full = new PlayerDialog(activity, this, labels);
            full.show(title);
        }
        if (startFullscreen) full.requestFullscreen();
        restartTick();
        publish();
    }

    /** Leaving the full player keeps loaded media going in the mini player. */
    void onFullClosed(PlayerDialog dialog) {
        if (full != dialog) return;
        full = null;
        activity.reportPlayerVolume(volumePct);
        if (!prepared || completed) {
            release();
            return;
        }
        if (pauseWhenHidden && isVideo()) pause();
        showMiniWindow();
        restartTick();
        publish();
    }

    private void showMiniWindow() {
        if (mini != null || suppressed || full != null || !isVideo()) return;
        if (activity.isFinishing() || activity.isDestroyed()) return;
        mini = new MiniVideoWindow(activity, this, labels);
        mini.show(player.getVideoWidth(), player.getVideoHeight());
    }

    private void dismissMini() {
        if (mini == null) return;
        MiniVideoWindow closing = mini;
        mini = null;
        closing.dismiss();
    }

    /**
     * The floating window sits above everything Slint draws, so it steps aside while a sheet is
     * open. On the screens where it would cover a button it also stops the video.
     */
    void setSuppressed(boolean on, boolean stopVideo) {
        suppressed = on;
        pauseWhenHidden = stopVideo;
        if (on) {
            dismissMini();
            if (stopVideo && isVideo()) pause();
        } else if (player != null && prepared) {
            showMiniWindow();
        }
    }

    void toggle() {
        if (!prepared) return;
        if (playing) {
            pause();
        } else {
            if (completed) seekTo(0);
            start();
        }
    }

    private void start() {
        if (!prepared) return;
        cancelPriming(false);
        requestFocus();
        applyVolume();
        player.start();
        playing = true;
        completed = false;
        restartTick();
        notifyState();
    }

    void pause() {
        if (primingFrame) {
            cancelPriming(true);
            return;
        }
        if (!prepared || !playing) return;
        player.pause();
        playing = false;
        handler.removeCallbacks(tick);
        notifyState();
    }

    void seekTo(int positionMs) {
        if (!prepared) return;
        // The default seek snaps to the previous keyframe, which can be seconds away.
        player.seekTo(positionMs, MediaPlayer.SEEK_CLOSEST);
        completed = false;
    }

    void seekToFraction(float fraction) {
        if (!prepared) return;
        seekTo(Math.round(Math.max(0f, Math.min(1f, fraction)) * duration()));
        publish();
    }

    void attach(SurfaceHolder holder) {
        display = holder;
        if (player == null) return;
        player.setDisplay(holder);
        if (!prepared) return;
        if (isVideo()) {
            player.setScreenOnWhilePlaying(true);
            // NuPlayer shuts down the video decoder when detached from a surface; while paused a
            // bare seekTo does not render a frame onto the new surface, leaving it black.
            if (!playing) primePausedFrame();
        }
    }

    private void primePausedFrame() {
        if (player == null || !prepared || playing || !isVideo()) return;
        cancelPriming(false);
        primingFrame = true;
        int targetMs = position();
        int durationMs = duration();
        int startMs = (durationMs > 200 && targetMs >= durationMs - 200)
                ? durationMs - 200 : targetMs;
        player.setVolume(0f, 0f);
        // A looping player would wrap past the end and leave the first frame on the surface.
        player.setLooping(false);
        player.setOnSeekCompleteListener(mp -> {
            mp.setOnSeekCompleteListener(null);
            if (!primingFrame || mp != player) return;
            handler.removeCallbacks(finishPrime);
            handler.postDelayed(finishPrime, 60);
        });
        player.start();
        player.seekTo(startMs, MediaPlayer.SEEK_CLOSEST);
        handler.postDelayed(finishPrime, 250);
    }

    private void cancelPriming(boolean pausePlayer) {
        handler.removeCallbacks(finishPrime);
        if (!primingFrame) return;
        primingFrame = false;
        if (player != null) {
            player.setOnSeekCompleteListener(null);
            if (pausePlayer && prepared && !playing) {
                player.pause();
            }
            applyVolume();
            applyRepeat();
        }
    }

    void detach(SurfaceHolder holder) {
        // A newer surface may already be attached by the time an old one is destroyed.
        if (display != holder) return;
        cancelPriming(true);
        display = null;
        if (player != null) player.setDisplay(null);
    }

    /** Closes every player surface and releases the media. */
    void stop() {
        if (player == null) return;
        if (full != null) activity.reportPlayerVolume(volumePct);
        release();
    }

    void release() {
        handler.removeCallbacks(tick);
        cancelPriming(false);
        dismissMini();
        if (full != null) {
            PlayerDialog closing = full;
            full = null;
            closing.dismiss();
        }
        if (player != null) {
            MediaPlayer releasing = player;
            player = null;
            releasing.release();
        }
        if (focusRequest != null) {
            audioManager.abandonAudioFocusRequest(focusRequest);
            focusRequest = null;
        }
        display = null;
        source = "";
        prepared = false;
        playing = false;
        completed = false;
        muted = false;
        speed = 1.0f;
        publish();
    }

    private void requestFocus() {
        if (focusRequest != null) return;
        focusRequest = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(audioAttributes)
                .setOnAudioFocusChangeListener(change -> {
                    if (change == AudioManager.AUDIOFOCUS_LOSS
                            || change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) {
                        pause();
                    }
                    // A permanent loss drops the request, so the next start asks again.
                    if (change == AudioManager.AUDIOFOCUS_LOSS) focusRequest = null;
                }, handler)
                .build();
        audioManager.requestAudioFocus(focusRequest);
    }

    private void restartTick() {
        handler.removeCallbacks(tick);
        handler.post(tick);
    }

    private void notifyState() {
        if (full != null) full.onPlaying(playing, completed);
        if (mini != null) mini.onPlaying(playing);
        publish();
    }

    private int mode() {
        if (player == null) return MODE_IDLE;
        if (full != null) return MODE_FULL;
        return isVideo() ? MODE_VIDEO_WINDOW : MODE_AUDIO_BAR;
    }

    private void publish() {
        activity.reportPlayerState(mode(), title, playing, position(), duration());
    }

    boolean isPrepared() {
        return prepared;
    }

    boolean isPlaying() {
        return playing;
    }

    boolean isCompleted() {
        return completed;
    }

    boolean isVideo() {
        return prepared && player.getVideoWidth() > 0;
    }

    int videoWidth() {
        return prepared ? player.getVideoWidth() : 0;
    }

    int videoHeight() {
        return prepared ? player.getVideoHeight() : 0;
    }

    int position() {
        if (!prepared) return 0;
        return completed ? duration() : player.getCurrentPosition();
    }

    int duration() {
        return prepared ? Math.max(0, player.getDuration()) : 0;
    }

    float speed() {
        return speed;
    }

    void setSpeed(float value) {
        speed = value;
        applySpeed();
    }

    private void applySpeed() {
        if (!prepared) return;
        try {
            player.setPlaybackParams(player.getPlaybackParams().setSpeed(speed));
            // Setting a non-zero speed resumes a paused MediaPlayer.
            if (!playing) player.pause();
        } catch (RuntimeException ex) {
            activity.reportPlayerError("Unable to change speed.", "@mobile.err_speed", ex.toString());
        }
    }

    boolean isRepeat() {
        return repeat;
    }

    /** A button of a player: the choice also goes to the app, which saves it for every player. */
    void toggleRepeat() {
        repeat = !repeat;
        if (!primingFrame) applyRepeat();
        if (full != null) full.showRepeat();
        if (mini != null) mini.showRepeat();
        activity.reportPlayerRepeat(repeat);
    }

    private void applyRepeat() {
        if (player != null && prepared) player.setLooping(repeat);
    }

    int shownVolume() {
        return muted ? 0 : volumePct;
    }

    void setVolume(int pct) {
        volumePct = clampPct(pct);
        muted = false;
        applyVolume();
    }

    void saveVolume() {
        activity.reportPlayerVolume(volumePct);
    }

    void toggleMute() {
        if (volumePct == 0) {
            // Unmuting a slider dragged to zero would otherwise stay silent.
            volumePct = clampPct(labels.optInt("defaultVolume", 100));
            muted = false;
            saveVolume();
        } else {
            muted = !muted;
        }
        applyVolume();
    }

    private void applyVolume() {
        if (player == null) return;
        float level = shownVolume() / 100f;
        player.setVolume(level, level);
    }

    static int accent(JSONObject labels) {
        return Color.parseColor(labels.optString("accent", "#1db954"));
    }

    static int onAccent(JSONObject labels) {
        return Color.parseColor(labels.optString("onAccent", "#000000"));
    }

    private static int clampPct(int pct) {
        return Math.max(0, Math.min(100, pct));
    }
}
