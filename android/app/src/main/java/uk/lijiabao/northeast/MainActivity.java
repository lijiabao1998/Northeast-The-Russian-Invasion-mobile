package uk.lijiabao.northeast;

import android.content.Context;
import android.net.wifi.WifiManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowManager;

import androidx.activity.OnBackPressedCallback;

import com.google.androidgamesdk.GameActivity;

/** Starts the Rust game (libnortheast_android.so) full screen; the game itself is all in Rust. */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("northeast_android");
    }

    /** Lets the rooms' broadcasts through the Wi-Fi chip while the game is in front (联机). */
    private WifiManager.MulticastLock beacons;

    @Override
    protected void onResume() {
        super.onResume();
        try {
            if (beacons == null) {
                WifiManager wifi = (WifiManager) getApplicationContext().getSystemService(Context.WIFI_SERVICE);
                if (wifi != null) {
                    beacons = wifi.createMulticastLock("northeast-coop");
                    beacons.setReferenceCounted(false);
                }
            }
            if (beacons != null) {
                beacons.acquire();
            }
        } catch (RuntimeException e) {
            android.util.Log.w("northeast", "NECOOP no multicast lock: " + e);
        }
    }

    @Override
    protected void onPause() {
        if (beacons != null && beacons.isHeld()) {
            beacons.release();
        }
        super.onPause();
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        // The days can pass while nobody touches the screen; keep it on.
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        hideSystemUi();
        // Where Back is not sent as a key (newer Androids with predictive back),
        // it comes here instead; either way the game gets Escape.
        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                sendEscape("callback");
            }
        });
    }

    private final Handler handler = new Handler(Looper.getMainLooper());

    /**
     * Back (the button or the edge swipe) would close the game. Send the game
     * Escape instead, which opens and closes the pause menu as it does on a
     * desktop; the pause menu has the way out.
     */
    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        if (event.getKeyCode() == KeyEvent.KEYCODE_BACK) {
            if (event.getAction() == KeyEvent.ACTION_UP && !event.isCanceled()) {
                sendEscape("key");
            }
            return true;
        }
        return super.dispatchKeyEvent(event);
    }

    private void sendEscape(String how) {
        android.util.Log.i("northeast", "NEBACK as=escape via=" + how);
        long now = SystemClock.uptimeMillis();
        passKey(new KeyEvent(now, now, KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ESCAPE, 0));
        // Let go a little later, so the press and the release land in different frames.
        handler.postDelayed(() -> {
            long later = SystemClock.uptimeMillis();
            passKey(new KeyEvent(now, later, KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ESCAPE, 0));
        }, 120);
    }

    private void passKey(KeyEvent event) {
        super.dispatchKeyEvent(event);
    }

    /**
     * Bevy runs once per process. GameActivity's onDestroy waits for the game's
     * thread to end, and it never does, so Android would find the app not
     * responding and the game would never draw again. End the process instead:
     * Android then starts the game afresh or goes back to the home screen.
     */
    @Override
    protected void onDestroy() {
        android.util.Log.w("northeast", "activity destroyed (finishing=" + isFinishing()
                + ", rebuilding=" + isChangingConfigurations() + "); ending the process");
        android.os.Process.killProcess(android.os.Process.myPid());
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemUi();
        }
    }

    // Same flags as DefendTaipei-Android: the bars come back with a swipe and hide again.
    @SuppressWarnings("deprecation")
    private void hideSystemUi() {
        View decor = getWindow().getDecorView();
        decor.setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_FULLSCREEN);
    }
}
