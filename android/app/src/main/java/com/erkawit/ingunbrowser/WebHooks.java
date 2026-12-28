package com.erkawit.ingunbrowser;

import android.Manifest;
import android.app.AlertDialog;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.graphics.Bitmap;
import android.net.Uri;
import android.net.http.SslError;
import android.os.Message;
import android.text.InputType;
import android.view.View;
import android.webkit.GeolocationPermissions;
import android.webkit.HttpAuthHandler;
import android.webkit.PermissionRequest;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.SslErrorHandler;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.EditText;
import android.widget.LinearLayout;
import java.net.URISyntaxException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** What one tab's web view reports to the browser and asks of it. */
final class WebHooks {
    private WebHooks() {}

    static final class Client extends WebViewClient {
        private final BrowserActivity browser;
        private final Tab tab;

        Client(BrowserActivity browser, Tab tab) {
            this.browser = browser;
            this.tab = tab;
        }

        @Override
        public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
            String host = Address.host(request.getUrl().toString());
            boolean page = request.isForMainFrame();
            if (page ? browser.session.crime.stops(host) : browser.session.crime.isKnown(host)) {
                if (page) view.post(() -> browser.stopped(tab, request.getUrl().toString()));
                return Blocker.empty();
            }
            if (page) {
                tab.posted = request.getMethod().equals("GET") ? null : request.getUrl().toString();
                return null;
            }
            return browser.session.blocker.blocks(host, Address.host(tab.url)) ? Blocker.empty() : null;
        }

        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            Uri uri = request.getUrl();
            String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(java.util.Locale.ROOT);
            // Asked here too, because an address that a site sends on to is not asked about above.
            if (request.isForMainFrame() && browser.session.crime.stops(Address.host(uri.toString()))) {
                browser.stopped(tab, uri.toString());
                return true;
            }
            if (Arrays.asList("http", "https", "about", "data", "blob", "javascript").contains(scheme)) return false;
            if (request.isForMainFrame() && (request.hasGesture() || request.isRedirect())) openApp(view, uri.toString(), scheme);
            return true;
        }

        /** Pages choose these links, so they only reach activities that accept links from browsers. */
        private void openApp(WebView view, String url, String scheme) {
            Intent intent;
            try {
                intent = scheme.equals("intent") ? Intent.parseUri(url, Intent.URI_INTENT_SCHEME) : new Intent(Intent.ACTION_VIEW, Uri.parse(url));
            } catch (URISyntaxException e) {
                return;
            }
            String fallback = intent.getStringExtra("browser_fallback_url");
            intent.setAction(Intent.ACTION_VIEW);
            intent.addCategory(Intent.CATEGORY_BROWSABLE);
            intent.setComponent(null);
            intent.setSelector(null);
            intent.setClipData(null);
            intent.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            intent.replaceExtras((android.os.Bundle) null);
            new AlertDialog.Builder(browser)
                .setTitle(R.string.open_app)
                .setMessage(browser.getString(R.string.open_app_note, Address.host(tab.url)))
                .setNegativeButton(R.string.cancel, null)
                .setPositiveButton(R.string.open, (d, w) -> {
                    try {
                        browser.startActivity(intent);
                    } catch (ActivityNotFoundException | SecurityException e) {
                        if (Address.isWeb(fallback)) view.loadUrl(fallback);
                        else browser.toast(R.string.no_app);
                    }
                })
                .show();
        }

        @Override
        public void onPageStarted(WebView view, String url, Bitmap icon) {
            tab.url = url;
            tab.hasLogin = false;
            tab.forgetMedia();
            if (tab.crime != null && !browser.session.crime.stops(Address.host(url))) browser.stopped(tab, null);
            browser.started(tab);
            browser.changed(tab);
        }

        @Override
        public void doUpdateVisitedHistory(WebView view, String url, boolean reload) {
            tab.url = url;
            if (!tab.isPrivate && !reload && Address.isWeb(url) && !browser.session.crime.stops(Address.host(url))) browser.session.store.visit(url, view.getTitle());
            browser.changed(tab);
        }

        @Override
        public void onPageFinished(WebView view, String url) {
            browser.block(tab);
            browser.scan(tab);
            // Many pages build their forms only after that.
            view.postDelayed(() -> browser.scan(tab), 1500);
            browser.changed(tab);
        }

        @Override
        public void onPageCommitVisible(WebView view, String url) {
            browser.block(tab);
            browser.visible(tab);
        }

        @Override
        public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
            if (request.isForMainFrame()) browser.failed(tab);
        }

        @Override
        public void onReceivedSslError(WebView view, SslErrorHandler handler, SslError error) {
            boolean[] answered = {false};
            new AlertDialog.Builder(browser)
                .setTitle(R.string.ssl_title)
                .setMessage(browser.getString(R.string.ssl_note, Address.host(error.getUrl())))
                .setPositiveButton(R.string.go_back, null)
                .setNegativeButton(R.string.ssl_continue, (d, w) -> {
                    answered[0] = true;
                    handler.proceed();
                })
                .setOnDismissListener(d -> {
                    if (!answered[0]) handler.cancel();
                })
                .show();
        }

        @Override
        public void onReceivedHttpAuthRequest(WebView view, HttpAuthHandler handler, String host, String realm) {
            Ui ui = new Ui(browser);
            LinearLayout form = ui.column();
            form.setPadding(ui.dp(24), ui.dp(8), ui.dp(24), 0);
            EditText user = new EditText(browser);
            user.setHint(R.string.user);
            user.setSingleLine();
            EditText password = new EditText(browser);
            password.setHint(R.string.password);
            password.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
            form.addView(user);
            form.addView(password);
            new AlertDialog.Builder(browser)
                .setTitle(browser.getString(R.string.sign_in, host))
                .setView(form)
                .setPositiveButton(R.string.open, (d, w) -> handler.proceed(user.getText().toString(), password.getText().toString()))
                .setNegativeButton(R.string.cancel, (d, w) -> handler.cancel())
                .setOnCancelListener(d -> handler.cancel())
                .show();
        }

        /** Without this the whole app would close when a page runs out of memory. */
        @Override
        public boolean onRenderProcessGone(WebView view, RenderProcessGoneDetail detail) {
            tab.state = null;
            tab.destroy();
            browser.changed(tab);
            return true;
        }
    }

    static final class Chrome extends WebChromeClient {
        private final BrowserActivity browser;
        private final Tab tab;

        Chrome(BrowserActivity browser, Tab tab) {
            this.browser = browser;
            this.tab = tab;
        }

        @Override
        public void onProgressChanged(WebView view, int progress) {
            browser.changed(tab);
        }

        @Override
        public void onReceivedTitle(WebView view, String title) {
            tab.title = title;
            if (!tab.isPrivate && Address.isWeb(view.getUrl())) browser.session.store.retitle(view.getUrl(), title);
            browser.changed(tab);
        }

        @Override
        public boolean onCreateWindow(WebView view, boolean dialog, boolean userGesture, Message result) {
            if (!userGesture) return false;
            Tab child = browser.addTab("about:blank", tab.isPrivate, tab);
            browser.wake(child);
            ((WebView.WebViewTransport) result.obj).setWebView(child.view);
            result.sendToTarget();
            browser.show(child);
            return true;
        }

        @Override
        public void onCloseWindow(WebView view) {
            if (tab.opener != null) browser.close(tab);
        }

        @Override
        public boolean onShowFileChooser(WebView view, ValueCallback<Uri[]> result, FileChooserParams params) {
            Intent intent = params.createIntent();
            if (params.getMode() == FileChooserParams.MODE_OPEN_MULTIPLE) intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
            browser.chooseFiles(intent, result);
            return true;
        }

        @Override
        public void onPermissionRequest(PermissionRequest request) {
            List<String> wanted = Arrays.asList(request.getResources());
            boolean camera = wanted.contains(PermissionRequest.RESOURCE_VIDEO_CAPTURE);
            boolean microphone = wanted.contains(PermissionRequest.RESOURCE_AUDIO_CAPTURE);
            List<String> granted = new ArrayList<>();
            // Needed for protected video. Sites cannot identify the user with it across profiles.
            if (wanted.contains(PermissionRequest.RESOURCE_PROTECTED_MEDIA_ID)) granted.add(PermissionRequest.RESOURCE_PROTECTED_MEDIA_ID);
            if (!camera && !microphone) {
                if (granted.isEmpty()) request.deny();
                else request.grant(granted.toArray(new String[0]));
                return;
            }
            List<String> system = new ArrayList<>();
            if (camera) {
                granted.add(PermissionRequest.RESOURCE_VIDEO_CAPTURE);
                system.add(Manifest.permission.CAMERA);
            }
            if (microphone) {
                granted.add(PermissionRequest.RESOURCE_AUDIO_CAPTURE);
                system.add(Manifest.permission.RECORD_AUDIO);
            }
            int question = camera && microphone ? R.string.ask_both : camera ? R.string.ask_camera : R.string.ask_microphone;
            browser.ask(browser.getString(question, request.getOrigin().getHost()), system, yes -> {
                if (yes) request.grant(granted.toArray(new String[0]));
                else request.deny();
            });
        }

        @Override
        public void onGeolocationPermissionsShowPrompt(String origin, GeolocationPermissions.Callback callback) {
            List<String> system = Arrays.asList(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION);
            browser.ask(browser.getString(R.string.ask_location, Address.host(origin)), system, yes -> callback.invoke(origin, yes, false));
        }

        @Override
        public void onShowCustomView(View view, CustomViewCallback callback) {
            browser.enterFullscreen(view, callback);
        }

        @Override
        public void onHideCustomView() {
            browser.leaveFullscreen();
        }
    }
}
