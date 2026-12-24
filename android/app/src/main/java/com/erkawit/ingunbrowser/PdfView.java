package com.erkawit.ingunbrowser;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.util.SparseArray;
import android.util.SparseBooleanArray;
import android.view.GestureDetector;
import android.view.InputDevice;
import android.view.MotionEvent;
import android.view.ScaleGestureDetector;
import android.view.View;
import android.widget.OverScroller;

/** The pages below each other. It keeps pictures of only the pages near the visible part. */
final class PdfView extends View {
    interface Source {
        /** Asks for a part of a page. The answer goes to {@link #drawn}. A sharp part has number 1. */
        void draw(int page, int number, float pageWidth, float x, float y, int width, int height);

        void moved(int page);
    }

    private static final float MOST = 6;

    private final Source source;
    private final Paint paper = new Paint();
    private final Paint smooth = new Paint(Paint.FILTER_BITMAP_FLAG);
    private final OverScroller scroller;
    private final GestureDetector gestures;
    private final ScaleGestureDetector pinch;
    private final int gap;
    private int[] sizes = new int[0];
    /** Where each page starts when a page is one unit wide, without the gaps. */
    private float[] starts = new float[1];
    private float zoom = 1;
    private float left;
    private float top;
    private int current = -1;
    /** Whole pages at the width of the view. A page that is being drawn has no picture yet. */
    private final SparseArray<Bitmap> pages = new SparseArray<>();
    private final SparseBooleanArray asked = new SparseBooleanArray();
    /** The visible part of one page in full detail while zoomed in. */
    private Bitmap sharp;
    private final RectF sharpArea = new RectF();
    private int sharpPage = -1;
    private final RectF wanted = new RectF();
    private final RectF area = new RectF();
    private int wantedPage = -1;
    private float wantedZoom;
    private final Runnable sharpen = this::sharpen;

    PdfView(Context context, Source source, int gap) {
        super(context);
        this.source = source;
        this.gap = gap;
        paper.setColor(0xffffffff);
        scroller = new OverScroller(context);
        setFocusable(true);
        gestures = new GestureDetector(context, new GestureDetector.SimpleOnGestureListener() {
            @Override
            public boolean onDown(MotionEvent e) {
                scroller.forceFinished(true);
                return true;
            }

            @Override
            public boolean onScroll(MotionEvent first, MotionEvent e, float x, float y) {
                move(left + x, top + y);
                return true;
            }

            @Override
            public boolean onFling(MotionEvent first, MotionEvent e, float x, float y) {
                scroller.fling((int) left, (int) top, (int) -x, (int) -y, 0, (int) mostLeft(), 0, (int) mostTop());
                postInvalidateOnAnimation();
                return true;
            }

            @Override
            public boolean onDoubleTap(MotionEvent e) {
                zoomTo(zoom > 1.2f ? 1 : 2.5f, e.getX(), e.getY());
                return true;
            }
        });
        pinch = new ScaleGestureDetector(context, new ScaleGestureDetector.SimpleOnScaleGestureListener() {
            @Override
            public boolean onScale(ScaleGestureDetector d) {
                zoomTo(zoom * d.getScaleFactor(), d.getFocusX(), d.getFocusY());
                return true;
            }
        });
    }

    void show(int[] pageSizes) {
        sizes = pageSizes;
        starts = new float[sizes.length / 2 + 1];
        for (int i = 0; i < count(); i++) starts[i + 1] = starts[i] + (float) sizes[i * 2 + 1] / sizes[i * 2];
        move(left, top);
    }

    int count() {
        return sizes.length / 2;
    }

    boolean shows(int page) {
        return pages.get(page) != null;
    }

    /** Forgets the pictures, for example because the view is hidden. */
    void clear() {
        pages.clear();
        asked.clear();
        sharp = null;
        sharpPage = wantedPage = -1;
    }

    void drawn(int page, int number, Bitmap bitmap) {
        if (number == 1) {
            if (page != wantedPage || bitmap == null || wantedZoom != zoom) return;
            sharp = bitmap;
            sharpArea.set(wanted);
            sharpPage = page;
        } else if (asked.get(page) && bitmap != null) {
            pages.put(page, bitmap);
        }
        invalidate();
    }

    private float pageWidth() {
        return getWidth() * zoom;
    }

    private float pageTop(int page) {
        return starts[page] * pageWidth() + (page + 1) * gap;
    }

    private float pageHeight(int page) {
        return (starts[page + 1] - starts[page]) * pageWidth();
    }

    private float mostLeft() {
        return Math.max(0, pageWidth() - getWidth());
    }

    private float mostTop() {
        return Math.max(0, starts[count()] * pageWidth() + (count() + 1) * gap - getHeight());
    }

    private void move(float x, float y) {
        left = Math.max(0, Math.min(x, mostLeft()));
        top = Math.max(0, Math.min(y, mostTop()));
        removeCallbacks(sharpen);
        if (zoom > 1) postDelayed(sharpen, 120);
        invalidate();
    }

    void goTo(int page) {
        if (count() > 0) move(left, pageTop(Math.max(0, Math.min(page, count() - 1))) - gap);
    }

    void zoomTo(float to, float x, float y) {
        to = Math.max(1, Math.min(to, MOST));
        float factor = to / zoom;
        // The gaps do not grow with the pages.
        int page = pageAt(top + y);
        float inside = count() == 0 ? 0 : top + y - pageTop(page);
        zoom = to;
        move((left + x) * factor - x, count() == 0 ? 0 : pageTop(page) + inside * factor - y);
    }

    private int pageAt(float y) {
        int page = 0;
        while (page < count() - 1 && pageTop(page + 1) <= y) page++;
        return page;
    }

    private void sharpen() {
        if (count() == 0 || zoom <= 1) return;
        int page = pageAt(top + getHeight() / 2f);
        float from = Math.max(top, pageTop(page));
        float to = Math.min(top + getHeight(), pageTop(page) + pageHeight(page));
        if (to - from < 1) return;
        wantedPage = page;
        wantedZoom = zoom;
        // In parts of the page's width, so that it stays right while the page moves.
        float width = pageWidth();
        wanted.set(left / width, (from - pageTop(page)) / width, (left + getWidth()) / width, (to - pageTop(page)) / width);
        source.draw(page, 1, width, left, from - pageTop(page), getWidth(), Math.round(to - from));
    }

    @Override
    public void computeScroll() {
        if (scroller.computeScrollOffset()) move(scroller.getCurrX(), scroller.getCurrY());
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldW, int oldH) {
        if (oldW > 0 && w != oldW && count() > 0) {
            int page = pageAt(top);
            float inside = Math.max(0, top - starts[page] * oldW * zoom - (page + 1) * gap) * w / oldW;
            clear();
            move(left * w / oldW, pageTop(page) + inside);
        } else {
            move(left, top);
        }
    }

    @Override
    protected void onDraw(Canvas canvas) {
        if (count() == 0 || getWidth() == 0) return;
        int first = pageAt(top);
        int last = pageAt(top + getHeight());
        for (int i = asked.size() - 1; i >= 0; i--) {
            int page = asked.keyAt(i);
            if (page < first - 1 || page > last + 1) {
                asked.delete(page);
                pages.remove(page);
            }
        }
        for (int page = first; page <= last; page++) {
            float y = pageTop(page) - top;
            area.set(-left, y, pageWidth() - left, y + pageHeight(page));
            canvas.drawRect(area, paper);
            Bitmap bitmap = pages.get(page);
            if (bitmap != null) canvas.drawBitmap(bitmap, null, area, smooth);
            if (page == sharpPage && sharp != null && zoom > 1) {
                float w = pageWidth();
                area.set(sharpArea.left * w - left, sharpArea.top * w + y, sharpArea.right * w - left, sharpArea.bottom * w + y);
                canvas.drawBitmap(sharp, null, area, smooth);
            }
        }
        // While the user scrolls fast, pages that are already gone are not asked for.
        if (!scroller.isFinished() && Math.abs(scroller.getCurrVelocity()) > getHeight() * 4) return;
        for (int page = first; page <= last; page++) want(page);
        if (last + 1 < count()) want(last + 1);
        int middle = pageAt(top + getHeight() / 2f);
        if (middle != current) source.moved(current = middle);
    }

    private void want(int page) {
        if (asked.get(page)) return;
        asked.put(page, true);
        // Very long pages are drawn smaller, so that one picture never takes much memory.
        float height = (starts[page + 1] - starts[page]) * getWidth();
        float shrink = Math.min(1, getHeight() * 3f / height);
        float width = getWidth() * shrink;
        source.draw(page, 0, width, 0, 0, Math.max(1, Math.round(width)), Math.max(1, Math.round(height * shrink)));
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        pinch.onTouchEvent(event);
        if (!pinch.isInProgress()) gestures.onTouchEvent(event);
        return true;
    }

    @Override
    public boolean onGenericMotionEvent(MotionEvent event) {
        if (event.getAction() != MotionEvent.ACTION_SCROLL || !event.isFromSource(InputDevice.SOURCE_CLASS_POINTER)) return super.onGenericMotionEvent(event);
        float step = android.view.ViewConfiguration.get(getContext()).getScaledVerticalScrollFactor();
        move(left + event.getAxisValue(MotionEvent.AXIS_HSCROLL) * step, top - event.getAxisValue(MotionEvent.AXIS_VSCROLL) * step);
        return true;
    }

    @Override
    public boolean onKeyDown(int key, android.view.KeyEvent event) {
        switch (key) {
            case android.view.KeyEvent.KEYCODE_PAGE_DOWN, android.view.KeyEvent.KEYCODE_SPACE -> move(left, top + getHeight() * 0.9f);
            case android.view.KeyEvent.KEYCODE_PAGE_UP -> move(left, top - getHeight() * 0.9f);
            case android.view.KeyEvent.KEYCODE_DPAD_DOWN -> move(left, top + getHeight() * 0.1f);
            case android.view.KeyEvent.KEYCODE_DPAD_UP -> move(left, top - getHeight() * 0.1f);
            default -> {
                return super.onKeyDown(key, event);
            }
        }
        return true;
    }
}
