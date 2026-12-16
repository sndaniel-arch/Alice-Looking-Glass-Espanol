//! Runtime preferences, independent of campaign saves and original engine cvars.
use anyhow::{ensure, Result};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub fn path(name: &str) -> PathBuf {
    crate::android::storage_root().join(name)
}

pub const SIZES: [(u32, u32); 8] = [
    (800, 600),
    (1024, 768),
    (1200, 680),
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
];
// Keep the first eight indices stable when migrating preferences from 0.31.
pub const BINDINGS: &[(&str, &str)] = &[
    ("Forward", "W"),
    ("Backward", "S"),
    ("Step left", "A"),
    ("Step right", "D"),
    ("Jump / climb", "Space"),
    ("Interact", "E"),
    ("Run / walk", "Shift"),
    ("Cheshire hint", "C"),
    ("Dive / descend", "Ctrl"),
    ("Primary attack", "Mouse 1"),
    ("Alternate attack", "Mouse 2"),
    ("Previous toy", "Wheel Up"),
    ("Next toy", "Wheel Down"),
    ("Change view", "V"),
    ("Inventory", "I"),
    ("Choose level", "Tab"),
    ("Help", "H"),
    ("Pause", "P"),
    ("Safe footing", "R"),
    ("Retry / skip scene", "Enter"),
    ("Quick save", "F5"),
    ("Quick load", "F9"),
    ("Restart level", "Home"),
    ("Mute sound", "M"),
    ("Look left", "Left"),
    ("Look right", "Right"),
    ("Look up", "Up"),
    ("Look down", "Down"),
    ("Vorpal Blade", "1"),
    ("Cards", "2"),
    ("Mallet", "3"),
    ("Jackbomb", "4"),
    ("Ice Wand", "5"),
    ("Jacks", "6"),
    ("Demon Dice", "7"),
    ("Eye Staff", "8"),
    ("Blunderbuss", "9"),
    ("Pocket Watch", "0"),
];
/// Controller layout revision. Revision 2 stopped the Back/View button from opening the
/// chapter chooser by default, because a fresh visit from there sends players back into
/// earlier areas. Revision 3 removes Back/Start from EVERY pad row: both count as
/// Escape in `Input::ui`, so a Back bound to Inventory or the map closes the overlay
/// and the same edge reopens it in the same frame. Older files are migrated once on load.
pub const PAD_LAYOUT_VERSION: u32 = 3;
/// Touch-look direction revision. v0.32.0.19 changed the default so the
/// camera follows the finger (drag up = look up) instead of flight-style.
pub const TOUCH_LOOK_VERSION: u32 = 1;
/// Default controller layout: 14 of the 38 actions have a button, plus
/// movement (W/S/A/D) on the left stick.
/// v0.32.0.24 (error 4): there is NO free physical button left to give
/// the other 20 a default, and stealing one would break a working
/// default — so the defaults below are unchanged on purpose. Inventory
/// of the 16 pad buttons (input::PAD_BUTTONS + Start):
///   bound (14): A, B, X, Y, LB, RB, LT, RT, L Stick, R Stick,
///     D Up, D Down, D Left, D Right.
///   reserved (2): Start and Back both act as Escape in Input::ui, so
///     they can never be bound (bind() and both editors reject them).
/// The 20 actions without a default button, and how they still work
/// with a controller alone (all reachable, none needs a keyboard):
///   - Look left/right/up/down (4): the right stick IS the look control
///     (Input::look uses pad.look_axis); the rows exist for remapping.
///   - Retry / skip scene (Enter): A on death (viewer recover) and
///     holding A skips cinematics (skip_scene.update).
///   - Quick save (F5) / Quick load (F9): Start opens the pause menu,
///     which has Save/Load slots (not one-press, but available).
///   - Choose level (Tab): Start -> pause menu -> Chapters.
///   - Mute sound (M): Start -> pause menu -> Audio -> Mute toggle.
///   - Restart level (Home): no direct button and no pause-menu entry;
///     re-select the current chapter from Chapters to restart it.
///   - Direct weapons 1-0 (10): no direct buttons; LB/RB cycle through
///     the toys (Previous/Next toy), so every weapon is reachable.
/// Unbound rows show "-" in both editors (menu.rs, controller_map.rs)
/// to make clear they are free to remap; a test below locks this
/// inventory so a future default cannot silently steal a button.
fn pad_defaults() -> Vec<String> {
    BINDINGS
        .iter()
        .map(|(_, key)| {
            match *key {
                "Space" => "A",
                "E" => "X",
                "Shift" => "L Stick",
                "C" => "D Up",
                "Ctrl" => "B",
                "Mouse 1" => "RT",
                "Mouse 2" => "LT",
                "Wheel Up" => "LB",
                "Wheel Down" => "RB",
                "V" => "R Stick",
                "I" => "Y",
                "H" => "D Down",
                "P" => "D Right",
                "R" => "D Left",
                _ => "None",
            }
            .to_owned()
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub resolution: usize,
    pub fullscreen: bool,
    pub sensitivity: f32,
    pub invert_mouse: bool,
    pub camera_distance: f32,
    pub always_run: bool,
    pub subtitles: bool,
    pub bindings: Vec<String>,
    pub pad_bindings: Vec<String>,
    pub pad_sensitivity: f32,
    pub pad_deadzone: f32,
    pub invert_pad: bool,
    /// Missing in files written before controller layout revisions, so it defaults to 0.
    #[serde(default)]
    pub pad_layout_version: u32,
    pub touch_mode: crate::touch::TouchMode,
    pub touch_sensitivity: f32,
    pub invert_touch: bool,
    /// Missing in files written before v0.32.0.19, so it defaults to 0 and
    /// the one-time migration in `parse` runs (see below).
    #[serde(default)]
    pub touch_look_version: u32,
    pub touch_scale: f32,
    pub touch_opacity: f32,
    pub touch_left_handed: bool,
    pub touch_layout: std::collections::BTreeMap<String, crate::touch::TouchControlCustom>,
    pub performance_preset: crate::android::PerformancePreset,
    pub fps_limit: crate::android::FpsLimit,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            resolution: 2,
            fullscreen: false,
            sensitivity: 1.,
            invert_mouse: false,
            camera_distance: 132.,
            always_run: false,
            subtitles: true,
            bindings: BINDINGS.iter().map(|(_, key)| (*key).to_owned()).collect(),
            pad_bindings: pad_defaults(),
            pad_sensitivity: 1.,
            pad_deadzone: 0.24,
            invert_pad: false,
            pad_layout_version: PAD_LAYOUT_VERSION,
            touch_mode: crate::touch::TouchMode::Auto,
            touch_sensitivity: 1.,
            // v0.32.0.19: the touch camera follows the finger by default
            // (drag up = look up). Before, it was flight-style (drag up =
            // look down) and users reported it as backwards. The toggle
            // "Invert Touch Look" still flips it the other way.
            invert_touch: true,
            touch_look_version: TOUCH_LOOK_VERSION,
            touch_scale: 1.,
            touch_opacity: 0.78,
            touch_left_handed: false,
            touch_layout: std::collections::BTreeMap::new(),
            performance_preset: crate::android::PerformancePreset::Auto,
            fps_limit: crate::android::FpsLimit::Fps60,
        }
    }
}
impl Preferences {
    fn validate(&self) -> Result<()> {
        ensure!(self.resolution < SIZES.len(), "Invalid display size");
        ensure!(
            self.sensitivity.is_finite() && (0.2..=3.).contains(&self.sensitivity),
            "Invalid sensitivity"
        );
        ensure!(
            self.camera_distance.is_finite() && (0. ..=1024.).contains(&self.camera_distance),
            "Invalid camera distance"
        );
        ensure!(
            self.bindings.len() == BINDINGS.len() && self.pad_bindings.len() == BINDINGS.len(),
            "Invalid bindings length"
        );
        ensure!(
            self.pad_sensitivity.is_finite() && (0.2..=3.).contains(&self.pad_sensitivity),
            "Invalid controller sensitivity"
        );
        ensure!(
            self.pad_deadzone.is_finite() && (0.1..=0.4).contains(&self.pad_deadzone),
            "Invalid controller deadzone"
        );
        ensure!(
            self.touch_sensitivity.is_finite() && (0.2..=3.).contains(&self.touch_sensitivity),
            "Invalid touch sensitivity"
        );
        ensure!(
            self.touch_scale.is_finite() && (0.6..=1.6).contains(&self.touch_scale),
            "Invalid touch button scale"
        );
        ensure!(
            self.touch_opacity.is_finite() && (0.2..=1.).contains(&self.touch_opacity),
            "Invalid touch opacity"
        );
        for c in self.touch_layout.values() {
            ensure!(
                c.offset_x.is_finite()
                    && (-1.0..=1.0).contains(&c.offset_x)
                    && c.offset_y.is_finite()
                    && (-1.0..=1.0).contains(&c.offset_y)
                    && c.scale.is_finite()
                    && (0.4..=2.2).contains(&c.scale)
                    && c.opacity.is_finite()
                    && (0.1..=1.0).contains(&c.opacity),
                "Invalid touch button layout customization"
            );
        }
        for (i, key) in self.bindings.iter().enumerate() {
            ensure!(
                crate::input::valid_binding(key)
                    && (key == "None" || !self.bindings[..i].contains(key)),
                "Invalid or duplicate key binding"
            );
        }
        for (i, key) in self.pad_bindings.iter().enumerate() {
            ensure!(
                key == "None"
                    || (crate::input::PAD_BUTTONS.iter().any(|(s, _)| s == key)
                        && !self.pad_bindings[..i].contains(key)),
                "Invalid or duplicate controller binding"
            );
        }
        Ok(())
    }
    pub fn load() -> Self {
        // E7: a corrupt preferences.json used to reset EVERYTHING to
        // defaults. Now: try the file, then the backup of the last good
        // save, then a partial read that keeps every field that still
        // parses (bindings, layout, ...) and only defaults the bad ones.
        // E16 (v0.32.0.24): the backup no longer wins wholesale — if the
        // main file has a single bad value but the backup is valid and
        // older, returning the backup whole lost the main file's good new
        // fields (this comment used to promise the opposite). Now the two
        // partial reads are merged field by field: the backup is the base
        // and the main file's good fields overwrite it; only what is
        // missing or broken in the main file comes from the backup.
        // A recovered file is written back so the damage is healed.
        let bytes = std::fs::read(path("preferences.json")).ok();
        if let Some(b) = &bytes {
            if let Ok(p) = Self::parse(b) {
                return p;
            }
        }
        let bak = std::fs::read(path("preferences.json.bak")).ok();
        if let (Some(main), Some(bak_bytes)) = (&bytes, &bak) {
            if let Some(p) = Self::merge_partial(main, bak_bytes) {
                let _ = p.save();
                return p;
            }
        }
        if let Some(b) = &bytes {
            if let Some(p) = Self::parse_partial(b) {
                let _ = p.save();
                return p;
            }
        }
        if let Some(b) = &bak {
            if let Ok(p) = Self::parse(b) {
                let _ = p.save();
                return p;
            }
            if let Some(p) = Self::parse_partial(b) {
                let _ = p.save();
                return p;
            }
        }
        Self::default()
    }
    /// Best-effort read of a damaged preferences file: start from the
    /// defaults and take over each field that deserializes AND passes its
    /// own range check. A single bad value (e.g. `"resolution": 100`)
    /// no longer wipes the user's bindings or touch layout.
    fn parse_partial(b: &[u8]) -> Option<Self> {
        let (mut p, _, _, _) = Self::parse_partial_tracked(b)?;
        p.migrate();
        p.validate().ok()?;
        Some(p)
    }
    /// Like [`Self::parse_partial`], but without the migrate/validate
    /// finish, and reporting which fields came from the file: the set of
    /// keys that parsed AND passed their range check, plus how many
    /// binding entries the file actually provided (migrate() later
    /// extends short lists with defaults, so the length must be known
    /// before that happens). Used by [`Self::merge_partial`] to overlay
    /// the main file's good fields onto the backup without letting a
    /// migrated default overwrite a backup value the main file never had.
    fn parse_partial_tracked(
        b: &[u8],
    ) -> Option<(Self, std::collections::HashSet<&'static str>, usize, usize)> {
        let value: serde_json::Value = serde_json::from_slice(b).ok()?;
        let obj = value.as_object()?;
        let mut p = Self::default();
        let mut good: std::collections::HashSet<&'static str> =
            std::collections::HashSet::new();
        let mut bindings_len = 0usize;
        let mut pad_len = 0usize;
        let field = |key: &str| obj.get(key);
        if let Some(v) = field("resolution").and_then(|v| v.as_u64()) {
            if (v as usize) < SIZES.len() {
                p.resolution = v as usize;
                good.insert("resolution");
            }
        }
        if let Some(v) = field("fullscreen").and_then(|v| v.as_bool()) {
            p.fullscreen = v;
            good.insert("fullscreen");
        }
        if let Some(v) = field("sensitivity").and_then(|v| v.as_f64()) {
            let f = v as f32;
            if f.is_finite() && (0.2..=3.).contains(&f) {
                p.sensitivity = f;
                good.insert("sensitivity");
            }
        }
        if let Some(v) = field("invert_mouse").and_then(|v| v.as_bool()) {
            p.invert_mouse = v;
            good.insert("invert_mouse");
        }
        if let Some(v) = field("camera_distance").and_then(|v| v.as_f64()) {
            let f = v as f32;
            if f.is_finite() && (0. ..=1024.).contains(&f) {
                p.camera_distance = f;
                good.insert("camera_distance");
            }
        }
        if let Some(v) = field("always_run").and_then(|v| v.as_bool()) {
            p.always_run = v;
            good.insert("always_run");
        }
        if let Some(v) = field("subtitles").and_then(|v| v.as_bool()) {
            p.subtitles = v;
            good.insert("subtitles");
        }
        // Bindings: keep the entries that are valid (a short list is
        // extended with defaults by migrate(), as in parse()).
        // E16: one bad entry no longer discards the whole list: that row
        // falls back to its default (a duplicate falls back to "None"),
        // and a list longer than BINDINGS is truncated, not dropped.
        let take_bindings = |key: &str, pad: bool| -> Option<(Vec<String>, usize)> {
            let arr = serde_json::from_value::<Vec<String>>(field(key)?.clone()).ok()?;
            let defaults: Vec<String> = if pad {
                pad_defaults()
            } else {
                BINDINGS.iter().map(|(_, k)| (*k).to_owned()).collect()
            };
            let mut out: Vec<String> = Vec::new();
            for (i, k) in arr.iter().enumerate().take(BINDINGS.len()) {
                let ok = if pad {
                    k == "None"
                        || crate::input::PAD_BUTTONS.iter().any(|(s, _)| s == k)
                } else {
                    crate::input::valid_binding(k)
                };
                if !ok || (k != "None" && out.contains(k)) {
                    if k != "None" && out.contains(k) {
                        out.push("None".into());
                    } else {
                        out.push(defaults.get(i).cloned().unwrap_or_else(|| "None".into()));
                    }
                } else {
                    out.push(k.clone());
                }
            }
            let len = out.len();
            Some((out, len))
        };
        if let Some((b, len)) = take_bindings("bindings", false) {
            p.bindings = b;
            bindings_len = len;
            good.insert("bindings");
        }
        if let Some((b, len)) = take_bindings("pad_bindings", true) {
            p.pad_bindings = b;
            pad_len = len;
            good.insert("pad_bindings");
        }
        if let Some(v) = field("pad_sensitivity").and_then(|v| v.as_f64()) {
            let f = v as f32;
            if f.is_finite() && (0.2..=3.).contains(&f) {
                p.pad_sensitivity = f;
                good.insert("pad_sensitivity");
            }
        }
        if let Some(v) = field("pad_deadzone").and_then(|v| v.as_f64()) {
            let f = v as f32;
            if f.is_finite() && (0.1..=0.4).contains(&f) {
                p.pad_deadzone = f;
                good.insert("pad_deadzone");
            }
        }
        if let Some(v) = field("invert_pad").and_then(|v| v.as_bool()) {
            p.invert_pad = v;
            good.insert("invert_pad");
        }
        if let Some(v) = field("pad_layout_version").and_then(|v| v.as_u64()) {
            p.pad_layout_version = v as u32;
            good.insert("pad_layout_version");
        }
        if let Some(v) = field("touch_mode").cloned() {
            if let Ok(m) = serde_json::from_value(v) {
                p.touch_mode = m;
                good.insert("touch_mode");
            }
        }
        if let Some(v) = field("touch_sensitivity").and_then(|v| v.as_f64()) {
            let f = v as f32;
            if f.is_finite() && (0.2..=3.).contains(&f) {
                p.touch_sensitivity = f;
                good.insert("touch_sensitivity");
            }
        }
        if let Some(v) = field("invert_touch").and_then(|v| v.as_bool()) {
            p.invert_touch = v;
            good.insert("invert_touch");
        }
        if let Some(v) = field("touch_look_version").and_then(|v| v.as_u64()) {
            p.touch_look_version = v as u32;
            good.insert("touch_look_version");
        }
        if let Some(v) = field("touch_scale").and_then(|v| v.as_f64()) {
            let f = v as f32;
            if f.is_finite() && (0.6..=1.6).contains(&f) {
                p.touch_scale = f;
                good.insert("touch_scale");
            }
        }
        if let Some(v) = field("touch_opacity").and_then(|v| v.as_f64()) {
            let f = v as f32;
            if f.is_finite() && (0.2..=1.).contains(&f) {
                p.touch_opacity = f;
                good.insert("touch_opacity");
            }
        }
        if let Some(v) = field("touch_left_handed").and_then(|v| v.as_bool()) {
            p.touch_left_handed = v;
            good.insert("touch_left_handed");
        }
        // Touch layout: keep each button whose values are in range;
        // drop only the broken entries, not the whole layout.
        if let Some(map) = field("touch_layout").and_then(|v| v.as_object()) {
            let mut kept = false;
            for (k, val) in map {
                if let Ok(c) =
                    serde_json::from_value::<crate::touch::TouchControlCustom>(val.clone())
                {
                    if c.offset_x.is_finite()
                        && (-1.0..=1.0).contains(&c.offset_x)
                        && c.offset_y.is_finite()
                        && (-1.0..=1.0).contains(&c.offset_y)
                        && c.scale.is_finite()
                        && (0.4..=2.2).contains(&c.scale)
                        && c.opacity.is_finite()
                        && (0.1..=1.0).contains(&c.opacity)
                    {
                        p.touch_layout.insert(k.clone(), c);
                        kept = true;
                    }
                }
            }
            if kept {
                good.insert("touch_layout");
            }
        }
        if let Some(v) = field("performance_preset").cloned() {
            if let Ok(m) = serde_json::from_value(v) {
                p.performance_preset = m;
                good.insert("performance_preset");
            }
        }
        if let Some(v) = field("fps_limit").cloned() {
            if let Ok(m) = serde_json::from_value(v) {
                p.fps_limit = m;
                good.insert("fps_limit");
            }
        }
        Some((p, good, bindings_len, pad_len))
    }
    /// Merge two damaged files field by field: the backup is the base and
    /// the main file's good fields win; a field that is missing or broken
    /// in the main file keeps the backup's value. Bindings overlay per
    /// index (only the entries the main file provided) and the touch
    /// layout merges per button, so one bad entry never drops the rest.
    fn merge_partial(main: &[u8], bak: &[u8]) -> Option<Self> {
        let (mut base, _, _, _) = Self::parse_partial_tracked(bak)?;
        let (main_p, main_good, main_blen, main_plen) =
            Self::parse_partial_tracked(main)?;
        for key in &main_good {
            match *key {
                "resolution" => base.resolution = main_p.resolution,
                "fullscreen" => base.fullscreen = main_p.fullscreen,
                "sensitivity" => base.sensitivity = main_p.sensitivity,
                "invert_mouse" => base.invert_mouse = main_p.invert_mouse,
                "camera_distance" => base.camera_distance = main_p.camera_distance,
                "always_run" => base.always_run = main_p.always_run,
                "subtitles" => base.subtitles = main_p.subtitles,
                "pad_sensitivity" => base.pad_sensitivity = main_p.pad_sensitivity,
                "pad_deadzone" => base.pad_deadzone = main_p.pad_deadzone,
                "invert_pad" => base.invert_pad = main_p.invert_pad,
                "pad_layout_version" => base.pad_layout_version = main_p.pad_layout_version,
                "touch_mode" => base.touch_mode = main_p.touch_mode,
                "touch_sensitivity" => base.touch_sensitivity = main_p.touch_sensitivity,
                "invert_touch" => base.invert_touch = main_p.invert_touch,
                "touch_look_version" => base.touch_look_version = main_p.touch_look_version,
                "touch_scale" => base.touch_scale = main_p.touch_scale,
                "touch_opacity" => base.touch_opacity = main_p.touch_opacity,
                "touch_left_handed" => base.touch_left_handed = main_p.touch_left_handed,
                "performance_preset" => base.performance_preset = main_p.performance_preset,
                "fps_limit" => base.fps_limit = main_p.fps_limit,
                "touch_layout" => {
                    for (k, v) in &main_p.touch_layout {
                        base.touch_layout.insert(k.clone(), v.clone());
                    }
                }
                // "bindings" / "pad_bindings" overlay per index below.
                _ => {}
            }
        }
        for (i, v) in main_p.bindings.iter().take(main_blen).enumerate() {
            if i < base.bindings.len() {
                base.bindings[i] = v.clone();
            } else {
                base.bindings.push(v.clone());
            }
        }
        for (i, v) in main_p.pad_bindings.iter().take(main_plen).enumerate() {
            if i < base.pad_bindings.len() {
                base.pad_bindings[i] = v.clone();
            } else {
                base.pad_bindings.push(v.clone());
            }
        }
        // Overlaying a short main list over the backup's full one can
        // duplicate a key (e.g. main binds "H" at row 0 while the backup
        // still has "H" at row 16): the main entry wins and the later
        // copy becomes "None", the same rule migrate() uses when it
        // extends a short list. Without this, validate() below rejects
        // the whole merge.
        for list in [&mut base.bindings, &mut base.pad_bindings] {
            for i in 0..list.len() {
                if list[i] != "None" && list[..i].contains(&list[i]) {
                    list[i] = "None".into();
                }
            }
        }
        base.migrate();
        base.validate().ok()?;
        Some(base)
    }
    fn parse(b: &[u8]) -> Result<Self> {
        let mut p: Self = serde_json::from_slice(b)?;
        p.migrate();
        p.validate()?;
        Ok(p)
    }
    /// One-time migrations shared by `parse` and `parse_partial`.
    fn migrate(&mut self) {
        // Preserve every older user binding. New actions that collide start unbound.
        for (_, default) in BINDINGS.iter().skip(self.bindings.len()) {
            self.bindings.push(
                if self.bindings.iter().any(|key| key == default) {
                    "None"
                } else {
                    default
                }
                .to_string(),
            );
        }
        for default in pad_defaults().into_iter().skip(self.pad_bindings.len()) {
            self.pad_bindings.push(if self.pad_bindings.contains(&default) {
                "None".into()
            } else {
                default
            });
        }
        // Revision 3 stops Back/Start from being bound to ANY action, not
        // just the chapter chooser: both count as Escape in Input::ui, so
        // a Back bound to Inventory or the map closes the overlay and the
        // same edge reopens it in the same frame (viewer.rs). Revision 2
        // only stripped the Tab row, so files already at version 2 kept a
        // Back on Inventory until this migration runs. The strip is NOT
        // gated on the version: no writer can produce such a binding
        // (bind() and both editors reject Back/Start), so any occurrence
        // in a file is stale by definition. Any other controller choice
        // the player made is kept.
        for binding in self.pad_bindings.iter_mut() {
            if binding == "Back" || binding == "Start" {
                *binding = "None".into();
            }
        }
        if self.pad_layout_version < 3 {
            self.pad_layout_version = PAD_LAYOUT_VERSION;
        }
        if self.touch_look_version < TOUCH_LOOK_VERSION {
            // v0.32.0.19 one-time migration: old files only carry the
            // previous default (invert_touch = false) unless the player
            // toggled "Invert Touch Look" — the file cannot tell the two
            // apart, so flip once to the new follow-the-finger default.
            // From now on the toggle is respected: a file that already has
            // version 1 keeps whatever invert_touch it says.
            self.invert_touch = true;
            self.touch_look_version = TOUCH_LOOK_VERSION;
        }
    }
    pub fn save(&self) -> Result<()> {
        self.validate()?;
        let path = path("preferences.json");
        std::fs::create_dir_all(path.parent().unwrap())?;
        // Keep the last good file as a backup before replacing it (E7):
        // a corrupt new write must never destroy the previous good one.
        // A corrupt current file does NOT overwrite the backup.
        if let Ok(old) = std::fs::read(&path) {
            if Self::parse(&old).is_ok() {
                let _ = std::fs::write(path.with_extension("json.bak"), &old);
            }
        }
        // Atomic write: a crash mid-save leaves either the old file or
        // the new one, never a half-written preferences.json.
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }
    pub fn display(&self) {
        crate::android::set_active_preset(self.performance_preset);
        crate::android::set_active_fps_limit(self.fps_limit);
        #[cfg(not(target_os = "android"))]
        {
            set_fullscreen(self.fullscreen);
            if !self.fullscreen {
                let (w, h) = SIZES[self.resolution];
                // Menu resolutions are framebuffer pixels, independent of desktop DPI.
                // Fullscreen remains borderless at the desktop's native resolution.
                miniquad::window::set_window_size(w, h);
            }
        }
    }
    pub fn touch_control(&self, key: &str) -> crate::touch::TouchControlCustom {
        self.touch_layout.get(key).copied().unwrap_or_default()
    }
    pub fn touch_control_mut(&mut self, key: &str) -> &mut crate::touch::TouchControlCustom {
        self.touch_layout.entry(key.to_owned()).or_default()
    }
    pub fn reset_touch_control(&mut self, key: &str) {
        self.touch_layout.remove(key);
    }
    pub fn reset_all_touch_controls(&mut self) {
        self.touch_layout.clear();
    }
    pub fn bind(&mut self, row: usize, name: &str, pad: bool) -> bool {
        if row >= BINDINGS.len()
            || if pad {
                // M6: "Back" is reserved like "Start" (it already acts as
                // Escape in menus), so it can never be bound to an action:
                // binding it would fire both the action and Escape at once.
                // Files that already carry one are stripped on load by the
                // revision 3 migration in migrate().
                name == "Back"
                    || (name != "None"
                        && !crate::input::PAD_BUTTONS.iter().any(|(s, _)| *s == name))
            } else {
                !crate::input::valid_binding(name)
            }
        {
            return false;
        }
        let bindings = if pad {
            &mut self.pad_bindings
        } else {
            &mut self.bindings
        };
        if let Some(other) = bindings.iter().position(|k| k == name && name != "None") {
            bindings.swap(row, other);
        } else {
            bindings[row] = name.to_owned();
        }
        true
    }
    pub fn run(&self, shift: bool) -> bool {
        self.always_run != shift
    }
    pub fn controls_text(&self, text: &str) -> String {
        text.split(' ')
            .map(|word| {
                BINDINGS
                    .iter()
                    .position(|(_, key)| *key == word)
                    .map_or(word, |i| &self.bindings[i])
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    /// The settings-dir env var is process-global: tests that point it
    /// at a temp dir must not run in parallel or they steal each other's
    /// files. Hold this lock for the whole test body.
    static SETTINGS_DIR_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    use super::*;
    #[test]
    fn preferences_roundtrip_and_reject_invalid_values() {
        let p = Preferences {
            sensitivity: 2.4,
            invert_mouse: true,
            fullscreen: true,
            ..Default::default()
        };
        assert_eq!(
            Preferences::parse(&serde_json::to_vec(&p).unwrap()).unwrap(),
            p
        );
        assert!(Preferences::parse(br#"{"sensitivity":0}"#).is_err());
        assert!(Preferences::parse(br#"{"resolution":100}"#).is_err());
        assert!(Preferences::parse(br#"{"camera_distance":-1}"#).is_err());
        assert_eq!(Preferences::parse(b"{}").unwrap(), Preferences::default());
    }
    #[test]
    fn rebindings_swap_duplicates_and_preserve_reserved_menu_keys() {
        let mut p = Preferences::default();
        assert!(!p.bind(0, "Escape", false));
        assert!(!p.bind(0, "`", false));
        assert!(p.bind(0, "E", false));
        assert_eq!(p.bindings[0], "E");
        assert_eq!(p.bindings[5], "W");
        p.validate().unwrap();
        assert!(!p.run(false));
        p.always_run = true;
        assert!(p.run(false));
        assert!(!p.run(true));
    }
    #[test]
    fn old_controls_migrate_without_losing_custom_keys_or_other_settings() {
        let p = Preferences::parse(
            br#"{"resolution":5,"bindings":["H","S","A","D","Space","E","Shift","C"]}"#,
        )
        .unwrap();
        assert_eq!(p.resolution, 5);
        assert_eq!(p.bindings[0], "H");
        assert_eq!(p.bindings[16], "None");
        assert_eq!(p.bindings[9], "Mouse 1");
        assert_eq!(p.pad_bindings[9], "RT");
        p.validate().unwrap();
    }
    #[test]
    fn partial_recovery_keeps_main_good_fields_and_fills_gaps_from_backup() {
        // E16 (v0.32.0.24): si el principal tiene un solo valor malo pero
        // el .bak es valido y mas viejo, la fusion conserva los campos
        // buenos del principal y solo toma del .bak lo que falta o esta
        // roto — el .bak entero ya no gana. Aqui la resolucion mala (100)
        // viene del .bak (5), pero la sensibilidad buena (2.0) y los
        // enlaces buenos del principal ganan, y mas alla de la lista
        // corta del principal queda el valor del .bak ("X" en la fila 10).
        let mut bak_p = Preferences::default();
        bak_p.resolution = 5;
        bak_p.sensitivity = 1.5;
        bak_p.bindings[10] = "X".into();
        let bak = serde_json::to_vec(&bak_p).unwrap();
        let main =
            br#"{"resolution":100,"sensitivity":2.0,"bindings":["H","S","A","D","Space","E","Shift","C"]}"#;
        let merged = Preferences::merge_partial(main, &bak).unwrap();
        assert_eq!(merged.resolution, 5);
        assert_eq!(merged.sensitivity, 2.0);
        assert_eq!(merged.bindings[0], "H");
        assert_eq!(merged.bindings[10], "X");
        // La "H" del .bak en la fila 16 duplicaba la del principal: la
        // del principal gana y la copia posterior queda sin ligar.
        assert_eq!(merged.bindings[16], "None");
        merged.validate().unwrap();
        // Un principal ilegible no se fusiona: load() cae al .bak solo.
        assert!(Preferences::merge_partial(b"not json", &bak).is_none());
        assert!(Preferences::merge_partial(main, b"not json").is_none());
    }

    #[test]
    fn one_bad_binding_entry_no_longer_drops_the_whole_list() {
        // E16 (v0.32.0.24): take_bindings descartaba TODA la lista si
        // una sola entrada era invalida. Ahora esa fila vuelve a su valor
        // por defecto y el resto de la lista se conserva.
        let p = Preferences::parse_partial(
            br#"{"bindings":["H","NOT_A_KEY","A","D","Space","E","Shift","C"]}"#,
        )
        .unwrap();
        assert_eq!(p.bindings[0], "H");
        assert_eq!(p.bindings[2], "A");
        assert_eq!(p.bindings.len(), BINDINGS.len());
        p.validate().unwrap();
    }

    #[test]
    fn mouse_wheel_and_controller_rebinds_swap_and_roundtrip() {
        let mut p = Preferences::default();
        assert!(p.bind(4, "Mouse 2", false));
        assert_eq!(p.bindings[10], "Space");
        assert!(p.bind(5, "Wheel Up", false));
        assert_eq!(p.bindings[11], "E");
        assert!(p.bind(4, "X", true));
        assert_eq!(p.pad_bindings[5], "A");
        assert!(!p.bind(4, "Start", true));
        assert!(!p.bind(4, "Back", true));
        assert!(!p.bind(999, "A", true));
        assert!(p.bind(4, "None", true));
        assert_eq!(
            Preferences::parse(&serde_json::to_vec(&p).unwrap()).unwrap(),
            p
        );
    }
    #[test]
    fn back_button_no_longer_opens_chapters_by_default_and_old_files_migrate() {
        let tab = BINDINGS.iter().position(|(_, key)| *key == "Tab").unwrap();
        let inv = BINDINGS.iter().position(|(_, key)| *key == "I").unwrap();
        let save = BINDINGS.iter().position(|(_, key)| *key == "F5").unwrap();
        assert_eq!(Preferences::default().pad_bindings[tab], "None");
        assert_eq!(Preferences::default().pad_layout_version, PAD_LAYOUT_VERSION);
        // A file from before revision 2 that still has the old Back/View shortcut.
        let mut old = Preferences {
            pad_layout_version: 0,
            ..Default::default()
        };
        old.pad_bindings[tab] = "Back".into();
        old.pad_bindings[9] = "None".into();
        let migrated = Preferences::parse(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(migrated.pad_bindings[tab], "None");
        assert_eq!(migrated.pad_bindings[14], "Y");
        assert_eq!(migrated.pad_layout_version, PAD_LAYOUT_VERSION);
        // v0.32.0.24 (error 2): revision 3 quita Back/Start de TODAS las
        // filas, no solo de Tab: un Back en Inventario cerraba el overlay
        // y el mismo borde lo reabria en el mismo frame. Tambien cubre
        // archivos ya en revision 2 que conservaron ese enlace.
        let mut old2 = Preferences {
            pad_layout_version: 2,
            ..Default::default()
        };
        old2.pad_bindings[inv] = "Back".into();
        old2.pad_bindings[save] = "Start".into();
        old2.pad_bindings[tab] = "Back".into();
        let migrated2 = Preferences::parse(&serde_json::to_vec(&old2).unwrap()).unwrap();
        assert_eq!(migrated2.pad_bindings[inv], "None");
        assert_eq!(migrated2.pad_bindings[save], "None");
        assert_eq!(migrated2.pad_bindings[tab], "None");
        // Los demas enlaces del jugador se conservan (ataque sigue en RT).
        assert_eq!(migrated2.pad_bindings[9], "RT");
        assert_eq!(migrated2.pad_layout_version, PAD_LAYOUT_VERSION);
        // Ni siquiera un archivo actual conserva un Back elegido a
        // proposito: Back/Start siempre actuan como Escape y no se
        // pueden ligar a ninguna accion.
        let mut chosen = Preferences::default();
        chosen.pad_bindings[tab] = "Back".into();
        let kept = Preferences::parse(&serde_json::to_vec(&chosen).unwrap()).unwrap();
        assert_eq!(kept.pad_bindings[tab], "None");
    }
    #[test]
    fn pad_defaults_lock_the_button_inventory_and_the_unbound_rows() {
        // v0.32.0.24 (error 4): 14 of the 16 pad buttons are bound,
        // Start and Back are reserved as Escape, and movement rides the
        // left stick — so the 20 rows below have no default button on
        // purpose (see pad_defaults docs for how each one still works
        // with a controller alone). If a future change binds one of
        // them, this test names the row that moved.
        let p = Preferences::default();
        let bound: Vec<&str> = p
            .pad_bindings
            .iter()
            .filter(|b| b.as_str() != "None")
            .map(|b| b.as_str())
            .collect();
        assert_eq!(bound.len(), 14);
        for reserved in ["Start", "Back"] {
            assert!(!p.pad_bindings.iter().any(|b| b == reserved));
        }
        for key in [
            "F5", "F9", "Home", "M", "Tab", "Enter", "Left", "Right", "Up", "Down", "1", "2",
            "3", "4", "5", "6", "7", "8", "9", "0",
        ] {
            let row = BINDINGS.iter().position(|(_, k)| *k == key).unwrap();
            assert_eq!(p.pad_bindings[row], "None", "pad default for {key} changed");
        }
        // The 14 bound rows keep the defaults that already work, and
        // movement stays on the left stick (None by design).
        for (key, button) in [
            ("Space", "A"),
            ("E", "X"),
            ("Shift", "L Stick"),
            ("C", "D Up"),
            ("Ctrl", "B"),
            ("Mouse 1", "RT"),
            ("Mouse 2", "LT"),
            ("Wheel Up", "LB"),
            ("Wheel Down", "RB"),
            ("V", "R Stick"),
            ("I", "Y"),
            ("H", "D Down"),
            ("P", "D Right"),
            ("R", "D Left"),
            ("W", "None"),
            ("S", "None"),
            ("A", "None"),
            ("D", "None"),
        ] {
            let row = BINDINGS.iter().position(|(_, k)| *k == key).unwrap();
            assert_eq!(p.pad_bindings[row], button, "pad default for {key} changed");
        }
    }
    #[test]
    fn touch_look_follows_finger_by_default_and_old_files_migrate() {
        // New installs: drag up = look up.
        assert!(Preferences::default().invert_touch);
        assert_eq!(
            Preferences::default().touch_look_version,
            TOUCH_LOOK_VERSION
        );
        // An old file that only has the previous default (false, no version
        // field) migrates to the new default once.
        let migrated =
            Preferences::parse(br#"{"invert_touch":false}"#).unwrap();
        assert!(migrated.invert_touch);
        assert_eq!(migrated.touch_look_version, TOUCH_LOOK_VERSION);
        // A current file where the player chose flight-style on purpose
        // keeps it: the toggle is respected from version 1 on.
        let chosen = Preferences::parse(
            br#"{"invert_touch":false,"touch_look_version":1}"#,
        )
        .unwrap();
        assert!(!chosen.invert_touch);
        // An empty file takes the new default, as before.
        assert_eq!(Preferences::parse(b"{}").unwrap(), Preferences::default());
    }
    #[test]
    fn corrupt_file_falls_back_to_backup_instead_of_resetting() {
        let _lock = SETTINGS_DIR_LOCK.lock().unwrap();
        // E7: save twice (second save keeps the first file as .bak),
        // corrupt the live file, load() must return the backup's values.
        let dir = std::env::temp_dir().join(format!("lg-prefs-bak-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_var("LOOKING_GLASS_SETTINGS_DIR", &dir);
        let first = Preferences {
            sensitivity: 2.0,
            ..Default::default()
        };
        first.save().unwrap();
        let second = Preferences {
            sensitivity: 2.4,
            ..Default::default()
        };
        second.save().unwrap();
        assert!(dir.join("preferences.json.bak").is_file());
        std::fs::write(dir.join("preferences.json"), b"{not json").unwrap();
        let recovered = Preferences::load();
        assert_eq!(recovered.sensitivity, 2.0);
        // The healed file parses again.
        assert!(Preferences::parse(
            &std::fs::read(dir.join("preferences.json")).unwrap()
        )
        .is_ok());
        std::env::remove_var("LOOKING_GLASS_SETTINGS_DIR");
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn corrupt_file_keeps_the_fields_that_still_parse() {
        let _lock = SETTINGS_DIR_LOCK.lock().unwrap();
        // E7: one bad value (resolution 100) must not wipe the rest;
        // no backup exists here, so the partial read is what saves it.
        let dir = std::env::temp_dir().join(format!("lg-prefs-part-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_var("LOOKING_GLASS_SETTINGS_DIR", &dir);
        std::fs::write(
            dir.join("preferences.json"),
            br#"{"sensitivity":2.4,"resolution":100,"touch_scale":1.25,"touch_layout":{"jump":{"offset_x":0.1,"offset_y":0.2,"scale":1.0,"opacity":0.9},"broken":{"offset_x":9.0,"offset_y":0.0,"scale":1.0,"opacity":0.9}}}"#,
        )
        .unwrap();
        let recovered = Preferences::load();
        assert_eq!(recovered.sensitivity, 2.4);
        assert_eq!(recovered.resolution, Preferences::default().resolution);
        assert_eq!(recovered.touch_scale, 1.25);
        assert!(recovered.touch_layout.contains_key("jump"));
        assert!(!recovered.touch_layout.contains_key("broken"));
        // Totally unparseable JSON with no backup still falls back to defaults.
        std::fs::write(dir.join("preferences.json"), b"\x00\x01\x02").unwrap();
        let _ = std::fs::remove_file(dir.join("preferences.json.bak"));
        assert_eq!(Preferences::load(), Preferences::default());
        std::env::remove_var("LOOKING_GLASS_SETTINGS_DIR");
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn touch_and_performance_preferences_validate_and_roundtrip() {
        let p = Preferences {
            touch_mode: crate::touch::TouchMode::On,
            touch_sensitivity: 1.8,
            invert_touch: true,
            touch_scale: 1.25,
            touch_opacity: 0.65,
            touch_left_handed: true,
            performance_preset: crate::android::PerformancePreset::Balanced,
            ..Default::default()
        };
        assert_eq!(
            Preferences::parse(&serde_json::to_vec(&p).unwrap()).unwrap(),
            p
        );
        assert!(Preferences::parse(br#"{"touch_sensitivity":0.05}"#).is_err());
        assert!(Preferences::parse(br#"{"touch_scale":2.5}"#).is_err());
        assert!(Preferences::parse(br#"{"touch_opacity":0.05}"#).is_err());
    }
}
