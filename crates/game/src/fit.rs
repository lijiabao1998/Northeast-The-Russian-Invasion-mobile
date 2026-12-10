//! How big the words and buttons are on a phone (界面大小), and keeping the menus
//! on the screen whatever size it is.
//!
//! The HUD, the buttons and the menus are laid out in logical pixels. On a phone
//! the game decides how many of the screen's pixels one logical pixel takes, so
//! the screen comes to a given number of logical pixels tall: the fewer, the
//! bigger everything is. There are four sizes; 自动 picks one from the phone's
//! height in dp (Android's density-independent pixel, about 1/160 inch), so a
//! phone gets bigger buttons than a tablet, which has room to spare. The choice is
//! kept in `saves/settings.txt`.
//!
//! The touch layout fits down to 860×480 logical pixels. A menu taller or wider
//! than the screen is shrunk until it fits (`FitToScreen`).
//!
//! On a desktop with NORTHEAST_TOUCH=1 the same happens, with the desktop's own
//! scale as the density. To see a phone on a desktop, NORTHEAST_WINDOW=WxH sets
//! the window (in the desktop's logical pixels), NORTHEAST_DENSITY the phone's
//! density, and NORTHEAST_UI_SIZE one of auto, small, medium, large, huge.

use bevy::{prelude::*, window::PrimaryWindow};

/// How big the phone's words and buttons are.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UiSize {
    #[default]
    Auto,
    Small,
    Medium,
    Large,
    Huge,
}

/// The sizes, smallest first: the word kept in the file, the name on the menu,
/// and how many logical pixels tall the screen comes to.
const SIZES: [(UiSize, &str, &str, f32); 4] = [
    (UiSize::Small, "small", "小", 720.0),
    (UiSize::Medium, "medium", "中", 620.0),
    (UiSize::Large, "large", "大", 540.0),
    (UiSize::Huge, "huge", "特大", 480.0),
];

/// The narrowest screen the touch layout fits, in logical pixels: the stick, the
/// buttons and the HUD's top line side by side.
pub const MIN_WIDE: f32 = 860.0;

/// 自动 aims at this many logical pixels per dp of the screen's height, which
/// makes the big buttons (58 logical pixels) about 40 dp: near Android's own 48 dp
/// on a phone, and bigger on a tablet, which is held further away.
const AUTO_PER_DP: f32 = 1.45;

impl UiSize {
    /// The size picked for a screen `dp_tall` dp tall: the one nearest
    /// `AUTO_PER_DP` logical pixels a dp.
    pub fn auto_for(dp_tall: f32) -> UiSize {
        let want = dp_tall * AUTO_PER_DP;
        SIZES.iter().min_by(|a, b| (a.3 - want).abs().total_cmp(&(b.3 - want).abs())).map(|s| s.0).unwrap_or(UiSize::Medium)
    }

    /// This size, with 自动 decided for a screen `dp_tall` dp tall.
    pub fn resolved(self, dp_tall: f32) -> UiSize {
        if self == UiSize::Auto {
            UiSize::auto_for(dp_tall)
        } else {
            self
        }
    }

    fn row(self) -> Option<&'static (UiSize, &'static str, &'static str, f32)> {
        SIZES.iter().find(|s| s.0 == self)
    }

    /// Logical pixels tall (自动 decided for `dp_tall`).
    pub fn tall(self, dp_tall: f32) -> f32 {
        self.resolved(dp_tall).row().map_or(620.0, |s| s.3)
    }

    /// The next size on the menu: 自动, 小, 中, 大, 特大, and round again.
    pub fn next(self) -> UiSize {
        match self {
            UiSize::Auto => UiSize::Small,
            UiSize::Small => UiSize::Medium,
            UiSize::Medium => UiSize::Large,
            UiSize::Large => UiSize::Huge,
            UiSize::Huge => UiSize::Auto,
        }
    }

    pub fn word(self) -> &'static str {
        self.row().map_or("auto", |s| s.1)
    }

    pub fn from_word(word: &str) -> Option<UiSize> {
        if word.trim() == "auto" {
            return Some(UiSize::Auto);
        }
        SIZES.iter().find(|s| s.1 == word.trim()).map(|s| s.0)
    }

    /// What the menu says: 界面大小：中, or 界面大小：自动（中）.
    pub fn label(self, dp_tall: f32) -> String {
        let name = |s: UiSize| s.row().map_or("中", |r| r.2);
        if self == UiSize::Auto {
            format!("界面大小：自动（{}）", name(self.resolved(dp_tall)))
        } else {
            format!("界面大小：{}", name(self))
        }
    }

    /// Screen pixels to a logical pixel, for a screen `w`×`h` pixels at `density`
    /// pixels a dp: as tall as this size says, and at least `MIN_WIDE` wide.
    pub fn scale(self, w: f32, h: f32, density: f32) -> f32 {
        let dp_tall = h / density.max(0.1);
        (h / self.tall(dp_tall)).min(w / MIN_WIDE)
    }
}

/// The screen's density (pixels a dp) as the game last saw it, and its height in
/// dp; the menu's 界面大小 button shows what 自动 comes to.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Screen {
    pub density: f32,
    pub dp_tall: f32,
}

impl Default for Screen {
    fn default() -> Self {
        Screen { density: 1.0, dp_tall: 400.0 }
    }
}

fn settings_path() -> std::path::PathBuf {
    sim::save::dir().join("settings.txt")
}

/// The size kept in `saves/settings.txt` (NORTHEAST_UI_SIZE first), or 自动.
pub fn load() -> UiSize {
    if let Some(s) = std::env::var("NORTHEAST_UI_SIZE").ok().and_then(|w| UiSize::from_word(&w)) {
        return s;
    }
    let text = std::fs::read_to_string(settings_path()).unwrap_or_default();
    text.lines()
        .filter_map(|l| l.strip_prefix("ui_size="))
        .find_map(UiSize::from_word)
        .unwrap_or_default()
}

/// Keep the size for next time.
pub fn store(size: UiSize) {
    let path = settings_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&path, format!("ui_size={}\n", size.word())) {
        warn!("settings: {e}");
    }
}

pub fn install(app: &mut App) {
    app.insert_resource(load())
        .init_resource::<Screen>()
        .add_systems(PreUpdate, (fit_screen, fit_tall).chain())
        .add_systems(PostUpdate, fit_panels.after(bevy::ui::UiSystems::Layout));
}

/// The window's density: the phone's (from Android) or the desktop's scale, or
/// NORTHEAST_DENSITY.
fn density(window: &Window) -> f32 {
    std::env::var("NORTHEAST_DENSITY")
        .ok()
        .and_then(|d| d.trim().parse::<f32>().ok())
        .filter(|d| *d > 0.1)
        .unwrap_or_else(|| window.resolution.base_scale_factor())
}

/// Set the window's scale from the size picked, and log it as
/// `NESCALE physical=2400x1080 density=2.625 size=auto:medium scale=1.742 logical=1378x620`.
fn fit_screen(mut window: Single<&mut Window, With<PrimaryWindow>>, size: Res<UiSize>, mut screen: ResMut<Screen>) {
    let (w, h) = (window.physical_width() as f32, window.physical_height() as f32);
    if w < 1.0 || h < 1.0 {
        return;
    }
    let d = density(&window);
    let dp_tall = h / d;
    if (screen.density - d).abs() > 0.001 || (screen.dp_tall - dp_tall).abs() > 0.5 {
        *screen = Screen { density: d, dp_tall };
    }
    let want = size.scale(w, h, d);
    if window.resolution.scale_factor_override().is_none_or(|f| (f - want).abs() > 0.001) {
        info!(
            "NESCALE physical={w:.0}x{h:.0} density={d:.3} size={}:{} scale={want:.3} logical={:.0}x{:.0}",
            size.word(),
            size.resolved(dp_tall).word(),
            w / want,
            h / want
        );
        window.resolution.set_scale_factor_override(Some(want));
    }
}

/// A menu card or panel that must stay on the screen: when it is taller or wider
/// than the screen (less a margin), it is shrunk to fit, from its middle.
#[derive(Component)]
pub struct FitToScreen;

const FIT_MARGIN: f32 = 12.0;

/// A menu card that is never taller than the screen: the part of it marked
/// `ScrollBody` scrolls instead (a finger drags it, see touch.rs), so the words
/// keep the size 界面大小 gave them.
#[derive(Component)]
pub struct FitTall;

/// The part of a `FitTall` card that scrolls when the card is cut short.
#[derive(Component)]
pub struct ScrollBody;

fn fit_tall(window: Single<&Window, With<PrimaryWindow>>, mut cards: Query<&mut Node, With<FitTall>>) {
    let want = Val::Px((window.height() - 2.0 * FIT_MARGIN).max(120.0).round());
    for mut node in &mut cards {
        if node.max_height != want {
            node.max_height = want;
        }
    }
}

fn fit_panels(window: Single<&Window, With<PrimaryWindow>>, mut panels: Query<(&ComputedNode, &mut UiTransform), With<FitToScreen>>) {
    let (sw, sh) = (window.width(), window.height());
    for (node, mut tf) in &mut panels {
        let size = node.size() * node.inverse_scale_factor();
        if size.x < 1.0 || size.y < 1.0 {
            continue;
        }
        let s = ((sw - 2.0 * FIT_MARGIN) / size.x).min((sh - 2.0 * FIT_MARGIN) / size.y).min(1.0);
        let want = Vec2::splat(s);
        if (tf.scale - want).abs().max_element() > 0.002 {
            tf.scale = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_gives_a_phone_bigger_buttons_than_a_tablet() {
        // Phones held sideways are 360 to 430 dp tall; a tablet 750 or more.
        assert_eq!(UiSize::auto_for(360.0), UiSize::Large);
        assert_eq!(UiSize::auto_for(393.0), UiSize::Large);
        assert_eq!(UiSize::auto_for(411.0), UiSize::Medium);
        assert_eq!(UiSize::auto_for(800.0), UiSize::Small);
        // The emulator in CI: 360 pixels at density 1.5.
        assert_eq!(UiSize::auto_for(240.0), UiSize::Huge);
    }

    #[test]
    fn the_screen_is_never_narrower_than_the_layout() {
        // A 16:9 phone at 特大 would be 853 wide: it stays 860.
        let (w, h) = (1920.0, 1080.0);
        let s = UiSize::Huge.scale(w, h, 2.625);
        assert!(w / s >= MIN_WIDE - 0.01, "{}", w / s);
        // A 20:9 phone at 中 is 620 tall.
        let s = UiSize::Medium.scale(2400.0, 1080.0, 2.625);
        assert!((1080.0 / s - 620.0).abs() < 0.01);
        // Bigger sizes, fewer logical pixels.
        let tall = |z: UiSize| 1080.0 / z.scale(2400.0, 1080.0, 2.625);
        assert!(tall(UiSize::Small) > tall(UiSize::Medium));
        assert!(tall(UiSize::Medium) > tall(UiSize::Large));
        assert!(tall(UiSize::Large) > tall(UiSize::Huge));
    }

    #[test]
    fn the_size_goes_round_and_reads_back() {
        let mut s = UiSize::Auto;
        let mut seen = Vec::new();
        for _ in 0..5 {
            seen.push(s);
            assert_eq!(UiSize::from_word(s.word()), Some(s));
            s = s.next();
        }
        assert_eq!(s, UiSize::Auto);
        assert_eq!(seen.len(), 5);
        assert_eq!(UiSize::Auto.label(411.0), "界面大小：自动（中）");
        assert_eq!(UiSize::Huge.label(411.0), "界面大小：特大");
    }
}
