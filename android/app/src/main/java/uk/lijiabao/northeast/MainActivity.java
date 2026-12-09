package uk.lijiabao.northeast;

import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;

import com.google.androidgamesdk.GameActivity;

/** Starts the Rust game (libnortheast_android.so) full screen; the game itself is all in Rust. */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("northeast_android");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        // The days can pass while nobody touches the screen; keep it on.
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        hideSystemUi();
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
