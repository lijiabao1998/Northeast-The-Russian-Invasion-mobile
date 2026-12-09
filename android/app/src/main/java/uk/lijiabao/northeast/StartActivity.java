package uk.lijiabao.northeast;

import android.app.Activity;
import android.content.Intent;
import android.content.res.Configuration;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;

/**
 * The launcher's entry: an empty landscape screen that opens the game once the
 * phone has turned sideways.
 *
 * Opened from a home screen held upright, the game's activity would be made in
 * the middle of the turn to landscape, and Android sometimes rebuilds an activity
 * made then. Bevy runs once per process and cannot survive that: on the emulator
 * the game froze and Android called it not responding. This screen takes the
 * turn instead; it has nothing to lose if Android rebuilds it.
 */
public class StartActivity extends Activity {
    /** If the screen never reports landscape, open the game anyway after this long. */
    private static final long GIVE_UP_MS = 3000;

    private final Handler handler = new Handler(Looper.getMainLooper());
    private boolean opened;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        handler.postDelayed(this::openGame, GIVE_UP_MS);
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus && getResources().getConfiguration().orientation
                == Configuration.ORIENTATION_LANDSCAPE) {
            openGame();
        }
    }

    @Override
    protected void onDestroy() {
        handler.removeCallbacksAndMessages(null);
        super.onDestroy();
    }

    private void openGame() {
        if (opened || isFinishing()) {
            return;
        }
        opened = true;
        startActivity(new Intent(this, MainActivity.class));
        overridePendingTransition(0, 0);
        finish();
    }
}
