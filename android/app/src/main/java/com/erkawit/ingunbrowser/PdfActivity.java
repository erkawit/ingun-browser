package com.erkawit.ingunbrowser;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.database.Cursor;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Message;
import android.os.Messenger;
import android.os.ParcelFileDescriptor;
import android.os.RemoteException;
import android.print.PageRange;
import android.print.PrintAttributes;
import android.print.PrintDocumentAdapter;
import android.print.PrintDocumentInfo;
import android.print.PrintManager;
import android.provider.OpenableColumns;
import android.text.InputType;
import android.util.Log;
import android.view.Gravity;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

/** Shows a PDF from the web or from another app. */
public final class PdfActivity extends Activity implements PdfView.Source {
    private static final String FILE = "file";
    private static final String NAME = "name";
    private static final String PRIVATE = "private";

    private final Messenger answers = new Messenger(new Handler(Looper.getMainLooper(), this::answer));
    private Ui ui;
    PdfView pages;
    private TextView position;
    private TextView notice;
    private String name = "";
    /** A copy that belongs to the app and goes when the user closes the file. */
    private File copy;
    private Uri source;
    private Messenger service;
    private boolean bound;
    private String password;
    private boolean failed;

    private final ServiceConnection connection = new ServiceConnection() {
        @Override
        public void onServiceConnected(ComponentName component, IBinder binder) {
            service = new Messenger(binder);
            load();
        }

        @Override
        public void onServiceDisconnected(ComponentName component) {
            // The engine gave up on this file. Trying again would only repeat that.
            service = null;
            disconnect();
            fail();
        }
    };

    /** Shows a file from the app's cache folder and deletes it afterwards. */
    static void show(Context context, File file, String name, boolean isPrivate) {
        context.startActivity(new Intent(context, PdfActivity.class).putExtra(FILE, file.getPath()).putExtra(NAME, name).putExtra(PRIVATE, isPrivate));
    }

    static File folder(Context context) {
        return new File(context.getCacheDir(), "pdf");
    }

    @Override
    protected void attachBaseContext(Context base) {
        Ui.applyTheme(this, base);
        super.attachBaseContext(base);
    }

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        Intent intent = getIntent();
        // Other apps reach this only through the alias, and must not name a file inside this app.
        boolean own = PdfActivity.class.getName().equals(intent.getComponent() == null ? "" : intent.getComponent().getClassName());
        if (own && intent.hasExtra(FILE)) {
            copy = new File(intent.getStringExtra(FILE));
            name = String.valueOf(intent.getStringExtra(NAME));
        } else {
            source = intent.getData();
            if (source == null || !"content".equals(source.getScheme())) {
                finish();
                return;
            }
        }
        if (own && intent.getBooleanExtra(PRIVATE, false)) getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        ui = new Ui(this);
        build();
        if (source != null) prepare();
        else connect();
    }

    private void build() {
        LinearLayout column = ui.column();
        column.setBackgroundColor(ui.color(R.color.bar));
        LinearLayout bar = ui.row();
        bar.setPadding(ui.dp(4), ui.dp(4), ui.dp(4), ui.dp(4));
        bar.addView(ui.button(R.drawable.ic_back, R.string.back, v -> finish()));
        TextView title = ui.line(name, 16, R.color.ink);
        title.setId(R.id.title);
        bar.addView(title, Ui.fill());
        position = ui.text("", 13, R.color.dim);
        position.setPadding(ui.dp(8), 0, ui.dp(8), 0);
        bar.addView(position);
        if (copy != null) bar.addView(ui.button(R.drawable.ic_save, R.string.save, v -> save()));
        bar.addView(ui.button(R.drawable.ic_print, R.string.print, v -> print()));
        column.addView(bar, Ui.wide(Ui.WRAP));
        FrameLayout body = new FrameLayout(this);
        body.setBackgroundColor(ui.color(R.color.field));
        pages = new PdfView(this, this, ui.dp(8));
        body.addView(pages, Ui.cover());
        notice = ui.text(getString(R.string.pdf_opening), 15, R.color.dim);
        notice.setGravity(Gravity.CENTER);
        notice.setPadding(ui.dp(24), 0, ui.dp(24), 0);
        body.addView(notice, Ui.cover());
        column.addView(body, Ui.rest());
        setContentView(column);
        column.setOnApplyWindowInsetsListener((v, insets) -> {
            if (Build.VERSION.SDK_INT < 30) return insets;
            Insets i = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            column.setPadding(i.left, i.top, i.right, i.bottom);
            return WindowInsets.CONSUMED;
        });
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            int light = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            getWindow().getInsetsController().setSystemBarsAppearance(ui.isDark() ? 0 : light, light);
        }
        pages.requestFocus();
    }

    // ---- The file ----

    /** Copies the other app's file, because reading a PDF needs to jump around in it. */
    private void prepare() {
        new Thread(() -> {
            File made = null;
            String found = "PDF";
            try {
                try (Cursor c = getContentResolver().query(source, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
                    if (c != null && c.moveToFirst() && c.getString(0) != null) found = c.getString(0);
                }
                made = newFile(this);
                try (InputStream in = getContentResolver().openInputStream(source); OutputStream out = new FileOutputStream(made)) {
                    if (in == null) throw new IOException("no input");
                    copy(in, out);
                }
            } catch (IOException | RuntimeException e) {
                Log.w("IngUn", "could not read the PDF", e);
                if (made != null) made.delete();
                made = null;
            }
            File file = made;
            String title = found;
            runOnUiThread(() -> {
                if (isDestroyed()) {
                    if (file != null) file.delete();
                    return;
                }
                copy = file;
                name = title;
                ((TextView) findViewById(R.id.title)).setText(name);
                if (file == null) fail();
                else connect();
            });
        }).start();
    }

    static File newFile(Context context) throws IOException {
        File folder = folder(context);
        if (!folder.isDirectory() && !folder.mkdirs()) throw new IOException("no folder");
        return File.createTempFile("page", ".pdf", folder);
    }

    static void copy(InputStream in, OutputStream out) throws IOException {
        byte[] buffer = new byte[1 << 16];
        for (int n; (n = in.read(buffer)) > 0; ) out.write(buffer, 0, n);
    }

    private void connect() {
        if (!bound) bound = bindService(new Intent(this, PdfService.class), connection, BIND_AUTO_CREATE);
        if (!bound) fail();
    }

    private void disconnect() {
        if (bound) unbindService(connection);
        bound = false;
        service = null;
    }

    private void load() {
        try (ParcelFileDescriptor file = ParcelFileDescriptor.open(copy, ParcelFileDescriptor.MODE_READ_ONLY)) {
            Bundle data = new Bundle();
            data.putParcelable("file", file);
            data.putString("password", password);
            send(PdfService.OPEN, 0, 0, data);
        } catch (IOException e) {
            fail();
        }
    }

    private void send(int what, int first, int second, Bundle data) {
        if (service == null) return;
        Message message = Message.obtain(null, what, first, second);
        message.setData(data);
        message.replyTo = answers;
        try {
            service.send(message);
        } catch (RemoteException e) {
            Log.w("IngUn", "the PDF engine is gone", e);
        }
    }

    @SuppressWarnings("deprecation")
    private boolean answer(Message message) {
        if (isDestroyed() || service == null) return true;
        switch (message.what) {
            case PdfService.SIZES -> {
                int[] sizes = message.getData().getIntArray("sizes");
                if (sizes == null || sizes.length == 0) {
                    fail();
                } else {
                    notice.setVisibility(android.view.View.GONE);
                    if (pages.count() == 0) pages.show(sizes);
                    else pages.invalidate();
                }
            }
            case PdfService.DRAWN -> pages.drawn(message.arg1, message.arg2, message.getData().getParcelable("bitmap"));
            case PdfService.LOCKED -> {
                if (Build.VERSION.SDK_INT >= 35) askPassword();
                else fail();
            }
            default -> fail();
        }
        return true;
    }

    private void askPassword() {
        EditText field = new EditText(this);
        field.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        field.setHint(R.string.password);
        FrameLayout frame = new FrameLayout(this);
        frame.setPadding(ui.dp(20), ui.dp(8), ui.dp(20), 0);
        frame.addView(field);
        new AlertDialog.Builder(this)
            .setTitle(password == null ? R.string.pdf_locked : R.string.pdf_wrong)
            .setView(frame)
            .setPositiveButton(R.string.open, (d, w) -> {
                password = field.getText().toString();
                load();
            })
            .setNegativeButton(R.string.cancel, (d, w) -> finish())
            .setOnCancelListener(d -> finish())
            .show();
    }

    private void fail() {
        failed = true;
        notice.setText(R.string.pdf_broken);
        notice.setVisibility(android.view.View.VISIBLE);
    }

    // ---- What the view asks for ----

    @Override
    public void draw(int page, int number, float pageWidth, float x, float y, int width, int height) {
        Bundle data = new Bundle();
        data.putFloat("page", pageWidth);
        data.putFloat("x", x);
        data.putFloat("y", y);
        data.putInt("width", width);
        data.putInt("height", height);
        send(PdfService.DRAW, page, number, data);
    }

    @Override
    public void moved(int page) {
        position.setText(getString(R.string.pdf_page, page + 1, pages.count()));
    }

    // ---- Buttons ----

    private void save() {
        new Thread(() -> {
            boolean saved = false;
            try {
                Downloads.Target target = Downloads.create(this, name, "application/pdf");
                try (InputStream in = new FileInputStream(copy)) {
                    copy(in, target.out);
                    saved = true;
                } finally {
                    saved = target.close(saved);
                }
            } catch (IOException e) {
                Log.w("IngUn", "could not save", e);
            }
            String text = saved ? getString(R.string.saved, name) : getString(R.string.download_failed);
            runOnUiThread(() -> Toast.makeText(this, text, Toast.LENGTH_SHORT).show());
        }).start();
    }

    private void print() {
        if (copy == null || pages.count() == 0) return;
        File file = copy;
        getSystemService(PrintManager.class).print(name, new PrintDocumentAdapter() {
            @Override
            public void onLayout(PrintAttributes old, PrintAttributes now, CancellationSignal cancel, LayoutResultCallback done, Bundle extras) {
                PrintDocumentInfo info = new PrintDocumentInfo.Builder(name).setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT).setPageCount(pages.count()).build();
                done.onLayoutFinished(info, !now.equals(old));
            }

            @Override
            public void onWrite(PageRange[] range, ParcelFileDescriptor target, CancellationSignal cancel, WriteResultCallback done) {
                new Thread(() -> {
                    try (InputStream in = new FileInputStream(file); OutputStream out = new FileOutputStream(target.getFileDescriptor())) {
                        copy(in, out);
                        done.onWriteFinished(new PageRange[] {PageRange.ALL_PAGES});
                    } catch (IOException e) {
                        done.onWriteFailed(e.getMessage());
                    }
                }).start();
            }
        }, new PrintAttributes.Builder().build());
    }

    // ---- Life cycle ----

    @Override
    protected void onStart() {
        super.onStart();
        if (copy != null && !bound && !failed) connect();
    }

    /** While nobody looks at the file, it takes no memory. */
    @Override
    protected void onStop() {
        super.onStop();
        if (pages != null) pages.clear();
        disconnect();
    }

    @Override
    protected void onDestroy() {
        if (isFinishing() && copy != null) copy.delete();
        super.onDestroy();
    }
}
