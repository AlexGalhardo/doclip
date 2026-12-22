package com.alexgalhardo.doclip;

import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Build;
import android.util.Log;

import org.json.JSONException;
import org.json.JSONObject;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;

/**
 * Saves uncaught Java exceptions as the pending report of {@code shared/telemetry.rs}, which
 * sanitizes and sends it on the next start.
 */
final class CrashReport {
    private static final String FILE_NAME = "telemetry_pending_crash.json";
    private static boolean installed;

    private CrashReport() {}

    static synchronized void install(Context context) {
        if (installed) return;
        installed = true;
        Thread.UncaughtExceptionHandler previous = Thread.getDefaultUncaughtExceptionHandler();
        Thread.setDefaultUncaughtExceptionHandler((thread, error) -> {
            write(context, thread, error);
            if (previous != null) previous.uncaughtException(thread, error);
        });
    }

    private static void write(Context context, Thread thread, Throwable error) {
        try {
            JSONObject details = new JSONObject();
            details.put("thread", thread.getName());
            details.put("device", Build.MODEL);

            JSONObject report = new JSONObject();
            report.put("target", "android");
            report.put("area", "panic");
            report.put("message", Log.getStackTraceString(error));
            report.put("context", details);
            report.put("app_version", context.getPackageManager()
                    .getPackageInfo(context.getPackageName(), 0).versionName);
            report.put("os", "android " + Build.VERSION.RELEASE);

            try (OutputStream out = new FileOutputStream(new File(context.getFilesDir(), FILE_NAME))) {
                out.write(report.toString().getBytes(StandardCharsets.UTF_8));
            }
        } catch (JSONException | IOException | PackageManager.NameNotFoundException
                 | RuntimeException ignored) {
            // The process is dying; a second exception would only hide the first one.
        }
    }
}
