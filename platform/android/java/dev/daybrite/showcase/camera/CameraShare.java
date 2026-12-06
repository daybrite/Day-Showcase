package dev.daybrite.showcase.camera;

import android.app.Activity;
import android.content.ClipData;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.LabeledIntent;
import android.net.Uri;
import android.os.Bundle;
import android.util.Log;
import android.widget.Toast;

import androidx.activity.ComponentActivity;
import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.core.content.FileProvider;

import dev.daybrite.day.bridge.DayRuntime;

import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

/** Sends the camera JPEG and offers the system document picker as a local save destination. */
public final class CameraShare extends ComponentActivity {
    public static final class PhotoProvider extends FileProvider {}

    private static final String JPEG = "image/jpeg";
    private static final String SAVE_ERROR = "save_error";

    public static boolean present(String path, String saveLabel, String saveError) {
        if (!(DayRuntime.ctx instanceof Activity)) return false;
        Activity host = (Activity) DayRuntime.ctx;
        File shot = new File(path);
        if (!shot.isFile()) return false;
        Uri uri = FileProvider.getUriForFile(host, host.getPackageName() + ".camera-snapshots", shot);
        Intent send = new Intent(Intent.ACTION_SEND)
                .setType(JPEG)
                .putExtra(Intent.EXTRA_STREAM, uri)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        send.setClipData(ClipData.newUri(host.getContentResolver(), shot.getName(), uri));

        Intent save = new Intent(host, CameraShare.class).setData(uri).putExtra(SAVE_ERROR, saveError);
        LabeledIntent destination = new LabeledIntent(save, "android", saveLabel, android.R.drawable.ic_menu_save);
        Intent chooser = Intent.createChooser(send, null)
                .putExtra(Intent.EXTRA_INITIAL_INTENTS, new Intent[] {destination});
        host.startActivity(chooser);
        return true;
    }

    private final ActivityResultLauncher<String> createDocument = registerForActivityResult(
            new ActivityResultContracts.CreateDocument(JPEG), this::saveTo);

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        if (state == null) createDocument.launch(getIntent().getData().getLastPathSegment());
    }

    private void saveTo(Uri destination) {
        if (destination != null) {
            Context app = getApplicationContext();
            Uri source = getIntent().getData();
            String error = getIntent().getStringExtra(SAVE_ERROR);
            new Thread(() -> {
                ContentResolver resolver = app.getContentResolver();
                try (InputStream in = resolver.openInputStream(source);
                     OutputStream out = resolver.openOutputStream(destination, "wt")) {
                    if (in == null || out == null) throw new IOException("Document stream unavailable");
                    byte[] buffer = new byte[32 * 1024];
                    int count;
                    while ((count = in.read(buffer)) != -1) out.write(buffer, 0, count);
                } catch (IOException | SecurityException e) {
                    Log.w("CameraShare", "Saving snapshot failed", e);
                    DayRuntime.main.post(() -> Toast.makeText(app, error, Toast.LENGTH_LONG).show());
                }
            }, "camera-save").start();
        }
        finish();
    }
}
