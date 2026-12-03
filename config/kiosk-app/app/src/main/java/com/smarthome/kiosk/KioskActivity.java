package com.smarthome.kiosk;

import android.app.Activity;
import android.os.Bundle;
import android.os.PowerManager;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowManager;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

public class KioskActivity extends Activity {

    // Launcher auf der DS920+ (Port 80): wählt Mistral Chat (8081) oder HA-Dashboard (8123).
    // Feste IPs, da Android 4.2 kein mDNS kann.
    private static final String DASHBOARD_URL =
            "http://192.168.1.150/kiosk.html";

    private WebView webView;
    private PowerManager.WakeLock wakeLock;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);

        PowerManager pm = (PowerManager) getSystemService(POWER_SERVICE);
        wakeLock = pm.newWakeLock(PowerManager.SCREEN_DIM_WAKE_LOCK, "kiosk");
        wakeLock.acquire();

        webView = new WebView(this);
        // Achtung: SYSTEM_UI_FLAG_FULLSCREEN deaktiviert windowSoftInputMode=adjustResize
        // (Tastatur verdeckt sonst die Eingabe) — deshalb nur Nav-Leiste verstecken.
        webView.setSystemUiVisibility(View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_LOW_PROFILE);

        WebSettings s = webView.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setDatabaseEnabled(true);
        s.setAllowFileAccess(true);
        s.setCacheMode(WebSettings.LOAD_DEFAULT);

        webView.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, String url) {
                view.loadUrl(url);
                return true;
            }
        });
        webView.setWebChromeClient(new WebChromeClient());
        // Token aus /sdcard/kiosk-token.txt an die Seite durchreichen (kein Tippen nötig)
        webView.addJavascriptInterface(new KioskBridge(), "Kiosk");

        setContentView(webView);
        webView.loadUrl(DASHBOARD_URL);
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        // Zurück-Taste im Kiosk abfangen
        if (keyCode == KeyEvent.KEYCODE_BACK) {
            if (webView.canGoBack()) {
                webView.goBack();
            }
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }

    @Override
    protected void onDestroy() {
        if (wakeLock != null && wakeLock.isHeld()) {
            wakeLock.release();
        }
        super.onDestroy();
    }

    // Liefert den Proxy-Token aus /sdcard/kiosk-token.txt an die Webseite (Kiosk.getToken())
    public class KioskBridge {
        @android.webkit.JavascriptInterface
        public String getToken() {
            try {
                java.io.BufferedReader r = new java.io.BufferedReader(
                        new java.io.FileReader("/sdcard/kiosk-token.txt"));
                String t = r.readLine();
                r.close();
                return t == null ? "" : t.trim();
            } catch (Exception e) {
                return "";
            }
        }
    }
}
