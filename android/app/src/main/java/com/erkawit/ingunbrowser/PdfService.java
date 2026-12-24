package com.erkawit.ingunbrowser;

import android.app.Service;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.Matrix;
import android.graphics.pdf.LoadParams;
import android.graphics.pdf.PdfRenderer;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Message;
import android.os.Messenger;
import android.os.ParcelFileDescriptor;
import android.os.RemoteException;
import android.util.Log;
import java.io.IOException;

/**
 * Reads PDF files in a process of its own that has no access to the network, to files or to the rest of
 * the app, because a file from the web may try to misuse a flaw in the PDF engine.
 */
public final class PdfService extends Service {
    static final int OPEN = 1;
    static final int DRAW = 2;
    /** Answers to OPEN. */
    static final int SIZES = 3;
    static final int LOCKED = 4;
    static final int BROKEN = 5;
    /** The answer to DRAW. */
    static final int DRAWN = 6;

    private PdfRenderer document;

    @Override
    public IBinder onBind(Intent intent) {
        return new Messenger(new Handler(Looper.getMainLooper(), this::handle)).getBinder();
    }

    private boolean handle(Message message) {
        Bundle data = message.getData();
        data.setClassLoader(getClassLoader());
        Message answer = Message.obtain();
        answer.arg1 = message.arg1;
        answer.arg2 = message.arg2;
        if (message.what == OPEN) open(data, answer);
        else if (message.what == DRAW) draw(message.arg1, data, answer);
        try {
            message.replyTo.send(answer);
        } catch (RemoteException e) {
            stopSelf();
        }
        return true;
    }

    @SuppressWarnings("deprecation")
    private void open(Bundle data, Message answer) {
        answer.what = BROKEN;
        ParcelFileDescriptor file = data.getParcelable("file");
        if (file == null) return;
        String password = data.getString("password");
        try {
            document = password != null && Build.VERSION.SDK_INT >= 35
                ? new PdfRenderer(file, new LoadParams.Builder().setPassword(password).build())
                : new PdfRenderer(file);
            int[] sizes = new int[document.getPageCount() * 2];
            for (int i = 0; i < document.getPageCount(); i++) {
                try (PdfRenderer.Page page = document.openPage(i)) {
                    sizes[i * 2] = Math.max(1, page.getWidth());
                    sizes[i * 2 + 1] = Math.max(1, page.getHeight());
                }
            }
            answer.what = SIZES;
            answer.getData().putIntArray("sizes", sizes);
        } catch (SecurityException e) {
            answer.what = LOCKED;
        } catch (IOException | RuntimeException e) {
            Log.w("IngUn", "could not open the PDF", e);
        }
    }

    /** Draws the part of a page that starts at x, y once the page is as wide as "page". */
    private void draw(int index, Bundle data, Message answer) {
        answer.what = DRAWN;
        if (document == null || index < 0 || index >= document.getPageCount()) return;
        try (PdfRenderer.Page page = document.openPage(index)) {
            Bitmap bitmap = Bitmap.createBitmap(data.getInt("width"), data.getInt("height"), Bitmap.Config.ARGB_8888);
            bitmap.eraseColor(0xffffffff);
            float scale = data.getFloat("page") / page.getWidth();
            Matrix matrix = new Matrix();
            matrix.setScale(scale, scale);
            matrix.postTranslate(-data.getFloat("x"), -data.getFloat("y"));
            page.render(bitmap, null, matrix, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY);
            answer.getData().putParcelable("bitmap", bitmap);
        } catch (RuntimeException | OutOfMemoryError e) {
            Log.w("IngUn", "could not draw page " + index, e);
        }
    }
}
