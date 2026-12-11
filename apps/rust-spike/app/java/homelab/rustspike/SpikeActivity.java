package homelab.rustspike;

import android.app.Activity;
import android.graphics.Color;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.TextView;

// Minimale Shell: laedt die Rust-Bibliothek (librustspike.so, armv7) und zeigt
// deren Antwort als Vollbild-Text. Kiosk-App-Pipeline ohne Gradle (build.sh).
public class SpikeActivity extends Activity {
    static {
        System.loadLibrary("rustspike");
    }

    public native String rustSpoke();

    @Override
    public void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        TextView tv = new TextView(this);
        tv.setTextSize(22);
        tv.setPadding(48, 48, 48, 48);
        tv.setBackgroundColor(Color.rgb(15, 17, 21));
        tv.setTextColor(Color.rgb(232, 234, 237));
        tv.setGravity(Gravity.TOP);

        String s;
        try {
            s = rustSpoke();
        } catch (Throwable t) {
            s = "RUST-FEHLER: " + t;
        }
        tv.setText(s);
        setContentView(tv);
    }
}
