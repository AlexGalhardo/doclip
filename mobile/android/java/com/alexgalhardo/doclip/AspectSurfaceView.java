package com.alexgalhardo.doclip;

import android.content.Context;
import android.view.SurfaceHolder;
import android.view.SurfaceView;

/** Video surface that letterboxes to the media's aspect ratio and follows the playback session. */
final class AspectSurfaceView extends SurfaceView implements SurfaceHolder.Callback {
    private final PlayerSession session;
    private int videoWidth;
    private int videoHeight;

    AspectSurfaceView(Context context, PlayerSession session) {
        super(context);
        this.session = session;
        getHolder().addCallback(this);
    }

    void setVideoSize(int width, int height) {
        videoWidth = width;
        videoHeight = height;
        requestLayout();
    }

    @Override
    protected void onMeasure(int widthSpec, int heightSpec) {
        int width = MeasureSpec.getSize(widthSpec);
        int height = MeasureSpec.getSize(heightSpec);
        if (videoWidth > 0 && videoHeight > 0) {
            if ((long) videoWidth * height > (long) width * videoHeight) {
                height = (int) ((long) width * videoHeight / videoWidth);
            } else {
                width = (int) ((long) height * videoWidth / videoHeight);
            }
        }
        setMeasuredDimension(width, height);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        session.attach(holder);
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        session.detach(holder);
    }
}
