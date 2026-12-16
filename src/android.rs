//! Android platform paths, PK3 data discovery, guided setup screen and mobile performance presets.
use crate::assets::Assets;
use anyhow::Result;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
};

mod controller_map;
pub mod i18n;

pub const PACKAGE_ID: &str = "com.lookingglass.alice";

/// Paleta propia de American McGee's Alice (primer juego, 2000) — Ronda 3:
/// el País de las Maravillas oscuro y retorcido. Nada de dorado.
/// INK fondo y texto sobre verde; PANEL superficies; VIOLET marcos y
/// etiquetas; MOON texto (lavanda pálido); CHESHIRE acento y activo (verde
/// apagado del Gato); BLOOD peligro y apagado (rojo sangre).
const PALETTE_INK: u32 = 0x0D0A12;
const PALETTE_PANEL: u32 = 0x1B1424;
const PALETTE_VIOLET: u32 = 0x8A6FC0;
const PALETTE_MOON: u32 = 0xDCD5EA;
const PALETTE_CHESHIRE: u32 = 0x6FA07C;
const PALETTE_BLOOD: u32 = 0xA63A3A;

/// Initialize the Android NDK context (`JavaVM` + `Activity` handle) required by
/// `cpal` / `oboe` / `rodio` before any audio output stream is opened.
pub fn init_runtime() {
    #[cfg(target_os = "android")]
    {
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| unsafe {
            std::env::set_var("RUST_MIN_STACK", "16777216");
            use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
            let env = attach_jni_env();
            if !env.is_null() && !ACTIVITY.is_null() {
                let mut vm: *mut ndk_sys::JavaVM = std::ptr::null_mut();
                if let Some(get_java_vm) = (**env).GetJavaVM {
                    get_java_vm(env, &mut vm);
                }
                if !vm.is_null() {
                    ndk_context::initialize_android_context(vm.cast(), ACTIVITY.cast());
                }
            }
        });
        install_panic_hook();
    }
}

/// Install an Android panic hook that logs to logcat, writes `crash.log`, and displays
/// the error in `MainActivity` instead of silently terminating the background GL thread.
pub fn install_panic_hook() {
    #[cfg(target_os = "android")]
    {
        std::panic::set_hook(Box::new(|info| {
            let thread = std::thread::current();
            let thread_name = thread.name().unwrap_or("unnamed");
            let msg = format!("Rust panic on thread '{thread_name}':\n{info}\n");
            let crash_path = storage_root().join("crash.log");
            let _ = fs::write(&crash_path, &msg);
            if let Ok(c_msg) = std::ffi::CString::new(msg.replace('\0', " ")) {
                unsafe {
                    macroquad::miniquad::native::android::console_error(c_msg.as_ptr());
                }
            }
            report_native_crash_to_java(&msg);
            if thread_name != "main" {
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(3600));
                }
            }
        }));
    }
}

#[cfg(target_os = "android")]
fn report_native_crash_to_java(message: &str) {
    unsafe {
        use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
        let env = attach_jni_env();
        if env.is_null() || ACTIVITY.is_null() {
            return;
        }
        let Some(get_object_class) = (**env).GetObjectClass else {
            return;
        };
        let Some(get_method_id) = (**env).GetMethodID else {
            return;
        };
        let Some(call_void_method) = (**env).CallVoidMethod else {
            return;
        };
        let Some(new_string_utf) = (**env).NewStringUTF else {
            return;
        };
        let sanitized = message.replace('\0', " ");
        let Ok(c_msg) = std::ffi::CString::new(sanitized) else {
            return;
        };
        let Ok(method) = std::ffi::CString::new("reportNativeCrash") else {
            return;
        };
        let Ok(sig) = std::ffi::CString::new("(Ljava/lang/String;)V") else {
            return;
        };
        let class = get_object_class(env, ACTIVITY);
        if class.is_null() {
            // GetObjectClass() null leaves a pending JNI exception (OOM):
            // clear it so the next JNI call is not poisoned (ronda 3, O18).
            if let Some(clear) = (**env).ExceptionClear {
                clear(env);
            }
            return;
        }
        let mid = get_method_id(env, class, method.as_ptr() as _, sig.as_ptr() as _);
        if !mid.is_null() {
            let jstr = new_string_utf(env, c_msg.as_ptr());
            if !jstr.is_null() {
                call_void_method(env, ACTIVITY, mid, jstr);
                if let Some(del) = (**env).DeleteLocalRef {
                    del(env, jstr);
                }
            }
        }
        if let Some(exc) = (**env).ExceptionCheck {
            if exc(env) != 0 {
                if let Some(clear) = (**env).ExceptionClear {
                    clear(env);
                }
            }
        }
        if let Some(del) = (**env).DeleteLocalRef {
            del(env, class);
        }
    }
}

/// Call `Activity.finish()` from Rust so the app actually returns to the launcher
/// on a clean Quit, instead of leaving a frozen/black GL surface behind.
pub fn finish_activity() {
    #[cfg(target_os = "android")]
    unsafe {
        use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
        let env = attach_jni_env();
        if env.is_null() || ACTIVITY.is_null() {
            return;
        }
        let Some(get_object_class) = (**env).GetObjectClass else { return };
        let Some(get_method_id) = (**env).GetMethodID else { return };
        let Some(call_void_method) = (**env).CallVoidMethod else { return };
        let class = get_object_class(env, ACTIVITY);
        if class.is_null() {
            // GetObjectClass() null leaves a pending JNI exception (OOM):
            // clear it so the next JNI call is not poisoned (ronda 3, O18).
            if let Some(clear) = (**env).ExceptionClear {
                clear(env);
            }
            return;
        }
        // android.app.Activity.finish()V
        let Ok(name) = std::ffi::CString::new("finish") else { return };
        let Ok(sig) = std::ffi::CString::new("()V") else { return };
        let mid = get_method_id(env, class, name.as_ptr() as _, sig.as_ptr() as _);
        if !mid.is_null() {
            call_void_method(env, ACTIVITY, mid);
        }
        if let Some(exc) = (**env).ExceptionCheck {
            if exc(env) != 0 {
                if let Some(clear) = (**env).ExceptionClear { clear(env); }
            }
        }
        if let Some(del) = (**env).DeleteLocalRef { del(env, class); }
    }
}

/// Target frame rate cap selectable in the Android Launcher and Video Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FpsLimit {
    #[serde(alias = "30", alias = "30fps")]
    Fps30,
    #[default]
    #[serde(alias = "60", alias = "60fps")]
    Fps60,
    #[serde(alias = "uncapped", alias = "max")]
    Unlimited,
}

static ACTIVE_FPS_LIMIT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);

pub fn set_active_fps_limit(limit: FpsLimit) {
    let code = match limit {
        FpsLimit::Fps30 => 0,
        FpsLimit::Fps60 => 1,
        FpsLimit::Unlimited => 2,
    };
    ACTIVE_FPS_LIMIT.store(code, std::sync::atomic::Ordering::Relaxed);
}

pub fn active_fps_limit() -> FpsLimit {
    match ACTIVE_FPS_LIMIT.load(std::sync::atomic::Ordering::Relaxed) {
        0 => FpsLimit::Fps30,
        2 => FpsLimit::Unlimited,
        _ => FpsLimit::Fps60,
    }
}

#[no_mangle]
pub extern "C" fn looking_glass_target_frame_us() -> u64 {
    active_fps_limit().target_frame_us()
}

static ANDROID_PAD_CONNECTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static ANDROID_PAD_BUTTONS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static ANDROID_PAD_AXES_L: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static ANDROID_PAD_AXES_R: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn Java_com_lookingglass_alice_MainActivity_nativeOnGamepad(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    connected: i32,
    buttons: i32,
    lt: i32,
    rt: i32,
    lx: i32,
    ly: i32,
    rx: i32,
    ry: i32,
) {
    use std::sync::atomic::Ordering::Relaxed;
    ANDROID_PAD_CONNECTED.store(connected != 0, Relaxed);
    if connected == 0 {
        // E1: a disconnect must not leave stale buttons/sticks/triggers
        // behind — Java also clears its copy, but the atomics are the
        // source of truth for read_gamepad(), so clear them here too.
        ANDROID_PAD_BUTTONS.store(0, Relaxed);
        ANDROID_PAD_AXES_L.store(0, Relaxed);
        ANDROID_PAD_AXES_R.store(0, Relaxed);
        return;
    }
    let btn16 = (buttons as u32) & 0xFFFF;
    let lt8 = (lt.clamp(0, 255) as u32) & 0xFF;
    let rt8 = (rt.clamp(0, 255) as u32) & 0xFF;
    ANDROID_PAD_BUTTONS.store(btn16 | (lt8 << 16) | (rt8 << 24), Relaxed);
    let lx16 = (lx.clamp(-32767, 32767) as i16 as u16) as u32;
    let ly16 = (ly.clamp(-32767, 32767) as i16 as u16) as u32;
    ANDROID_PAD_AXES_L.store(lx16 | (ly16 << 16), Relaxed);
    let rx16 = (rx.clamp(-32767, 32767) as i16 as u16) as u32;
    let ry16 = (ry.clamp(-32767, 32767) as i16 as u16) as u32;
    ANDROID_PAD_AXES_R.store(rx16 | (ry16 << 16), Relaxed);
}

pub fn read_gamepad() -> Option<(u16, u8, u8, i16, i16, i16, i16)> {
    use std::sync::atomic::Ordering::Relaxed;
    if !ANDROID_PAD_CONNECTED.load(Relaxed) {
        return None;
    }
    let packed_btn = ANDROID_PAD_BUTTONS.load(Relaxed);
    let packed_l = ANDROID_PAD_AXES_L.load(Relaxed);
    let packed_r = ANDROID_PAD_AXES_R.load(Relaxed);
    let buttons = (packed_btn & 0xFFFF) as u16;
    let lt = ((packed_btn >> 16) & 0xFF) as u8;
    let rt = ((packed_btn >> 24) & 0xFF) as u8;
    let lx = (packed_l & 0xFFFF) as u16 as i16;
    let ly = ((packed_l >> 16) & 0xFFFF) as u16 as i16;
    let rx = (packed_r & 0xFFFF) as u16 as i16;
    let ry = ((packed_r >> 16) & 0xFFFF) as u16 as i16;
    Some((buttons, lt, rt, lx, ly, rx, ry))
}

impl FpsLimit {
    pub const ALL: [Self; 3] = [Self::Fps30, Self::Fps60, Self::Unlimited];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fps30 => "30 FPS",
            Self::Fps60 => "60 FPS",
            Self::Unlimited => "Unlimited",
        }
    }

    pub fn next(self, delta: f32) -> Self {
        let index = Self::ALL.iter().position(|&p| p == self).unwrap_or(1) as i32;
        let step = if delta < 0. { -1 } else { 1 };
        Self::ALL[(index + step).rem_euclid(Self::ALL.len() as i32) as usize]
    }

    pub fn target_frame_us(self) -> u64 {
        match self {
            Self::Fps30 => 33_333,
            Self::Fps60 => 16_666,
            Self::Unlimited => 0,
        }
    }
}

/// Runtime rendering and frame-budget preset for desktop and mobile GPUs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PerformancePreset {
    #[default]
    Auto,
    Quality,
    Balanced,
    Performance,
}

thread_local! {
    static ACTIVE_PRESET: Cell<PerformancePreset> = const { Cell::new(PerformancePreset::Quality) };
}

pub fn set_active_preset(preset: PerformancePreset) {
    ACTIVE_PRESET.with(|p| p.set(preset.effective()));
}

pub fn active_preset() -> PerformancePreset {
    ACTIVE_PRESET.with(Cell::get)
}

impl PerformancePreset {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Quality, Self::Balanced, Self::Performance];

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Quality => "Quality",
            Self::Balanced => "Balanced",
            Self::Performance => "Performance",
        }
    }

    pub fn next(self, delta: f32) -> Self {
        let index = Self::ALL.iter().position(|&p| p == self).unwrap_or(0) as i32;
        let step = if delta < 0. { -1 } else { 1 };
        Self::ALL[(index + step).rem_euclid(Self::ALL.len() as i32) as usize]
    }

    pub fn effective(self) -> Self {
        match self {
            Self::Auto => {
                if is_android() {
                    Self::Balanced
                } else {
                    Self::Quality
                }
            }
            other => other,
        }
    }

    /// Screen-space geometric error threshold (pixels) for static prop LOD selection.
    pub fn detail_error_threshold(self) -> f32 {
        match self.effective() {
            Self::Quality | Self::Auto => 0.35,
            Self::Balanced => 0.65,
            Self::Performance => 1.15,
        }
    }

    pub fn lod_error_limit(self) -> f32 {
        self.detail_error_threshold()
    }

    pub fn lod_distance_scale(self) -> f32 {
        match self.effective() {
            Self::Quality | Self::Auto => 1.0,
            Self::Balanced => 0.8,
            Self::Performance => 0.6,
        }
    }

    /// Maximum dynamic point lights evaluated per draw pass after visibility culling.
    pub fn max_dynamic_lights(self) -> usize {
        match self.effective() {
            Self::Quality | Self::Auto => 8,
            Self::Balanced => 4,
            Self::Performance => 2,
        }
    }

    /// Skip the 24-ray rim sweep for player contact shadows on low-power mobile GPUs.
    pub fn fast_contact_shadow(self) -> bool {
        matches!(self.effective(), Self::Balanced | Self::Performance)
    }

    pub fn fast_contact_shadows(self) -> bool {
        self.fast_contact_shadow()
    }

    /// Maximum distance at which environmental steam/particle emitters are simulated and drawn.
    pub fn particle_cull_distance(self) -> f32 {
        match self.effective() {
            Self::Quality | Self::Auto => 3000.,
            Self::Balanced => 2200.,
            Self::Performance => 1500.,
        }
    }

    pub fn particle_cull_distance_sq(self) -> f32 {
        let d = self.particle_cull_distance();
        d * d
    }

    /// Avoid per-frame full-screen framebuffer copy on tile-based mobile GPUs; capture on demand.
    pub fn throttle_save_preview(self) -> bool {
        is_android() || matches!(self.effective(), Self::Balanced | Self::Performance)
    }

    pub fn save_preview_interval(self) -> u32 {
        match self.effective() {
            Self::Quality | Self::Auto if !is_android() => 1,
            Self::Balanced | Self::Quality | Self::Auto => 15,
            Self::Performance => 30,
        }
    }

    /// Maximum dimension for 3D world/actor textures on mobile GPUs before ETC2 compression.
    pub fn max_texture_size(self) -> u16 {
        if !is_android() {
            return 4096;
        }
        match self.effective() {
            Self::Quality | Self::Auto => 1024,
            Self::Balanced => 512,
            Self::Performance => 256,
        }
    }
}

pub fn etc2_cache_dir() -> Option<PathBuf> {
    if !is_android() {
        return None;
    }
    let dir = storage_root().join("cache").join("etc2_v1");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir)
}

pub fn is_android() -> bool {
    cfg!(target_os = "android")
        || std::env::var_os("LOOKING_GLASS_ANDROID_MODE")
            .is_some_and(|v| !v.is_empty() && v != "0")
}

/// Resolve the writable root directory for settings, logs and local saves.
/// Priority order (first existing/writable wins):
///   1. $LOOKING_GLASS_SETTINGS_DIR     (set by Java on every launch — canonical)
///   2. $LOOKING_GLASS_ANDROID_STORAGE  (legacy name, same value)
///   3. $LOOKING_GLASS_ANDROID_DIR      (older legacy name)
///   4. Android canonical external-files dir (getExternalFilesDir-equivalent paths)
///   5. app-internal data dir (getFilesDir equivalent)
///   6. ./private (desktop only; never used on Android)
pub fn storage_root() -> PathBuf {
    for key in [
        "LOOKING_GLASS_SETTINGS_DIR",
        "LOOKING_GLASS_ANDROID_STORAGE",
        "LOOKING_GLASS_ANDROID_DIR",
    ] {
        if let Some(dir) = std::env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
        {
            if fs::create_dir_all(&dir).is_ok() {
                return dir;
            }
        }
    }
    if cfg!(target_os = "android") {
        let package = PACKAGE_ID;
        let candidates: [PathBuf; 6] = [
            PathBuf::from(format!("/storage/emulated/0/Android/data/{package}/files")),
            PathBuf::from(format!("/sdcard/Android/data/{package}/files")),
            PathBuf::from(format!("/data/user/0/{package}/files")),
            PathBuf::from(format!("/data/data/{package}/files")),
            PathBuf::from("/storage/emulated/0/LookingGlass/private"),
            PathBuf::from("/sdcard/LookingGlass/private"),
        ];
        for path in candidates {
            if fs::create_dir_all(&path).is_ok() {
                return path;
            }
        }
        // Last-resort: app's internal storage (always writable on Android).
        let fallback = std::env::temp_dir().join("looking-glass");
        let _ = fs::create_dir_all(&fallback);
        return fallback;
    }
    PathBuf::from("private")
}

pub fn default_save_dir() -> PathBuf {
    storage_root().join("saves")
}

pub fn default_data_dir() -> PathBuf {
    let root = storage_root();
    // Prefer the remembered path written next to storage_root (set by remember_data_dir).
    let saved = fs::read_to_string(root.join("data-path.txt"))
        .or_else(|_| fs::read_to_string("private/data-path.txt"))
        .ok()
        .filter(|path| !path.trim().is_empty())
        .map(|path| PathBuf::from(path.trim()));
    let fallback = saved.unwrap_or_else(|| {
        if is_android() {
            // On Android the canonical game-data folder is <storage>/base.
            root.join("base")
        } else {
            PathBuf::from("alice_202106/Alice1/bin/base")
        }
    });
    resolve_data_dir(&fallback)
}

pub fn has_pk3_archives(dir: &Path) -> bool {
    fs::read_dir(dir).is_ok_and(|entries| {
        entries.filter_map(|e| e.ok()).any(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pk3"))
        })
    })
}

/// Retail PK3 archives the game needs (same set the Windows setup validates).
/// `pak4_english.pk3` is the language pack; any `pak4*.pk3` satisfies that slot.
/// `pak5_mod.pk3` is NOT here: it is our own HD-texture pack, not a retail
/// file, and the engine runs fine without it — its textures only override
/// the retail ones (see `Assets::open_with_mods`). Requiring it for START
/// blocked players who only have the retail discs, so it is optional (E29);
/// see [`OPTIONAL_PACKS`] and [`missing_optional_packs`].
pub const REQUIRED_PACKS: [&str; 5] = [
    "pak0.pk3",
    "pak1_large.pk3",
    "pak2.pk3",
    "pak3.pk3",
    "pak4_english.pk3",
];

/// Packs that improve the game but are not needed to start it.
pub const OPTIONAL_PACKS: [&str; 1] = ["pak5_mod.pk3"];

/// A file name as the player may have it on disk ("pak0 (1).pk3" from a
/// Windows duplicate copy) reduced to the name the game expects (E14):
/// the " (n)" duplicate suffix is dropped before comparing.
fn pack_key(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let Some(stem) = lower.strip_suffix(".pk3") else {
        return lower;
    };
    let mut stem = stem;
    // Drop one trailing " (n)" duplicate suffix, e.g. "pak0 (1)" -> "pak0".
    if let Some(open) = stem.rfind(" (") {
        // stem[open+2..] is like "1)": the digits sit between " (" and ")".
        if stem.ends_with(')') {
            let inner = &stem[open + 2..stem.len() - 1];
            if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit()) {
                stem = &stem[..open];
            }
        }
    }
    format!("{stem}.pk3")
}

/// Names from [`REQUIRED_PACKS`] that are not present in `dir` (case-insensitive).
pub fn missing_required_packs(dir: &Path) -> Vec<&'static str> {
    let present: Vec<String> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.file_name().to_str().map(|n| pack_key(n)))
                .collect::<Vec<String>>()
        })
        .unwrap_or_default();
    REQUIRED_PACKS
        .iter()
        .copied()
        .filter(|required| {
            if required.starts_with("pak4_") {
                !present
                    .iter()
                    .any(|name| name.starts_with("pak4") && name.ends_with(".pk3"))
            } else {
                !present.iter().any(|name| name.as_str() == *required)
            }
        })
        .collect()
}

/// Names from [`OPTIONAL_PACKS`] that are not present in `dir`.
/// Used only for the launcher warning — never blocks START.
pub fn missing_optional_packs(dir: &Path) -> Vec<&'static str> {
    let present: Vec<String> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.file_name().to_str().map(|n| pack_key(n)))
                .collect::<Vec<String>>()
        })
        .unwrap_or_default();
    OPTIONAL_PACKS
        .iter()
        .copied()
        .filter(|required| !present.iter().any(|name| name.as_str() == *required))
        .collect()
}

fn missing_packs_message(missing: &[&str]) -> String {
    // El hueco de idioma acepta cualquier `pak4*.pk3`, asi que el mensaje
    // debe pedir el paquete del idioma activo, no siempre el ingles.
    let shown: Vec<&str> = missing
        .iter()
        .map(|name| {
            if *name == "pak4_english.pk3" && i18n::is_es() {
                "pak4_spanish.pk3"
            } else {
                name
            }
        })
        .collect();
    format!(
        "Missing game files: {}. Use Choose Game Folder or Select PK3 / ZIP.",
        shown.join(", ")
    )
}

// E12 (v0.32.0.24): el estado "listo" se calcula en una funcion para
// poder recalcularlo tras cada importacion. Antes se capturaba una
// sola vez al arrancar: si el usuario importaba datos durante la
// sesion, tras pulsar Actualizaciones el estado volvia al texto de
// arranque aunque la pildora ya dijera "Datos del juego listos".
fn ready_status_for(initial: &Path, root: &Path) -> String {
    let dir = resolve_data_dir(initial);
    let missing = missing_required_packs(&dir);
    if has_pk3_archives(&dir) && missing.is_empty() {
        // E29: pak5_mod.pk3 (our HD textures) is optional for START; when
        // it is missing the game still runs, with the retail textures —
        // say so instead of silently losing the HD pack.
        let hd_note = if missing_optional_packs(&dir).is_empty() {
            String::new()
        } else {
            i18n::pick3(
                " (HD textures missing: pak5_mod.pk3 not found — the game runs with standard textures.)".into(),
                " (Нет HD-текстур: pak5_mod.pk3 не найден — игра запустится со стандартными текстурами.)".into(),
                " (Sin texturas HD: falta pak5_mod.pk3; el juego arranca con las texturas normales.)".into(),
            )
        };
        format!(
            "Game data ready in {}. Select FPS / Preset and tap START GAME.{hd_note}",
            dir.display()
        )
    } else if has_pk3_archives(&dir) {
        missing_packs_message(&missing)
    } else {
        format!(
            "Select your game folder or PK3 archive to copy into {}",
            root.join("base").display()
        )
    }
}

/// Resolve the game folder, require the complete PK3 set and mount it.
/// Returns a user-facing message instead of starting with an incomplete install.
fn open_ready_assets(initial: &Path, root: &Path) -> std::result::Result<Assets, String> {
    let resolved = resolve_data_dir(initial);
    let missing = missing_required_packs(&resolved);
    if !missing.is_empty() {
        return Err(missing_packs_message(&missing));
    }
    // Create <storage>/mods/ if missing and layer any pk3s there on top of base.
    let mods_dir = root.join("mods");
    let _ = std::fs::create_dir_all(&mods_dir);
    match crate::assets::Assets::open_with_mods(&resolved, Some(&mods_dir)) {
        Ok(assets) => {
            remember_data_dir(root, &resolved);
            Ok(assets)
        }
        Err(e) => Err(format!(
            "Cannot open game files in {}: {e:#}",
            resolved.display()
        )),
    }
}

/// Collapse repeated sentences in a launcher status line so nothing is
/// lost when the panel only shows a few lines (E13, v0.32.0.24): with 3+
/// duplicate warnings the tail of the queue used to be cut off. Identical
/// sentences become one line with a count, e.g. "… se guardó la primera
/// copia. (×2)". Split on ". " only (a dot before a space that is not
/// part of "..."), so file names ("pak0.pk3") and ellipses survive.
fn summarize_status(text: &str) -> String {
    let mut sentences: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut prev = '\0';
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        cur.push(c);
        if c == '.' && prev != '.' && chars.peek() == Some(&' ') {
            sentences.push(std::mem::take(&mut cur));
            chars.next(); // consume the separating space
            prev = ' ';
            continue;
        }
        prev = c;
    }
    if !cur.trim().is_empty() {
        sentences.push(cur);
    }
    let mut seen: Vec<(String, usize)> = Vec::new();
    for s in sentences {
        let s = s.trim().to_owned();
        if s.is_empty() {
            continue;
        }
        if let Some(entry) = seen.iter_mut().find(|(t, _)| *t == s) {
            entry.1 += 1;
        } else {
            seen.push((s, 1));
        }
    }
    seen.iter()
        .map(|(s, n)| {
            if *n > 1 {
                format!("{s} (×{n})")
            } else {
                s.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Greedy word wrap for the launcher status line (no font metrics needed).
fn wrap_status(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > max_chars {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Inspect a directory or its standard `base` / `Alice1/bin/base` children for PK3 archives.
pub fn find_pk3_dir(root: &Path) -> Option<PathBuf> {
    for suffix in ["", "base", "bin/base", "Alice1/bin/base", "game-data/Alice1/bin/base"] {
        let candidate = if suffix.is_empty() {
            root.to_path_buf()
        } else {
            root.join(suffix)
        };
        if has_pk3_archives(&candidate) {
            return Some(candidate);
        }
    }
    None
}

pub fn candidate_data_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(env_dir) = std::env::var_os("LOOKING_GLASS_DATA")
        .or_else(|| std::env::var_os("LOOKING_GLASS_DATA_DIR"))
        .filter(|s| !s.is_empty())
    {
        dirs.push(PathBuf::from(env_dir));
    }
    for pointer in [root.join("data-path.txt"), PathBuf::from("private/data-path.txt")] {
        if let Ok(saved) = fs::read_to_string(pointer) {
            let trimmed = saved.trim();
            if !trimmed.is_empty() {
                dirs.push(PathBuf::from(trimmed));
            }
        }
    }
    dirs.push(root.join("base"));
    dirs.push(root.join("game-data/Alice1/bin/base"));
    dirs.push(root.join("Alice1/bin/base"));
    if is_android() {
        let legacy_android: [PathBuf; 12] = [
            PathBuf::from(format!("/storage/emulated/0/Android/data/{PACKAGE_ID}/files/base")),
            PathBuf::from(format!("/sdcard/Android/data/{PACKAGE_ID}/files/base")),
            PathBuf::from("/storage/emulated/0/LookingGlass/base"),
            PathBuf::from("/storage/emulated/0/LookingGlass"),
            PathBuf::from("/storage/emulated/0/Alice1/bin/base"),
            PathBuf::from("/storage/emulated/0/Download/LookingGlass/base"),
            PathBuf::from("/storage/emulated/0/Download/Alice1/bin/base"),
            PathBuf::from("/sdcard/LookingGlass/base"),
            PathBuf::from("/sdcard/LookingGlass"),
            PathBuf::from("/sdcard/Alice1/bin/base"),
            PathBuf::from(format!("/data/user/0/{PACKAGE_ID}/files/base")),
            PathBuf::from(format!("/data/data/{PACKAGE_ID}/files/base")),
        ];
        for path in legacy_android {
            dirs.push(path);
        }
    }
    dirs.push(PathBuf::from("alice_202106/Alice1/bin/base"));
    dirs.push(PathBuf::from("base"));
    dirs
}

pub fn resolve_data_dir(configured: &Path) -> PathBuf {
    // Prefer a folder that holds the complete PK3 set; otherwise remember the first
    // partial one so the launcher can report exactly which packs are missing.
    let mut first_partial = None;
    if let Some(found) = find_pk3_dir(configured) {
        if missing_required_packs(&found).is_empty() {
            return found;
        }
        first_partial = Some(found);
    }
    let root = storage_root();
    for candidate in candidate_data_dirs(&root) {
        if let Some(found) = find_pk3_dir(&candidate) {
            if missing_required_packs(&found).is_empty() {
                return found;
            }
            if first_partial.is_none() {
                first_partial = Some(found);
            }
        }
    }
    if let Some(found) = first_partial {
        return found;
    }
    if is_android() {
        prepare_directories(&root);
        return root.join("base");
    }
    configured.to_path_buf()
}

pub fn remember_data_dir(root: &Path, data_dir: &Path) {
    if fs::create_dir_all(root).is_ok() {
        let _ = fs::write(
            root.join("data-path.txt"),
            format!("{}\n", data_dir.display()),
        );
    }
}

pub fn prepare_directories(root: &Path) {
    let base = root.join("base");
    let saves = root.join("saves");
    let mods = root.join("mods");
    let _ = fs::create_dir_all(&base);
    let _ = fs::create_dir_all(&saves);
    let _ = fs::create_dir_all(&mods);

    // Best-effort migration of saves / pk3s / config files from legacy storage
    // locations into the canonical root. Runs every launch but never overwrites
    // existing files and never deletes anything from the source — it only fills
    // in what is missing, so it is safe across upgrades.
    if is_android() {
        migrate_legacy_user_data(root);
    }

    let readme = base.join("PLACE_PK3_FILES_HERE.txt");
    if !readme.exists() {
        let _ = fs::write(
            readme,
            "Looking Glass (Android)\n\
             Copy your compatible American McGee's Alice (2011) PK3 files into this folder:\n\
             - pak0.pk3\n\
             - pak1_large.pk3\n\
             - pak2.pk3\n\
             - pak3.pk3\n\
             - pak4_english.pk3\n\
             - pak5_mod.pk3\n",
        );
    }
}

/// Copy any saves/, *.pk3 and top-level config files from legacy locations into
/// `root`. Safe to call repeatedly.
fn migrate_legacy_user_data(root: &Path) {
    let canon_base = root.join("base");
    let canon_saves = root.join("saves");
    let _ = fs::create_dir_all(&canon_base);
    let _ = fs::create_dir_all(&canon_saves);

    let legacy_roots: &[&str] = &[
        "/storage/emulated/0/LookingGlass/private",
        "/sdcard/LookingGlass/private",
        "/storage/emulated/0/LookingGlass",
        "/sdcard/LookingGlass",
    ];
    let package = PACKAGE_ID;
    let internal_paths = [
        format!("/data/user/0/{package}/files"),
        format!("/data/data/{package}/files"),
    ];

    let mut all_paths: Vec<PathBuf> = legacy_roots.iter().map(PathBuf::from).collect();
    for p in internal_paths {
        let pb = PathBuf::from(p);
        if pb != root {
            all_paths.push(pb);
        }
    }
    // The Rust-side old fallback was `./private` when CWD was the app's home.
    let cwd_private = std::env::current_dir().ok().map(|c| c.join("private"));
    if let Some(p) = cwd_private {
        if p != root {
            all_paths.push(p);
        }
    }

    for legacy in all_paths {
        if !legacy.is_dir() {
            continue;
        }
        // PK3 candidates: <legacy>/, <legacy>/base/, <legacy>/Alice1/bin/base/
        for sub in ["", "base", "Alice1/bin/base"] {
            let dir = if sub.is_empty() {
                legacy.clone()
            } else {
                legacy.join(sub)
            };
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if !p.is_file() {
                        continue;
                    }
                    let name_lower = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|s| s.to_ascii_lowercase())
                        .unwrap_or_default();
                    if name_lower.ends_with(".pk3") {
                        let dest = canon_base.join(p.file_name().unwrap());
                        if !dest.exists() {
                            let _ = fs::copy(&p, &dest);
                        }
                    }
                }
            }
        }
        // Migrate saves/ tree
        let legacy_saves = legacy.join("saves");
        if legacy_saves.is_dir() {
            copy_dir_missing(&legacy_saves, &canon_saves);
        }
        // Top-level config files
        if let Ok(entries) = fs::read_dir(&legacy) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                let name = match p.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n.to_string(),
                    None => continue,
                };
                if name == "data-path.txt"
                    || name.ends_with(".cfg")
                    || name.ends_with(".json")
                    || name == "crash.log"
                {
                    let dest = root.join(&name);
                    if !dest.exists() {
                        let _ = fs::copy(&p, &dest);
                    }
                }
            }
        }
    }
}

fn copy_dir_missing(src: &Path, dst: &Path) {
    let _ = fs::create_dir_all(dst);
    let Ok(entries) = fs::read_dir(src) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        let out = dst.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir_missing(&p, &out);
        } else if p.is_file() && !out.exists() {
            let _ = fs::copy(&p, &out);
        }
    }
}

#[cfg(target_os = "android")]
fn call_activity_void(method_name: &str) -> bool {
    unsafe {
        use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
        let env = attach_jni_env();
        if env.is_null() || ACTIVITY.is_null() {
            return false;
        }
        let Some(get_object_class) = (**env).GetObjectClass else {
            return false;
        };
        let Some(get_method_id) = (**env).GetMethodID else {
            return false;
        };
        let Some(call_void_method) = (**env).CallVoidMethod else {
            return false;
        };
        let Ok(method) = std::ffi::CString::new(method_name) else {
            return false;
        };
        let Ok(sig) = std::ffi::CString::new("()V") else {
            return false;
        };
        let class = get_object_class(env, ACTIVITY);
        if class.is_null() {
            return false;
        }
        let mid = get_method_id(env, class, method.as_ptr() as _, sig.as_ptr() as _);
        if mid.is_null() {
            if let Some(clear) = (**env).ExceptionClear {
                clear(env);
            }
            if let Some(del) = (**env).DeleteLocalRef {
                del(env, class);
            }
            return false;
        }
        call_void_method(env, ACTIVITY, mid);
        let mut ok = true;
        if let Some(exc) = (**env).ExceptionCheck {
            if exc(env) != 0 {
                if let Some(clear) = (**env).ExceptionClear {
                    clear(env);
                }
                ok = false;
            }
        }
        if let Some(del) = (**env).DeleteLocalRef {
            del(env, class);
        }
        ok
    }
}

#[cfg(not(target_os = "android"))]
fn call_activity_void(_method_name: &str) -> bool {
    false
}

/// Trigger Android's native system folder chooser (`Intent.ACTION_OPEN_DOCUMENT_TREE`),
/// which copies all `.pk3` files from the chosen game folder into `<storage>/base/`.
pub fn open_system_folder_picker() -> bool {
    call_activity_void("openFolderPicker")
}

/// Trigger Android's native system file chooser (`Intent.ACTION_OPEN_DOCUMENT`),
/// allowing the user to select `.pk3` files or a `.zip` archive to copy into `<storage>/base/`.
pub fn open_system_file_picker() -> bool {
    call_activity_void("openFilePicker")
}


/// Show the localized Startup Credits & Links window (`MainActivity.showCreditsDialog()`).
pub fn show_credits_dialog() -> bool {
    call_activity_void("showCreditsDialog")
}

/// Ask the activity to drop the render buffer from the sharp launcher size to the
/// game buffer (`MainActivity.enterGameRenderMode()`). The short side of the game
/// buffer is preset-aware and handed to the activity through
/// `render_short_side.txt` so weaker GPUs can render fewer pixels.
/// Returns `true` when the call was made.
pub fn enter_game_render_mode() -> bool {
    let short_side = match active_preset().effective() {
        PerformancePreset::Balanced => 480,
        PerformancePreset::Performance => 400,
        PerformancePreset::Quality | PerformancePreset::Auto => 540,
    };
    if is_android() {
        let root = storage_root();
        let _ = std::fs::create_dir_all(&root);
        let _ = std::fs::write(root.join("render_short_side.txt"), short_side.to_string());
    }
    call_activity_void("enterGameRenderMode")
}

/// Open our own updates window (`MainActivity.checkForUpdates()`).
/// No network check against the upstream repo: the dialog only shows the
/// installed version of this variation and where its own updates come from.
pub fn check_for_updates() -> bool {
    call_activity_void("checkForUpdates")
}

#[cfg(target_os = "android")]
fn call_activity_with_string(method_name: &str, arg: &str) -> bool {
    unsafe {
        use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
        let env = attach_jni_env();
        if env.is_null() || ACTIVITY.is_null() {
            return false;
        }
        let Some(get_object_class) = (**env).GetObjectClass else {
            return false;
        };
        let Some(get_method_id) = (**env).GetMethodID else {
            return false;
        };
        let Some(call_void_method) = (**env).CallVoidMethod else {
            return false;
        };
        let Some(new_string_utf) = (**env).NewStringUTF else {
            return false;
        };
        let Ok(method) = std::ffi::CString::new(method_name) else {
            return false;
        };
        let Ok(sig) = std::ffi::CString::new("(Ljava/lang/String;)V") else {
            return false;
        };
        let Ok(c_arg) = std::ffi::CString::new(arg) else {
            return false;
        };
        let class = get_object_class(env, ACTIVITY);
        if class.is_null() {
            return false;
        }
        let mid = get_method_id(env, class, method.as_ptr() as _, sig.as_ptr() as _);
        if mid.is_null() {
            if let Some(clear) = (**env).ExceptionClear {
                clear(env);
            }
            if let Some(del) = (**env).DeleteLocalRef {
                del(env, class);
            }
            return false;
        }
        let jstr = new_string_utf(env, c_arg.as_ptr());
        if jstr.is_null() {
            if let Some(clear) = (**env).ExceptionClear {
                clear(env);
            }
            if let Some(del) = (**env).DeleteLocalRef {
                del(env, class);
            }
            return false;
        }
        call_void_method(env, ACTIVITY, mid, jstr);
        let mut ok = true;
        if let Some(exc) = (**env).ExceptionCheck {
            if exc(env) != 0 {
                if let Some(clear) = (**env).ExceptionClear {
                    clear(env);
                }
                ok = false;
            }
        }
        if let Some(del) = (**env).DeleteLocalRef {
            del(env, jstr);
            del(env, class);
        }
        ok
    }
}

#[cfg(not(target_os = "android"))]
fn call_activity_with_string(_method_name: &str, _arg: &str) -> bool {
    false
}

/// Change the launcher language from the panel (`MainActivity.setLauncherLanguage`):
/// it persists in SharedPreferences and updates `LOOKING_GLASS_ANDROID_LANG`, so the
/// panel re-localizes on the next frame. JNI can call the private Java method.
pub fn set_launcher_language(code: &str) -> bool {
    call_activity_with_string("setLauncherLanguage", code)
}

/// System font for the language row only: its labels ("Русский", "Español") need
/// non-ASCII glyphs even in English mode, where `i18n::launcher_font()` is None.
/// Same candidates as `i18n.rs`; loaded once.
fn lang_row_font() -> Option<macroquad::text::Font> {
    use std::sync::OnceLock;
    static FONT: OnceLock<Option<macroquad::text::Font>> = OnceLock::new();
    FONT.get_or_init(|| {
        for path in [
            "/system/fonts/Roboto-Regular.ttf",
            "/system/fonts/NotoSans-Regular.ttf",
            "/system/fonts/DroidSans.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(font) = macroquad::text::load_ttf_font_from_bytes(&bytes) {
                    return Some(font);
                }
            }
        }
        None
    })
    .clone()
}

/// `draw_text_fit` with an explicit font (mirrors it line by line).
fn draw_text_fit_with_font(
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    max_w: f32,
    color: Color,
    font: Option<&macroquad::text::Font>,
) {
    let text = i18n::localize(text);
    let mut fs = size.round().max(8.);
    let width = measure_text(&text, font, fs as u16, 1.0).width;
    if width > max_w && width > 0. {
        fs = (fs * max_w / width).floor().max(8.);
    }
    draw_text_ex(
        &text,
        x,
        y,
        TextParams {
            font,
            font_size: fs as u16,
            font_scale: 1.0,
            color,
            ..Default::default()
        },
    );
}

fn collect_pk3_and_zip_files(
    dir: &Path,
    depth: usize,
    pk3_out: &mut Vec<PathBuf>,
    zip_out: &mut Vec<PathBuf>,
) {
    if depth > 5 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            subdirs.push(path);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if ext.eq_ignore_ascii_case("pk3") {
                pk3_out.push(path);
            } else if ext.eq_ignore_ascii_case("zip") {
                zip_out.push(path);
            }
        }
    }
    subdirs.sort();
    for sub in subdirs {
        collect_pk3_and_zip_files(&sub, depth + 1, pk3_out, zip_out);
    }
}

/// E13/E31: a hostile or damaged ZIP must not fill the disk. The full
/// retail set is ~1.5 GiB, so 4 GiB total / 2 GiB per file leaves ample
/// headroom while still stopping a zip-bomb.
pub const MAX_ZIP_TOTAL_BYTES: u64 = 4 * 1024 * 1024 * 1024;
pub const MAX_PK3_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// Warnings from the last import (e.g. the same .pk3 found in two folders).
/// Kept in a static because `import_game_dir` returns only a count; the
/// launcher drains them with [`take_import_warnings`] to show in the status.
static IMPORT_WARNINGS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn warn_import(msg: String) {
    if let Ok(mut w) = IMPORT_WARNINGS.lock() {
        w.push(msg);
    }
}

pub fn take_import_warnings() -> Vec<String> {
    IMPORT_WARNINGS
        .lock()
        .map(|mut w| std::mem::take(&mut *w))
        .unwrap_or_default()
}

/// The file name the game expects for `name` (E14): a Windows duplicate
/// suffix ("pak0 (1).pk3") becomes the required name ("pak0.pk3"), a
/// language pack keeps its own name with the suffix stripped, anything
/// else keeps its name unchanged.
fn canonical_pack_name(name: &str) -> String {
    let key = pack_key(name);
    if let Some(req) = REQUIRED_PACKS.iter().find(|r| **r == key) {
        return (*req).to_owned();
    }
    if key.starts_with("pak4") && key.ends_with(".pk3") {
        return key;
    }
    name.to_owned()
}

/// Copy `src` to `dest` via a `.part` file; on any failure the `.part`
/// is removed so a half-copied pack never stays behind (E13).
fn copy_file_atomic(src: &Path, dest: &Path) -> Result<()> {
    let tmp = dest.with_extension(format!(
        "{}.part",
        dest.extension().and_then(|e| e.to_str()).unwrap_or("pk3")
    ));
    let res: Result<()> = (|| {
        // Tope tambien para el .pk3 suelto (v0.32.0.27): sin esto un
        // archivo enorme se copiaba entero sin limite.
        if fs::metadata(src)?.len() > MAX_PK3_BYTES {
            anyhow::bail!("pack too large");
        }
        fs::copy(src, &tmp)?;
        let _ = fs::remove_file(dest);
        fs::rename(&tmp, dest)?;
        Ok(())
    })();
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}

fn extract_pk3_from_zip(zip_path: &Path, dest_base: &Path) -> Result<usize> {
    let zip_name = zip_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("archive.zip")
        .to_owned();
    // Localized on purpose (E13): the `zip` crate's own error text is
    // English, and it must never reach the launcher in Spanish mode.
    let bad_zip = || {
        i18n::pick3(
            format!("Cannot read {zip_name} as a ZIP archive. It may be damaged or use unsupported compression."),
            format!("Не удаётся прочитать {zip_name} как ZIP-архив. Возможно, он повреждён или использует неподдерживаемое сжатие."),
            format!("No se puede leer {zip_name} como archivo ZIP. Puede estar dañado o usar una compresión no compatible."),
        )
    };
    let file = fs::File::open(zip_path).map_err(|_| anyhow::Error::msg(bad_zip()))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|_| anyhow::Error::msg(bad_zip()))?;
    fs::create_dir_all(dest_base)?;
    // Pass 1 — validate BEFORE writing anything (Java parity, E13):
    // only Stored/Deflate (the only methods this `zip` build supports),
    // declared sizes within the caps, total within the cap, no duplicate
    // basenames (first copy wins, with a warning).
    let mut planned: Vec<(usize, String, u64)> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut total: u64 = 0;
    // Names up front: if an entry cannot even be opened (unsupported
    // method), we still want its name in the error message.
    let entry_names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    for i in 0..archive.len() {
        let entry_name = entry_names.get(i).cloned();
        let entry = archive.by_index(i).map_err(|_| {
            // The `zip` crate refuses to open entries with an unsupported
            // method, so name the entry here instead of a bare "bad ZIP".
            if let Some(name) = &entry_name {
                anyhow::Error::msg(i18n::pick3(
                    format!("{name} in {zip_name} uses unsupported compression. Re-pack the ZIP with Deflate/Store or select the .pk3 files directly."),
                    format!("{name} в {zip_name} использует неподдерживаемое сжатие. Перепакуйте ZIP с Deflate/Store или выберите файлы .pk3 напрямую."),
                    format!("{name} en {zip_name} usa una compresión no compatible. Reempaqueta el ZIP con Deflate/Store o elige los .pk3 directamente."),
                ))
            } else {
                anyhow::Error::msg(bad_zip())
            }
        })?;
        if entry.is_dir() {
            continue;
        }
        let Some(name) = Path::new(entry.name())
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        if !name.to_ascii_lowercase().ends_with(".pk3") {
            continue;
        }
        if !matches!(
            entry.compression(),
            zip::CompressionMethod::Stored | zip::CompressionMethod::Deflated
        ) {
            return Err(anyhow::Error::msg(i18n::pick3(
                format!("{name} in {zip_name} uses unsupported compression (method {:?}). Re-pack the ZIP with Deflate/Store or select the .pk3 files directly.", entry.compression()),
                format!("{name} в {zip_name} использует неподдерживаемое сжатие (метод {:?}). Перепакуйте ZIP с Deflate/Store или выберите файлы .pk3 напрямую.", entry.compression()),
                format!("{name} en {zip_name} usa una compresión no compatible (método {:?}). Reempaqueta el ZIP con Deflate/Store o elige los .pk3 directamente.", entry.compression()),
            )));
        }
        let size = entry.size();
        if size > MAX_PK3_BYTES {
            return Err(anyhow::Error::msg(i18n::pick3(
                format!("{name} in {zip_name} is too large ({size} bytes)."),
                format!("{name} в {zip_name} слишком большой ({size} байт)."),
                format!("{name} en {zip_name} es demasiado grande ({size} bytes)."),
            )));
        }
        total = total.saturating_add(size);
        if total > MAX_ZIP_TOTAL_BYTES {
            return Err(anyhow::Error::msg(i18n::pick3(
                format!("{zip_name} is too large (over 4 GiB of .pk3 data)."),
                format!("{zip_name} слишком большой (больше 4 ГиБ данных .pk3)."),
                format!("{zip_name} es demasiado grande (más de 4 GiB de datos .pk3)."),
            )));
        }
        let canon = canonical_pack_name(&name);
        if !seen.insert(canon.to_ascii_lowercase()) {
            warn_import(i18n::pick3(
                format!("{canon} appears twice in {zip_name}; kept the first copy."),
                format!("{canon} дважды встречается в {zip_name}; сохранена первая копия."),
                format!("{canon} aparece dos veces en {zip_name}; se guardó la primera copia."),
            ));
            continue;
        }
        planned.push((i, canon, size));
    }
    // Pass 2 — extract, verifying the bytes actually written.
    let mut extracted = 0usize;
    for (i, canon, expected) in planned {
        let mut entry = archive
            .by_index(i)
            .map_err(|_| anyhow::Error::msg(bad_zip()))?;
        let dest = dest_base.join(&canon);
        let tmp = dest_base.join(format!("{canon}.part"));
        enum Fail {
            Size,
            Other,
        }
        let res: std::result::Result<u64, Fail> = (|| {
            let mut out = fs::File::create(&tmp).map_err(|_| Fail::Other)?;
            // Limite DURANTE la escritura (v0.32.0.27): un ZIP danado
            // cuyo stream produzca mas de lo declarado no debe llenar
            // el disco antes de que salte la comprobacion de tamano.
            let n = std::io::copy(
                &mut std::io::Read::take(&mut entry, expected + 1),
                &mut out,
            )
            .map_err(|_| Fail::Other)?;
            drop(out);
            if n != expected {
                return Err(Fail::Size);
            }
            fs::rename(&tmp, &dest).map_err(|_| Fail::Other)?;
            Ok(n)
        })();
        match res {
            Ok(_) => extracted += 1,
            Err(fail) => {
                let _ = fs::remove_file(&tmp);
                return Err(anyhow::Error::msg(match fail {
                    Fail::Size => i18n::pick3(
                        format!("{canon} in {zip_name} is incomplete ({expected} bytes expected). The archive may be damaged."),
                        format!("{canon} в {zip_name} неполный (ожидалось {expected} байт). Возможно, архив повреждён."),
                        format!("{canon} en {zip_name} está incompleto (se esperaban {expected} bytes). El archivo puede estar dañado."),
                    ),
                    Fail::Other => i18n::pick3(
                        format!("Cannot unpack {canon} from {zip_name}. The archive may be damaged."),
                        format!("Не удаётся распаковать {canon} из {zip_name}. Возможно, архив повреждён."),
                        format!("No se puede extraer {canon} de {zip_name}. El archivo puede estar dañado."),
                    ),
                }));
            }
        }
    }
    Ok(extracted)
}

/// Copy `.pk3` archives from a user-selected game folder, `.pk3` file, or `.zip` archive
/// into `dest_base` (typically `<storage>/base`). Returns the number of `.pk3` files copied.
pub fn import_game_dir(source: &Path, dest_base: &Path) -> Result<usize> {
    fs::create_dir_all(dest_base)?;
    let canonical_dest = dest_base.canonicalize().ok();
    if source.is_file() {
        let Some(ext) = source.extension().and_then(|e| e.to_str()) else {
            anyhow::bail!("Unsupported file: {}", source.display());
        };
        if ext.eq_ignore_ascii_case("pk3") {
            let Some(name) = source.file_name().and_then(|n| n.to_str()) else {
                anyhow::bail!("Invalid PK3 file name");
            };
            // E14: "pak0 (1).pk3" is stored as the required "pak0.pk3".
            let target = dest_base.join(canonical_pack_name(name));
            if source.canonicalize().ok() != target.canonicalize().ok() {
                copy_file_atomic(source, &target)?;
            }
            return Ok(1);
        } else if ext.eq_ignore_ascii_case("zip") {
            let count = extract_pk3_from_zip(source, dest_base)?;
            if count == 0 {
                anyhow::bail!("Archive {} does not contain any .pk3 files", source.display());
            }
            return Ok(count);
        }
        anyhow::bail!("Expected a folder, .pk3 file, or .zip archive");
    }

    if !source.is_dir() {
        anyhow::bail!("Folder does not exist: {}", source.display());
    }

    let mut pk3_files = Vec::new();
    let mut zip_files = Vec::new();
    if let Some(pk3_dir) = find_pk3_dir(source) {
        collect_pk3_and_zip_files(&pk3_dir, 0, &mut pk3_files, &mut zip_files);
    } else {
        collect_pk3_and_zip_files(source, 0, &mut pk3_files, &mut zip_files);
    }
    pk3_files.sort();
    pk3_files.dedup();

    let mut copied = 0usize;
    // E31: the same .pk3 in two subfolders used to overwrite silently;
    // keep the first copy and warn (the launcher shows the warning).
    let mut seen_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for pk3 in &pk3_files {
        let Some(name) = pk3.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let canon = canonical_pack_name(name);
        if !seen_names.insert(canon.to_ascii_lowercase()) {
            warn_import(i18n::pick3(
                format!("{canon} appears in two folders; kept the first copy."),
                format!("{canon} встречается в двух папках; сохранена первая копия."),
                format!("{canon} aparece en dos carpetas; se guardó la primera copia."),
            ));
            continue;
        }
        if let (Some(src_parent), Some(dst)) = (
            pk3.parent().and_then(|p| p.canonicalize().ok()),
            canonical_dest.as_ref(),
        ) {
            if &src_parent == dst {
                copied += 1;
                continue;
            }
        }
        let target = dest_base.join(&canon);
        copy_file_atomic(pk3, &target)?;
        copied += 1;
    }

    // E11 (v0.32.0.24): si habia .pk3 sueltos los ZIP ni se miraban y la
    // importacion reportaba exito; luego INICIAR fallaba sin mencionar el
    // ZIP saltado. Avisar (la advertencia llega al estado del launcher
    // por take_import_warnings, igual que los duplicados).
    if copied > 0 && !zip_files.is_empty() {
        let names: Vec<String> = zip_files
            .iter()
            .filter_map(|z| z.file_name().and_then(|n| n.to_str()).map(str::to_owned))
            .collect();
        warn_import(i18n::pick3(
            format!(
                "Skipped unreviewed .zip archive(s) in the folder (loose .pk3 files were present, so the archives were not checked): {}.",
                names.join(", ")
            ),
            format!(
                "Пропущен непроверенный ZIP-архив(ы) в папке (были отдельные файлы .pk3, и архивы не проверялись): {}.",
                names.join(", ")
            ),
            format!(
                "Archivo(s) .zip sin revisar en la carpeta (había archivos .pk3 sueltos y no se miraron): {}.",
                names.join(", ")
            ),
        ));
    }

    if copied == 0 {
        // Surface the first ZIP error instead of swallowing it (E13):
        // a corrupt archive should say so, not "no .pk3 found".
        let mut first_err: Option<anyhow::Error> = None;
        for zip_path in &zip_files {
            match extract_pk3_from_zip(zip_path, dest_base) {
                Ok(n) => copied += n,
                Err(e) => {
                    if first_err.is_none() {
                        first_err = Some(e);
                    }
                }
            }
        }
        if copied == 0 {
            if let Some(e) = first_err {
                return Err(e);
            }
        }
    }

    if copied == 0 {
        anyhow::bail!("No .pk3 archives found in {}", source.display());
    }
    Ok(copied)
}

fn read_import_status(root: &Path) -> Option<(String, String)> {
    let text = fs::read_to_string(root.join("import-status.txt")).ok()?;
    let mut lines = text.lines();
    let first = lines.next()?.trim();
    let state = first.strip_prefix("STATE:")?.trim().to_string();
    let msg = lines.collect::<Vec<_>>().join(" ").trim().to_string();
    Some((state, msg))
}

fn clear_import_status(root: &Path) {
    let _ = fs::remove_file(root.join("import-status.txt"));
}

fn list_browsable_subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    out.sort();
    out
}

fn initial_browse_dir(root: &Path) -> PathBuf {
    for candidate in [
        PathBuf::from("/storage/emulated/0/Download"),
        PathBuf::from("/storage/emulated/0"),
        PathBuf::from("/sdcard/Download"),
        PathBuf::from("/sdcard"),
    ] {
        if candidate.is_dir() {
            return candidate;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| root.to_path_buf())
}

/// Interactive setup launcher when launched before PK3 data is mounted.
/// Lets the user pick a game folder or PK3/ZIP archive (via Android's native system picker
/// or the built-in folder browser) and automatically copies the archives into `<root>/base`.
pub async fn wait_for_data(initial: PathBuf) -> Result<Assets> {
    let assets = wait_for_data_inner(initial).await?;
    // The launcher is drawn in a sharp, (almost) native-resolution buffer. The game itself keeps
    // running in the small buffer it was tuned for, so switch before it starts.
    if enter_game_render_mode() {
        let start = std::time::Instant::now();
        while macroquad::prelude::screen_width().min(macroquad::prelude::screen_height()) > 600.
            && start.elapsed() < std::time::Duration::from_millis(2500)
        {
            clear_background(BLACK);
            next_frame().await;
        }
        // Let the new buffer settle for a few frames before the game allocates render targets.
        for _ in 0..3 {
            clear_background(BLACK);
            next_frame().await;
        }
    }
    Ok(assets)
}

/// Draws launcher text, shrinking it (never growing it) so it fits into `max_w` pixels.
/// In Russian mode the text is translated and drawn with the Cyrillic system font.
fn draw_text_fit(text: &str, x: f32, y: f32, size: f32, max_w: f32, color: Color) {
    draw_text_fit_inner(text, x, y, size, max_w, color, true);
}

/// Same as `draw_text_fit`, but the text is drawn as-is, without localizing it.
/// Use it for strings that are already localized, and for user data (folder
/// names, paths) that must never be translated: `localize()` works by substring
/// replacement, so a folder called e.g. "Copied files" would otherwise be
/// displayed translated, and a wrapped status line can split a translation
/// key across two lines, leaving the tail in English (see the status drawing
/// below, which localizes once, before wrapping).
fn draw_text_fit_raw(text: &str, x: f32, y: f32, size: f32, max_w: f32, color: Color) {
    draw_text_fit_inner(text, x, y, size, max_w, color, false);
}

fn draw_text_fit_inner(
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    max_w: f32,
    color: Color,
    localize: bool,
) {
    let text = if localize {
        i18n::localize(text)
    } else {
        text.to_owned()
    };
    let font = i18n::launcher_font();
    let mut fs = size.round().max(8.);
    let width = measure_text(&text, font.as_ref(), fs as u16, 1.0).width;
    if width > max_w && width > 0. {
        fs = (fs * max_w / width).floor().max(8.);
    }
    draw_text_ex(
        &text,
        x,
        y,
        TextParams {
            font: font.as_ref(),
            font_size: fs as u16,
            font_scale: 1.0,
            color,
            ..Default::default()
        },
    );
}

async fn wait_for_data_inner(initial: PathBuf) -> Result<Assets> {
    i18n::ensure_launcher_font();
    let root = storage_root();
    prepare_directories(&root);
    clear_import_status(&root);
    let mut prefs = crate::preferences::Preferences::load();
    prefs.display();
    let mut status = ready_status_for(&initial, &root);
    // The ready status, so a transient status (e.g. the updates check)
    // can go back to it instead of getting stuck forever.
    let mut ready_status = status.clone();
    // E19: wall-clock deadline, not a frame count — at 30 fps (or a
    // hitch) 120 frames is 4 s, at 120 fps it is 1 s; 2 s means 2 s.
    let mut updates_status_until: Option<std::time::Instant> = None;
    let mut browsing = false;
    let mut editing_touch = false;
    let mut touch_editor = crate::touch::TouchEditor::default();
    let mut editing_controller = false;
    let mut controller_editor = controller_map::ControllerEditor::default();
    let mut browse_dir = initial_browse_dir(&root);
    let mut browse_scroll = 0usize;
    let mut frame = 0u32;
    // E24: START/A on the pad is a level — remember the previous frame so
    // holding it only fires once (edge), like is_key_pressed does.
    let mut prev_pad_start = false;
    let mut data_ready = false;

    // Seed the touch-id tracker with any fingers already on the screen so the
    // first frame of the launcher doesn't treat a held finger as a "fresh tap".
    crate::touch::seed_pointer_state();

    loop {
        if is_quit_requested() {
            anyhow::bail!("Setup cancelled before game data was mounted");
        }

        // A transient "checking for updates" status only lives ~2 s:
        // there is no real network check — the button just opens the
        // "Nuestras actualizaciones" dialog — so after that the line goes
        // back to the ready status instead of staying stuck on
        // "Buscando..." forever (user report 2026-12-09).
        if let Some(until) = updates_status_until {
            if std::time::Instant::now() >= until && status == "Checking for new updates..." {
                updates_status_until = None;
                status = ready_status.clone();
            }
        }

        if editing_touch {
            if touch_editor.update_and_draw(&mut prefs) {
                editing_touch = false;
                let mode = i18n::localize(prefs.touch_mode.name());
                status = i18n::pick3(format!("Touch controls saved (Mode: {mode})."), format!("Сенсорное управление сохранено (режим: {mode})."), format!("Controles táctiles guardados (modo: {mode})."));
            }
            next_frame().await;
            continue;
        }

        if editing_controller {
            match controller_editor.update_and_draw(&mut prefs) {
                controller_map::Outcome::Continue => {}
                controller_map::Outcome::Saved(message) => {
                    editing_controller = false;
                    status = message;
                }
                controller_map::Outcome::Cancelled => {
                    editing_controller = false;
                    status = controller_map::tr("Controller changes discarded.", "Изменения геймпада отменены.", "Cambios del mando descartados.")
                    .into();
                }
            }
            next_frame().await;
            continue;
        }

        // E12: tras consumir un estado de importacion, el estado "listo"
        // se recalcula con los datos actuales; si no, la cuenta atras de
        // Actualizaciones revertia al texto obsoleto de arranque.
        let mut import_consumed = false;
        if let Some((state, msg)) = read_import_status(&root) {
            if !msg.is_empty() {
                status = msg;
            }
            if state == "DONE" {
                import_consumed = true;
                clear_import_status(&root);
                match open_ready_assets(&initial, &root) {
                    Ok(assets) => return Ok(assets),
                    Err(msg) => status = format!("Import finished. {msg}"),
                }
            } else if state == "ERROR" || state == "IDLE" {
                import_consumed = true;
                clear_import_status(&root);
                if state == "ERROR" {
                    let resolved = resolve_data_dir(&initial);
                    let missing = missing_required_packs(&resolved);
                    if has_pk3_archives(&resolved) && !missing.is_empty() {
                        status = format!("{status} {}", missing_packs_message(&missing));
                    }
                }
            }
        }
        if import_consumed {
            ready_status = ready_status_for(&initial, &root);
        }

        // Scanning storage every frame is wasteful; refresh a few times per second.
        if frame % 20 == 0 {
            let resolved = resolve_data_dir(&initial);
            data_ready =
                has_pk3_archives(&resolved) && missing_required_packs(&resolved).is_empty();
        }
        frame = frame.wrapping_add(1);
        let (w, h) = (screen_width(), screen_height());
        // UI scale: the launcher renders at (almost) native resolution; the panel is
        // 960x560 design units and always fits the screen.
        let s = (h / 560.)
            .clamp(0.65, 2.4)
            .min(w / 1000.)
            .min((h - 24.).max(200.) / 560.);
        clear_background(Color::from_hex(PALETTE_INK));
        let panel = Rect::new(
            (w - 960. * s).max(20.) * 0.5,
            (h - 560. * s).max(16.) * 0.5,
            (w - 40.).min(960. * s),
            (h - 32.).min(560. * s),
        );
        draw_rectangle(panel.x, panel.y, panel.w, panel.h, Color::from_hex(PALETTE_PANEL));
        draw_rectangle_lines(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            2. * s,
            Color::from_hex(PALETTE_VIOLET),
        );
        let (pointer_pos, pointer_pressed, _pointer_down) = crate::touch::pointer_state();

        let x = panel.x + 26. * s;
        // `y` is the cursor for the folder-browser view below; the main panel
        // uses absolute positions so the sections keep their vertical budget.
        let mut y = panel.y + 108. * s;

        // Top-right small actions. Controller Setup moved to the CONTROLES section.
        let top_btn_y = panel.y + 10. * s;
        let upd_btn = Rect::new(panel.right() - 284. * s, top_btn_y, 150. * s, 32. * s);
        let info_btn = Rect::new(panel.right() - 126. * s, top_btn_y, 100. * s, 32. * s);
        for (rect, label) in [(upd_btn, "Check Updates"), (info_btn, "Credits")] {
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, Color::from_hex(PALETTE_PANEL));
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                1.5 * s,
                Color::from_hex(PALETTE_VIOLET),
            );
            draw_text_fit(
                label,
                rect.x + 8. * s,
                rect.y + 22. * s,
                16. * s,
                rect.w - 12. * s,
                Color::from_hex(PALETTE_MOON),
            );
        }
        if pointer_pressed && upd_btn.contains(pointer_pos) {
            // Opens the "Nuestras actualizaciones" dialog (Java, no network
            // check against the upstream repo). The status line says the
            // general "Buscando nuevas actualizaciones..." (user correction:
            // general wording, not "nuestras") and goes back to the ready
            // status after ~2 s — see the countdown at the top of the loop.
            let _ = check_for_updates();
            status = "Checking for new updates...".into();
            updates_status_until =
                Some(std::time::Instant::now() + std::time::Duration::from_secs(2));
        } else if pointer_pressed && info_btn.contains(pointer_pos) {
            let _ = show_credits_dialog();
        }

        // Header: game title (proper noun, same in every language) + port subtitle.
        draw_text_fit(
            "American McGee's Alice",
            x,
            panel.y + 78. * s,
            32. * s,
            560. * s,
            Color::from_hex(PALETTE_MOON),
        );
        {
            // E14 (v0.32.0.24): el ancho se mide con el texto LOCALIZADO,
            // no con el ingles (27 caracteres): el de ES/RU (32-34) se
            // encogia de 16*s a ~13,8*s. draw_text_fit ya no tiene nada
            // que encoger porque sub_w es el ancho real del texto.
            let sub = i18n::localize("Looking Glass - Android Port");
            let sub_font = i18n::launcher_font();
            let sub_w = measure_text(&sub, sub_font.as_ref(), (16. * s) as u16, 1.0).width;
            draw_text_fit(
                &sub,
                panel.right() - 26. * s - sub_w,
                panel.y + 78. * s,
                16. * s,
                sub_w + 4. * s,
                Color::from_hex(PALETTE_VIOLET),
            );
        }


        if !browsing {
            // Status pill (left) + language selector (right), one row.
            let pill_y = panel.y + 90. * s;
            // En pantallas estrechas en vertical la píldora de 492*s se
            // solapaba con el selector de idioma (2,6 px a 720 px de ancho,
            // 15 px a 480 px; ronda 3, O10): se encoge para dejar 8*s de
            // hueco. A 1080 px (el teléfono del usuario) no cambia nada.
            let pill_w = (492. * s)
                .min(panel.w - 464. * s)
                .max(180. * s);
            let pill = Rect::new(x, pill_y, pill_w, 30. * s);
            let (pill_fill, pill_text) = if data_ready {
                (
                    Color::from_hex(PALETTE_CHESHIRE),
                    Color::from_hex(PALETTE_INK),
                )
            } else {
                (
                    Color::from_hex(PALETTE_BLOOD),
                    Color::from_hex(PALETTE_MOON),
                )
            };
            draw_rectangle(pill.x, pill.y, pill.w, pill.h, pill_fill);
            let pill_label = if data_ready {
                i18n::pick3(
                    "Game data ready".into(),
                    "Данные игры готовы".into(),
                    "Datos del juego listos".into(),
                )
            } else {
                i18n::pick3(
                    "Missing game files".into(),
                    "Не хватает файлов игры".into(),
                    "Faltan archivos del juego".into(),
                )
            };
            draw_text_fit(
                &pill_label,
                pill.x + 12. * s,
                pill.y + 21. * s,
                17. * s,
                pill.w - 20. * s,
                pill_text,
            );

            // Language selector in the main panel (was only in the Credits dialog).
            // The highlighted button is the *saved setting* (Auto lights up when
            // Auto is the setting); only on desktop (setting unknown) it falls
            // back to highlighting the effective language.
            let cur_lang = i18n::lang();
            let lang_defs: [(&str, Option<i18n::Lang>, f32); 4] = [
                ("Auto", None, 76. * s),
                ("English", Some(i18n::Lang::En), 100. * s),
                ("Русский", Some(i18n::Lang::Ru), 100. * s),
                ("Español", Some(i18n::Lang::Es), 104. * s),
            ];
            let mut lx =
                panel.right() - 26. * s - (76. + 100. + 100. + 104. + 3. * 8.) * s;
            let lang_font = lang_row_font();
            for (label, code, w) in lang_defs {
                let btn = Rect::new(lx, pill_y, w, 30. * s);
                // Highlight the language the user actually chose. When Java
                // published the saved setting, Auto lights up when Auto is
                // the setting (even though it resolves to some other
                // language); when it is unknown (desktop), fall back to
                // highlighting the effective language, as before.
                let active = match i18n::lang_setting() {
                    Some(setting) => setting == code,
                    None => code == Some(cur_lang),
                };
                draw_rectangle(
                    btn.x,
                    btn.y,
                    btn.w,
                    btn.h,
                    Color::from_hex(if active { PALETTE_CHESHIRE } else { PALETTE_PANEL }),
                );
                draw_rectangle_lines(
                    btn.x,
                    btn.y,
                    btn.w,
                    btn.h,
                    if active { 2.5 * s } else { 1.5 * s },
                    Color::from_hex(if active { PALETTE_CHESHIRE } else { PALETTE_VIOLET }),
                );
                draw_text_fit_with_font(
                    label,
                    btn.x + 8. * s,
                    btn.y + 21. * s,
                    16. * s,
                    btn.w - 14. * s,
                    Color::from_hex(if active { PALETTE_INK } else { PALETTE_MOON }),
                    lang_font.as_ref(),
                );
                if pointer_pressed && btn.contains(pointer_pos) {
                    let target = match code {
                        Some(i18n::Lang::En) => "en",
                        Some(i18n::Lang::Ru) => "ru",
                        Some(i18n::Lang::Es) => "es",
                        None => "auto",
                    };
                    if set_launcher_language(target) {
                        status = i18n::pick3(
                            format!("Language set to {label} (saved)."),
                            format!("Язык: {label} (сохранено)."),
                            format!("Idioma: {label} (guardado)."),
                        );
                    } else {
                        status = i18n::pick3(
                            "Could not change language from the panel; use Credits.".into(),
                            "Не удалось сменить язык из панели; используйте «Авторы».".into(),
                            "No se pudo cambiar el idioma desde el panel; usa «Créditos».".into(),
                        );
                    }
                }
                lx += w + 8. * s;
            }

            // Status detail (same messages as before; 6 lines x 90 chars:
            // E13 raised the old 3-line cap — with 3+ duplicate warnings
            // the tail of the queue was lost — and summarize_status
            // collapses identical warnings into one line with a count, so
            // the queue survives. 6 lines end at ~252*s, still above the
            // RENDIMIENTO section at 274*s. Localize FIRST, then wrap: wrapping
            // first can split a PARTS key across two lines (e.g. the default
            // ready status splits ". Select FPS / Preset and tap START GAME."
            // so the second line stays in English), and can drop the trailing
            // space a PARTS key needs (e.g. "Select your game folder ... into"
            // at the end of a line never matches "... into ").
            let status_lines =
                wrap_status(&summarize_status(&i18n::localize(&status)), 90);
            for (i, line) in status_lines.iter().take(6).enumerate() {
                draw_text_fit_raw(
                    line,
                    x,
                    panel.y + 138. * s + i as f32 * 19. * s,
                    17. * s,
                    panel.w - 52. * s,
                    Color::from_hex(if data_ready { PALETTE_CHESHIRE } else { PALETTE_BLOOD }),
                );
            }


            // Section: RENDIMIENTO
            draw_text_fit(
                &i18n::pick3(
                    "PERFORMANCE".into(),
                    "ПРОИЗВОДИТЕЛЬНОСТЬ".into(),
                    "RENDIMIENTO".into(),
                ),
                x,
                panel.y + 274. * s,
                15. * s,
                300. * s,
                Color::from_hex(PALETTE_VIOLET),
            );

            // FPS Limit Selector Row (30 FPS / 60 FPS / Unlimited)
            let fps_y = panel.y + 282. * s;
            draw_text_fit(
                "FPS Limit:",
                x,
                fps_y + 27. * s,
                21. * s,
                140. * s,
                Color::from_hex(PALETTE_MOON),
            );
            for (i, mode) in FpsLimit::ALL.into_iter().enumerate() {
                let btn = Rect::new(x + 150. * s + i as f32 * 190. * s, fps_y, 180. * s, 40. * s);
                let active = prefs.fps_limit == mode;
                draw_rectangle(
                    btn.x,
                    btn.y,
                    btn.w,
                    btn.h,
                    Color::from_hex(if active { PALETTE_CHESHIRE } else { PALETTE_PANEL }),
                );
                draw_rectangle_lines(
                    btn.x,
                    btn.y,
                    btn.w,
                    btn.h,
                    if active { 2.5 * s } else { 1.5 * s },
                    Color::from_hex(if active { PALETTE_CHESHIRE } else { PALETTE_VIOLET }),
                );
                draw_text_fit(
                    mode.name(),
                    btn.x + 20. * s,
                    btn.y + 27. * s,
                    21. * s,
                    btn.w - 30. * s,
                    Color::from_hex(if active { PALETTE_INK } else { PALETTE_MOON }),
                );
                if pointer_pressed && btn.contains(pointer_pos) {
                    prefs.fps_limit = mode;
                    set_active_fps_limit(mode);
                    let _ = prefs.save();
                    let name = i18n::localize(mode.name());
                    status = i18n::pick3(format!("FPS Limit set to {name} (saved)."), format!("Лимит FPS: {name} (сохранено)."), format!("Límite de FPS: {name} (guardado)."));
                }
            }

            // Graphics Preset Selector Row (Auto / Quality / Balanced / Performance)
            let preset_y = panel.y + 330. * s;
            draw_text_fit(
                "Graphics:",
                x,
                preset_y + 27. * s,
                21. * s,
                140. * s,
                Color::from_hex(PALETTE_MOON),
            );
            for (i, preset) in PerformancePreset::ALL.into_iter().enumerate() {
                let btn = Rect::new(x + 150. * s + i as f32 * 178. * s, preset_y, 168. * s, 40. * s);
                let active = prefs.performance_preset == preset;
                draw_rectangle(
                    btn.x,
                    btn.y,
                    btn.w,
                    btn.h,
                    Color::from_hex(if active { PALETTE_CHESHIRE } else { PALETTE_PANEL }),
                );
                draw_rectangle_lines(
                    btn.x,
                    btn.y,
                    btn.w,
                    btn.h,
                    if active { 2.5 * s } else { 1.5 * s },
                    Color::from_hex(if active { PALETTE_CHESHIRE } else { PALETTE_VIOLET }),
                );
                draw_text_fit(
                    preset.name(),
                    btn.x + 14. * s,
                    btn.y + 27. * s,
                    20. * s,
                    btn.w - 24. * s,
                    Color::from_hex(if active { PALETTE_INK } else { PALETTE_MOON }),
                );
                if pointer_pressed && btn.contains(pointer_pos) {
                    prefs.performance_preset = preset;
                    set_active_preset(preset);
                    let _ = prefs.save();
                    let name = i18n::localize(preset.name());
                    status = i18n::pick3(format!("Graphics Preset set to {name} (saved)."), format!("Режим графики: {name} (сохранено)."), format!("Preajuste de gráficos: {name} (guardado)."));
                }
            }

            // Section: CONTROLES
            draw_text_fit(
                &i18n::pick3(
                    "CONTROLS".into(),
                    "УПРАВЛЕНИЕ".into(),
                    "CONTROLES".into(),
                ),
                x,
                panel.y + 392. * s,
                15. * s,
                300. * s,
                Color::from_hex(PALETTE_VIOLET),
            );

            // Touch Controls & Gamepad Mode Row (Touch Auto / On / Off)
            let ctrl_y = panel.y + 400. * s;
            draw_text_fit(
                "Controls:",
                x,
                ctrl_y + 27. * s,
                21. * s,
                140. * s,
                Color::from_hex(PALETTE_MOON),
            );
            for (i, (mode, label)) in [
                (crate::touch::TouchMode::Auto, "Touch: Auto"),
                (crate::touch::TouchMode::On, "Touch: ON"),
                (crate::touch::TouchMode::Off, "Touch: OFF (Pad)"),
            ]
            .into_iter()
            .enumerate()
            {
                let btn = Rect::new(x + 150. * s + i as f32 * 178. * s, ctrl_y, 168. * s, 40. * s);
                let active = prefs.touch_mode == mode;
                let fill = if active {
                    if mode == crate::touch::TouchMode::Off {
                        PALETTE_BLOOD
                    } else {
                        PALETTE_CHESHIRE
                    }
                } else {
                    PALETTE_PANEL
                };
                let border = if active { fill } else { PALETTE_VIOLET };
                draw_rectangle(btn.x, btn.y, btn.w, btn.h, Color::from_hex(fill));
                draw_rectangle_lines(
                    btn.x,
                    btn.y,
                    btn.w,
                    btn.h,
                    if active { 2.5 * s } else { 1.5 * s },
                    Color::from_hex(border),
                );
                draw_text_fit(
                    label,
                    btn.x + 12. * s,
                    btn.y + 27. * s,
                    20. * s,
                    btn.w - 20. * s,
                    Color::from_hex(if active {
                        if mode == crate::touch::TouchMode::Off {
                            PALETTE_MOON
                        } else {
                            PALETTE_INK
                        }
                    } else {
                        PALETTE_MOON
                    }),
                );
                if pointer_pressed && btn.contains(pointer_pos) {
                    prefs.touch_mode = mode;
                    let _ = prefs.save();
                    status = if mode == crate::touch::TouchMode::Off {
                        i18n::localize("Touch controls DISABLED (Gamepad mode active).").into()
                    } else {
                        {
                            let name = i18n::localize(label);
                            i18n::pick3(format!("Controls mode set to {name} (saved)."), format!("Режим управления: {name} (сохранено)."), format!("Modo de controles: {name} (guardado)."))
                        }
                    };
                }
            }

            // Second row: Edit Touch HUD + Controller Setup (moved from the top row).
            // E11: at 448*s + 40*s this row ended 3 px below the top of
            // START GAME at 1280x720 (panel bottom is h-32 there, not
            // 560*s). 444*s + 36*s ends above START at every height
            // (checked 480p–4K: >= ~2 px gap) and keeps a gap from the
            // Controls row above, which ends at 440*s.
            let hud_y = panel.y + 444. * s;
            let edit_hud_btn = Rect::new(x, hud_y, 446. * s, 36. * s);
            let setup_btn = Rect::new(x + 462. * s, hud_y, 446. * s, 36. * s);
            for (rect, label) in [
                (edit_hud_btn, "Edit Touch HUD"),
                (setup_btn, controller_map::tr("Controller Setup", "Настройка геймпада", "Configuración del mando")),
            ] {
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, Color::from_hex(PALETTE_PANEL));
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    2. * s,
                    Color::from_hex(PALETTE_CHESHIRE),
                );
                draw_text_fit(
                    label,
                    rect.x + 14. * s,
                    rect.y + 25. * s,
                    20. * s,
                    rect.w - 24. * s,
                    Color::from_hex(PALETTE_MOON),
                );
            }
            if pointer_pressed && edit_hud_btn.contains(pointer_pos) {
                editing_touch = true;
                next_frame().await;
                continue;
            } else if pointer_pressed && setup_btn.contains(pointer_pos) {
                controller_editor.start(&prefs);
                editing_controller = true;
            }

            // Section: JUEGO — label left, game folder path right, same baseline.
            draw_text_fit(
                &i18n::pick3("GAME".into(), "ИГРА".into(), "JUEGO".into()),
                x,
                panel.y + 200. * s,
                15. * s,
                120. * s,
                Color::from_hex(PALETTE_VIOLET),
            );
            {
                // Localize only the label; the path itself is user data and
                // must never go through `localize()` (substring replacement
                // could rewrite parts of a folder name).
                let path = format!(
                    "{}{}",
                    i18n::localize("Game files folder: "),
                    root.join("base").display()
                );
                let path_font = i18n::launcher_font();
                // Cap the width at the space right of the JUEGO label: with a
                // very deep custom folder the path would otherwise overlap
                // the label or run off the left edge of the panel, because
                // this text never shrank (max_w was derived from its own
                // width). With the app's own folders (~81 chars) the cap
                // never bites.
                let avail_w = (panel.right() - 26. * s - (x + 130. * s)).max(50. * s);
                let path_w = measure_text(&path, path_font.as_ref(), (15. * s) as u16, 1.0)
                    .width
                    .min(avail_w);
                draw_text_fit_raw(
                    &path,
                    panel.right() - 26. * s - path_w,
                    panel.y + 200. * s,
                    15. * s,
                    path_w + 4. * s,
                    Color::from_hex(PALETTE_MOON),
                );
            }

            let folder_btn = Rect::new(x, panel.y + 208. * s, 446. * s, 44. * s);
            let file_btn = Rect::new(x + 462. * s, panel.y + 208. * s, 446. * s, 44. * s);
            let scan_btn = Rect::new(x, panel.bottom() - 68. * s, 908. * s, 52. * s);

            for (rect, label) in [
                (folder_btn, "Choose Game Folder"),
                (file_btn, "Select PK3 / ZIP"),
            ] {
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, Color::from_hex(PALETTE_PANEL));
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    2. * s,
                    Color::from_hex(PALETTE_CHESHIRE),
                );
                draw_text_fit(
                    label,
                    rect.x + 18. * s,
                    rect.y + 30. * s,
                    22. * s,
                    rect.w - 30. * s,
                    Color::from_hex(PALETTE_MOON),
                );
            }

            // START GAME: full width, tall, teal when ready, rose when data is missing.
            draw_rectangle(
                scan_btn.x,
                scan_btn.y,
                scan_btn.w,
                scan_btn.h,
                Color::from_hex(if data_ready { PALETTE_CHESHIRE } else { PALETTE_BLOOD }),
            );
            draw_rectangle_lines(
                scan_btn.x,
                scan_btn.y,
                scan_btn.w,
                scan_btn.h,
                2. * s,
                Color::from_hex(PALETTE_VIOLET),
            );
            draw_text_fit(
                "START GAME",
                scan_btn.x + 18. * s,
                scan_btn.y + 36. * s,
                26. * s,
                scan_btn.w - 30. * s,
                Color::from_hex(if data_ready { PALETTE_INK } else { PALETTE_MOON }),
            );

            if pointer_pressed && folder_btn.contains(pointer_pos) {
                if open_system_folder_picker() {
                    status = "Opening Android system folder chooser...".into();
                } else {
                    browsing = true;
                    browse_scroll = 0;
                }
            } else if pointer_pressed && file_btn.contains(pointer_pos) {
                if open_system_file_picker() {
                    status = "Opening Android system file chooser (.pk3 / .zip)...".into();
                } else {
                    browsing = true;
                    browse_scroll = 0;
                }
            }

            let pad_start_now = read_gamepad().is_some_and(|(btns, _, _, _, _, _, _)| {
                btns & (0x0010 | 0x1000) != 0
            });
            // Edge, not level (E24): holding START/A must not re-run
            // open_ready_assets every frame.
            let pad_start = pad_start_now && !prev_pad_start;
            prev_pad_start = pad_start_now;
            let trigger_scan = is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::Space)
                || pad_start
                || pointer_pressed && scan_btn.contains(pointer_pos);
            let trigger_quit = is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back);
            if trigger_quit {
                macroquad::miniquad::window::request_quit();
                anyhow::bail!("Closed from data setup screen");
            }
            if trigger_scan {
                prepare_directories(&root);
                match open_ready_assets(&initial, &root) {
                    Ok(assets) => {
                        // M2: do not swallow import warnings on the way in.
                        let warnings = take_import_warnings();
                        if warnings.is_empty() {
                            return Ok(assets);
                        }
                        status = warnings.join(" ");
                    }
                    Err(msg) => status = msg,
                }
            }
        } else {
            draw_text_fit_raw(
                &format!(
                    "{}{}",
                    i18n::localize("Current Folder: "),
                    browse_dir.display()
                ),
                x,
                y,
                22. * s,
                panel.w - 52. * s,
                Color::from_hex(PALETTE_MOON),
            );
            y += 28. * s;
            draw_text_fit(
                &status,
                x,
                y,
                21. * s,
                panel.w - 52. * s,
                Color::from_hex(PALETTE_BLOOD),
            );
            y += 16. * s;

            let subdirs = list_browsable_subdirs(&browse_dir);
            let max_rows = 6usize;
            let row_h = 44. * s;
            let list_w = panel.w - 52. * s;

            for idx in 0..max_rows {
                let Some(dir_path) = subdirs.get(browse_scroll + idx) else {
                    break;
                };
                let row_rect = Rect::new(x, y + idx as f32 * (row_h + 6. * s), list_w, row_h);
                let has_pk3 = has_pk3_archives(dir_path);
                let fill = Color::from_hex(PALETTE_PANEL);
                let row_border = Color::from_hex(if has_pk3 { PALETTE_CHESHIRE } else { PALETTE_VIOLET });
                draw_rectangle(row_rect.x, row_rect.y, row_rect.w, row_rect.h, fill);
                draw_rectangle_lines(
                    row_rect.x,
                    row_rect.y,
                    row_rect.w,
                    row_rect.h,
                    if has_pk3 { 2.5 * s } else { 1.5 * s },
                    row_border,
                );
                let name = dir_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("folder");
                // Localize only the "[DIR] " prefix and the "[PK3 FOUND]"
                // badge; the folder name itself is user data and must never
                // go through `localize()` (a folder called e.g. "Copied
                // files" would otherwise be displayed translated).
                let row_label = format!(
                    "{}{}{}",
                    i18n::localize("[DIR] "),
                    name,
                    if has_pk3 {
                        format!("  {}", i18n::localize("[PK3 FOUND]"))
                    } else {
                        String::new()
                    }
                );
                draw_text_fit_raw(
                    &row_label,
                    row_rect.x + 14. * s,
                    row_rect.y + 30. * s,
                    22. * s,
                    row_rect.w - 28. * s,
                    Color::from_hex(PALETTE_MOON),
                );
                if pointer_pressed && row_rect.contains(pointer_pos) {
                    browse_dir = dir_path.clone();
                    browse_scroll = 0;
                }
            }

            let btn_y = panel.bottom() - 72. * s;
            let up_btn = Rect::new(x, btn_y, 150. * s, 52. * s);
            let prev_btn = Rect::new(x + 162. * s, btn_y, 120. * s, 52. * s);
            let next_btn = Rect::new(x + 294. * s, btn_y, 130. * s, 52. * s);
            let copy_btn = Rect::new(x + 436. * s, btn_y, 300. * s, 52. * s);
            let back_btn = Rect::new(x + 748. * s, btn_y, 150. * s, 52. * s);

            // E31: "< Up" / "Down >" show a disabled state at the ends
            // instead of looking clickable and doing nothing.
            let can_prev = browse_scroll > 0;
            let can_next = browse_scroll + max_rows < subdirs.len();
            let dim = Color::from_hex(0x3A3345);
            let dim_text = Color::from_hex(0x8A8296);
            for (rect, label, fill, text, enabled) in [
                (up_btn, ".. Parent", Color::from_hex(PALETTE_PANEL), Color::from_hex(PALETTE_MOON), true),
                (prev_btn, "< Up", Color::from_hex(PALETTE_PANEL), Color::from_hex(PALETTE_MOON), can_prev),
                (next_btn, "Down >", Color::from_hex(PALETTE_PANEL), Color::from_hex(PALETTE_MOON), can_next),
                (copy_btn, "Copy From This Folder", Color::from_hex(PALETTE_CHESHIRE), Color::from_hex(PALETTE_INK), true),
                (back_btn, "Back", Color::from_hex(PALETTE_PANEL), Color::from_hex(PALETTE_MOON), true),
            ] {
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, if enabled { fill } else { dim });
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    2. * s,
                    Color::from_hex(PALETTE_VIOLET),
                );
                draw_text_fit(
                    label,
                    rect.x + 14. * s,
                    rect.y + 34. * s,
                    22. * s,
                    rect.w - 24. * s,
                    if enabled { text } else { dim_text },
                );
            }

            // E31: folder counter — the list shows at most 6 rows, so say
            // which slice is on screen ("1–6 of 12").
            {
                let total = subdirs.len();
                let first = if total == 0 { 0 } else { browse_scroll + 1 };
                let last = (browse_scroll + max_rows).min(total);
                let counter = i18n::pick3(
                    format!("Folders: {first}–{last} of {total}"),
                    format!("Папки: {first}–{last} из {total}"),
                    format!("Carpetas: {first}–{last} de {total}"),
                );
                draw_text_fit_raw(
                    &counter,
                    x,
                    btn_y - 8. * s,
                    15. * s,
                    panel.w - 52. * s,
                    Color::from_hex(PALETTE_MOON),
                );
            }

            if pointer_pressed && up_btn.contains(pointer_pos) {
                if let Some(parent) = browse_dir.parent() {
                    browse_dir = parent.to_path_buf();
                    browse_scroll = 0;
                }
            } else if pointer_pressed && prev_btn.contains(pointer_pos) {
                browse_scroll = browse_scroll.saturating_sub(max_rows);
            } else if pointer_pressed && next_btn.contains(pointer_pos) {
                if browse_scroll + max_rows < subdirs.len() {
                    browse_scroll += max_rows;
                }
            } else if pointer_pressed && copy_btn.contains(pointer_pos) {
                let dest_base = root.join("base");
                match import_game_dir(&browse_dir, &dest_base) {
                    Ok(count) => match open_ready_assets(&initial, &root) {
                        // M2: warnings (e.g. a duplicated .pk3) used to be
                        // dropped here because the game started at once.
                        // Show them on the launcher first and let the player
                        // press START again, like the Java SAF flow does.
                        Ok(assets) => {
                            let warnings = take_import_warnings();
                            if warnings.is_empty() {
                                return Ok(assets);
                            }
                            status = format!(
                                "Copied {count} archive(s). {}",
                                warnings.join(" ")
                            );
                            browsing = false;
                        }
                        Err(msg) => {
                            let mut full = format!("Copied {count} archive(s). {msg}");
                            for w in take_import_warnings() {
                                full.push(' ');
                                full.push_str(&w);
                            }
                            status = full;
                            browsing = false;
                        }
                    },
                    Err(e) => {
                        status = format!("{e}");
                    }
                }
            } else if is_key_pressed(KeyCode::Escape)
                || is_key_pressed(KeyCode::Back)
                || pointer_pressed && back_btn.contains(pointer_pos)
            {
                browsing = false;
            }
        }

        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn resolves_nested_pk3_folders_and_persists_data_path() -> Result<()> {
        let temp = std::env::temp_dir().join(format!("lg-android-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        let nested = temp.join("Alice1/bin/base");
        fs::create_dir_all(&nested)?;
        let pk3 = nested.join("pak0.pk3");
        let mut zip = zip::ZipWriter::new(fs::File::create(&pk3)?);
        zip.start_file("maps/skool1.bsp", zip::write::FileOptions::default())?;
        zip.write_all(b"test")?;
        zip.finish()?;

        assert!(has_pk3_archives(&nested));
        assert!(!has_pk3_archives(&temp));
        assert_eq!(find_pk3_dir(&temp), Some(nested.clone()));

        let settings = temp.join("settings");
        prepare_directories(&settings);
        assert!(settings.join("base/PLACE_PK3_FILES_HERE.txt").is_file());
        assert!(settings.join("saves").is_dir());

        remember_data_dir(&settings, &nested);
        let candidates = candidate_data_dirs(&settings);
        assert!(candidates.contains(&nested));

        let imported_base = settings.join("base");
        let count = import_game_dir(&temp, &imported_base)?;
        assert_eq!(count, 1);
        assert!(imported_base.join("pak0.pk3").is_file());

        fs::remove_dir_all(&temp)?;
        Ok(())
    }

    #[test]
    fn ready_status_reflects_imported_data() -> Result<()> {
        // E12 (v0.32.0.24): el estado "listo" se recalcula tras importar;
        // con la carpeta vacia pide importar, con el set completo dice
        // que los datos estan listos (sin el texto de arranque obsoleto).
        let temp = std::env::temp_dir()
            .join(format!("lg-android-ready-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(temp.join("base"))?;
        assert!(ready_status_for(&temp.join("base"), &temp)
            .starts_with("Select your game folder"));
        for name in [
            "pak0.pk3",
            "pak1_large.pk3",
            "pak2.pk3",
            "pak3.pk3",
            "pak4_spanish.pk3",
        ] {
            fs::write(temp.join("base").join(name), b"x")?;
        }
        assert!(ready_status_for(&temp.join("base"), &temp)
            .starts_with("Game data ready in"));
        fs::remove_dir_all(&temp)?;
        Ok(())
    }

    #[test]
    fn loose_pk3_plus_zip_warns_about_the_skipped_zip() -> Result<()> {
        // E11 (v0.32.0.24): con .pk3 sueltos el ZIP se ignoraba en
        // silencio y la importacion reportaba exito. Ahora queda un
        // aviso con el nombre del ZIP sin revisar.
        let temp = std::env::temp_dir()
            .join(format!("lg-android-zipskip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp)?;
        fs::write(temp.join("pak0.pk3"), b"x")?;
        fs::write(temp.join("game.zip"), b"not a real zip")?;
        let dest = temp.join("out");
        let count = import_game_dir(&temp, &dest)?;
        assert_eq!(count, 1);
        let warnings = take_import_warnings();
        assert!(
            warnings.iter().any(|w| w.contains("game.zip")),
            "warnings: {warnings:?}"
        );
        fs::remove_dir_all(&temp)?;
        Ok(())
    }

    #[test]
    fn reports_missing_required_packs() -> Result<()> {
        let temp = std::env::temp_dir().join(format!("lg-android-packs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp)?;
        assert_eq!(missing_required_packs(&temp).len(), REQUIRED_PACKS.len());
        for name in ["pak0.pk3", "PAK1_LARGE.PK3", "pak3.pk3", "pak4_english.pk3"] {
            fs::write(temp.join(name), b"x")?;
        }
        assert_eq!(missing_required_packs(&temp), vec!["pak2.pk3"]);
        for name in ["pak2.pk3", "pak5_mod.pk3"] {
            fs::write(temp.join(name), b"x")?;
        }
        assert!(missing_required_packs(&temp).is_empty());
        assert!(missing_required_packs(&temp.join("does-not-exist")).len() == REQUIRED_PACKS.len());
        fs::remove_dir_all(&temp)?;
        Ok(())
    }

    #[test]
    fn hd_pack_is_optional_and_duplicate_suffix_names_count() -> Result<()> {
        // E29: without pak5_mod.pk3 (our own HD pack, not retail) the
        // retail set is complete and START is allowed.
        let temp = std::env::temp_dir().join(format!("lg-android-hd-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp)?;
        for name in [
            "pak0.pk3",
            "pak1_large.pk3",
            "pak2.pk3",
            "pak3.pk3",
            "pak4_spanish.pk3",
        ] {
            fs::write(temp.join(name), b"x")?;
        }
        assert!(missing_required_packs(&temp).is_empty());
        assert_eq!(missing_optional_packs(&temp), vec!["pak5_mod.pk3"]);
        fs::write(temp.join("pak5_mod.pk3"), b"x")?;
        assert!(missing_optional_packs(&temp).is_empty());
        // E14: a Windows duplicate copy still satisfies the requirement.
        let dup = std::env::temp_dir().join(format!("lg-android-dup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dup);
        fs::create_dir_all(&dup)?;
        fs::write(dup.join("pak0 (1).pk3"), b"x")?;
        assert_eq!(missing_required_packs(&dup), vec!["pak1_large.pk3", "pak2.pk3", "pak3.pk3", "pak4_english.pk3"]);
        assert_eq!(canonical_pack_name("pak0 (1).pk3"), "pak0.pk3");
        assert_eq!(canonical_pack_name("pak4_spanish (1).pk3"), "pak4_spanish.pk3");
        fs::remove_dir_all(&temp)?;
        fs::remove_dir_all(&dup)?;
        Ok(())
    }

    #[test]
    fn zip_validation_rejects_unsupported_methods_and_bad_sizes() -> Result<()> {
        use std::io::Write as _;
        // A ZIP whose only .pk3 uses an unsupported method (bzip2) must
        // fail with a localized message, not the English crate error, and
        // must not leave a .part file behind.
        let temp = std::env::temp_dir().join(format!("lg-android-zip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        let dest = temp.join("base");
        fs::create_dir_all(&dest)?;
        let zip_path = temp.join("bad.zip");
        {
            let file = fs::File::create(&zip_path)?;
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("pak0.pk3", zip::write::FileOptions::default())?;
            zip.write_all(b"test")?;
            zip.finish()?;
            // The `zip` build has no bzip2 feature, so a bzip2 entry
            // cannot be written through the API: patch the method field
            // (12 = bzip2) in the local header (offset 8) and in the
            // central directory instead.
            let mut bytes = fs::read(&zip_path)?;
            assert_eq!(&bytes[0..4], b"PK\x03\x04");
            bytes[8] = 12;
            bytes[9] = 0;
            let central = bytes
                .windows(4)
                .position(|w| w == b"PK\x01\x02")
                .expect("central directory");
            bytes[central + 10] = 12;
            bytes[central + 11] = 0;
            fs::write(&zip_path, bytes)?;
        }
        let err = extract_pk3_from_zip(&zip_path, &dest).unwrap_err();
        assert!(err.to_string().contains("pak0.pk3"));
        assert!(!dest.join("pak0.pk3.part").exists());
        assert!(!dest.join("pak0.pk3").exists());
        // A damaged archive (central directory cut off) fails with a
        // localized message and leaves no .part file behind.
        let zip_path2 = temp.join("trunc.zip");
        {
            let file = fs::File::create(&zip_path2)?;
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("pak0.pk3", zip::write::FileOptions::default())?;
            zip.write_all(b"hello")?;
            zip.finish()?;
        }
        {
            let mut bytes = fs::read(&zip_path2)?;
            // Cut the central directory off the end of the file.
            bytes.truncate(bytes.len() - 30);
            fs::write(&zip_path2, bytes)?;
        }
        assert!(extract_pk3_from_zip(&zip_path2, &dest).is_err());
        assert!(!dest.join("pak0.pk3.part").exists());
        fs::remove_dir_all(&temp)?;
        Ok(())
    }

    #[test]
    fn status_text_wraps_on_word_boundaries() {
        let lines = wrap_status("alpha beta gamma delta", 11);
        assert_eq!(lines, vec!["alpha beta", "gamma delta"]);
        assert!(wrap_status("", 10).is_empty());
        assert_eq!(wrap_status("superlongword", 4), vec!["superlongword"]);
    }

    #[test]
    fn repeated_status_warnings_collapse_with_a_count() {
        // E13 (v0.32.0.24): avisos identicos se agrupan en una linea con
        // su cuenta en vez de perderse por el limite de lineas; los
        // nombres de archivo y las elipsis no se parten.
        assert_eq!(
            summarize_status("pak0.pk3 aparece dos veces. pak0.pk3 aparece dos veces. Listo."),
            "pak0.pk3 aparece dos veces. (×2) Listo."
        );
        assert_eq!(
            summarize_status("Buscando nuevas actualizaciones... Listo."),
            "Buscando nuevas actualizaciones... Listo."
        );
        assert_eq!(summarize_status("Solo una frase."), "Solo una frase.");
    }

    #[test]
    fn performance_presets_cycle_and_scale_budgets_predictably() {
        assert_eq!(
            PerformancePreset::Quality.next(1.),
            PerformancePreset::Balanced
        );
        assert_eq!(
            PerformancePreset::Quality.next(-1.),
            PerformancePreset::Auto
        );
        assert_eq!(PerformancePreset::Quality.max_dynamic_lights(), 8);
        assert_eq!(PerformancePreset::Balanced.max_dynamic_lights(), 4);
        assert_eq!(PerformancePreset::Performance.max_dynamic_lights(), 2);
        assert!(!PerformancePreset::Quality.fast_contact_shadow());
        assert!(PerformancePreset::Performance.fast_contact_shadow());
        assert!(
            PerformancePreset::Performance.detail_error_threshold()
                > PerformancePreset::Balanced.detail_error_threshold()
        );
        assert!(
            PerformancePreset::Balanced.detail_error_threshold()
                > PerformancePreset::Quality.detail_error_threshold()
        );
    }
}
