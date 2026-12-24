package com.erkawit.ingunbrowser;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.webkit.WebView;
import java.io.BufferedOutputStream;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;

/** Saves what a tab shows, or the whole page from top to bottom, as a picture or PDF. */
final class Capture {
    /** In CSS pixels. Endless pages have to stop somewhere. */
    private static final int TALLEST = 60_000;
    /** Moves through the page so that pictures that load late are there. Returns how long that takes. */
    private static final String SCROLL = "(()=>{const h=innerHeight,n=Math.min(Math.ceil(document.documentElement.scrollHeight/h),60);"
        + "for(let i=1;i<=n;i++)setTimeout(()=>scrollTo({top:i*h,behavior:'instant'}),i*60);"
        + "setTimeout(()=>scrollTo({top:0,behavior:'instant'}),(n+1)*60);return (n+1)*60+400})()";
    /** Bars that stay on the screen would be in every slice, so they are shown once, at the top. */
    private static final String PIN = "(()=>{const s=window.__ingunBars=[],set=(e,k,v)=>{s.push([e,k,e.style.getPropertyValue(k),e.style.getPropertyPriority(k)]);"
        + "e.style.setProperty(k,v,'important')};for(const e of document.querySelectorAll('body *')){const p=getComputedStyle(e).position;"
        + "if(p==='sticky'){set(e,'position','relative');for(const k of ['top','bottom'])set(e,k,'auto')}"
        + "else if(p==='fixed'){if(e.getBoundingClientRect().top>innerHeight/2)set(e,'visibility','hidden');else e.__ingunTop=true}}})()";
    private static final String HIDE = "for(const e of document.querySelectorAll('body *'))if(e.__ingunTop){delete e.__ingunTop;"
        + "__ingunBars.push([e,'visibility',e.style.visibility,e.style.getPropertyPriority('visibility')]);e.style.setProperty('visibility','hidden','important')}";
    private static final String RESTORE = "for(const [e,k,v,p] of (window.__ingunBars||[]).reverse())e.style.setProperty(k,v,p);delete window.__ingunBars";

    private final WebView view;
    private final Downloads.Target target;
    private final boolean pdf;
    private final Consumer<Boolean> done;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final ExecutorService writer = Executors.newSingleThreadExecutor();
    private final int width;
    private final int height;
    private final Bitmap slice;
    private final int[] pixels;
    private final int startX;
    private final int startY;
    private boolean whole;
    private TallImage image;
    private int total;
    /** How far the page can scroll, and where it is now. */
    private int farthest;
    private int at;

    private Capture(WebView view, Downloads.Target target, boolean pdf, Consumer<Boolean> done) {
        this.view = view;
        this.target = target;
        this.pdf = pdf;
        this.done = done;
        width = view.getWidth();
        height = view.getHeight();
        slice = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        pixels = new int[width * height];
        startX = view.getScrollX();
        startY = view.getScrollY();
        view.setVerticalScrollBarEnabled(false);
    }

    /** The view must be on the screen and stay there until it is done. */
    static void start(WebView view, Downloads.Target target, boolean whole, boolean pdf, Consumer<Boolean> done) {
        Capture capture = new Capture(view, target, pdf, done);
        capture.whole = whole;
        if (!whole) {
            capture.total = capture.height;
            capture.draw(0);
            return;
        }
        view.evaluateJavascript(SCROLL, time -> {
            int wait = time != null && time.matches("\\d{1,5}") ? Integer.parseInt(time) : 500;
            capture.handler.postDelayed(() -> view.evaluateJavascript(PIN, x -> capture.measure()), wait);
        });
    }

    @SuppressWarnings("deprecation")
    private void measure() {
        float scale = view.getScale();
        total = Math.max(1, Math.round(Math.min(view.getContentHeight(), TALLEST) * scale));
        farthest = Math.max(0, Math.round(view.getContentHeight() * scale) - height);
        step(0);
    }

    private void step(int y) {
        // The view may report a position beyond the end for a while, so the end is worked out here.
        at = Math.min(y, farthest);
        view.scrollTo(0, at);
        view.postVisualStateCallback(y, new WebView.VisualStateCallback() {
            @Override
            public void onComplete(long id) {
                // The callback comes before the frame is on the screen.
                view.postOnAnimation(() -> view.postOnAnimation(() -> draw(y)));
            }
        });
    }

    private void draw(int y) {
        if (view.getWidth() != width || view.getHeight() != height || !view.isAttachedToWindow()) {
            end(new IOException("the window changed"));
            return;
        }
        Canvas canvas = new Canvas(slice);
        canvas.drawColor(0xffffffff);
        canvas.translate(-view.getScrollX(), -view.getScrollY());
        view.draw(canvas);
        // The last slice cannot scroll all the way, so its beginning was already saved.
        int skip = whole ? y - at : 0;
        int count = Math.min(height - skip, total - y);
        writer.execute(() -> {
            IOException error = null;
            try {
                if (count <= 0) throw new IOException("the page became shorter");
                if (image == null) image = new TallImage(new BufferedOutputStream(target.out, 1 << 16), width, total, view.getResources().getDisplayMetrics().density, pdf);
                slice.getPixels(pixels, 0, width, 0, 0, width, height);
                image.add(pixels, skip, count);
                if (y + count >= total) image.finish();
            } catch (IOException e) {
                error = e;
            }
            IOException failure = error;
            handler.post(() -> {
                if (failure != null || y + count >= total) end(failure);
                else if (y == 0) view.evaluateJavascript(HIDE, x -> step(count));
                else step(y + count);
            });
        });
    }

    private void end(IOException error) {
        writer.shutdown();
        slice.recycle();
        view.setVerticalScrollBarEnabled(true);
        if (whole) {
            view.evaluateJavascript(RESTORE, null);
            view.scrollTo(startX, startY);
        }
        if (error != null) Log.w("IngUn", "could not capture", error);
        done.accept(target.close(error == null) && error == null);
    }
}
