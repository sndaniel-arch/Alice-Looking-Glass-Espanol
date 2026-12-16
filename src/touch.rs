//! Multi-touch virtual joystick, relative touch-look trackpad and context-aware HUD controls.
use crate::assets::Assets;
use crate::{preferences::Preferences, ui::Ui};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Texto del editor y del HUD en espanol (sin acentos: la fuente por
/// defecto de macroquad no tiene todos los glifos acentuados).
fn etr(en: &str, es: &str) -> String {
    if crate::android::i18n::is_es() {
        es.into()
    } else {
        en.into()
    }
}

/// Nombre del modo tactil en espanol (coherente con el launcher).
fn touch_mode_name_es(mode: TouchMode) -> &'static str {
    match mode {
        TouchMode::Auto => "Auto",
        TouchMode::On => "Siempre activado",
        TouchMode::Off => "Apagado",
    }
}

/// Real game art for the touch HUD, loaded once from the player's own PK3
/// files (never bundled, never drawn from a second copy).
///
/// The textures are the game's own medallion / UI art:
/// `models/ui/*.ftx` (knife, cards, dice, tea, jackbomb, mallet, eyestaff,
/// blunderbuss), `models/characters/cheshire/skin01.ftx` (Cheshire face),
/// `ui/pausewatch/pausewatch.tga` (golden pause watch) and
/// `ui/credits/rabbit.tga` (White Rabbit ink drawing).
///
/// Every icon is circular-masked at load so a square texture never shows
/// corners sticking out of its round button. Any icon that fails to load
/// stays `None` and the button falls back to its text label, so the HUD
/// never goes blank when game data is missing (previews, fresh installs).
#[derive(Default)]
pub struct HudIcons {
    pub watch: Option<Texture2D>,
    pub knife: Option<Texture2D>,
    pub cards: Option<Texture2D>,
    pub dice: Option<Texture2D>,
    pub tea: Option<Texture2D>,
    pub jackbomb: Option<Texture2D>,
    pub cheshire: Option<Texture2D>,
    pub rabbit: Option<Texture2D>,
    pub mallet: Option<Texture2D>,
    pub eyestaff: Option<Texture2D>,
    pub blunderbuss: Option<Texture2D>,
}

impl HudIcons {
    pub fn load(assets: &mut Assets) -> Self {
        Self {
            watch: masked_texture(assets, "ui/pausewatch/pausewatch.tga"),
            knife: masked_texture(assets, "models/ui/knife.ftx"),
            cards: masked_texture(assets, "models/ui/cards.ftx"),
            dice: masked_texture(assets, "models/ui/dice1.ftx"),
            tea: masked_texture(assets, "models/ui/tea.ftx"),
            jackbomb: masked_texture(assets, "models/ui/jackbomb.ftx"),
            cheshire: cheshire_face_texture(assets),
            rabbit: rabbit_texture(assets),
            mallet: masked_texture(assets, "models/ui/mallet.ftx"),
            eyestaff: masked_texture(assets, "models/ui/eyestaff.ftx"),
            blunderbuss: masked_texture(assets, "models/ui/blunderbuss.ftx"),
        }
    }

    /// The real game icon for a button, if it loaded. `None` means "draw
    /// the text label instead" — never a blank button.
    pub fn icon(&self, button: TouchButton) -> Option<&Texture2D> {
        match button {
            TouchButton::PrimaryAttack => self.knife.as_ref(),
            TouchButton::AlternateAttack => self.cards.as_ref(),
            TouchButton::Jump => self.dice.as_ref(),
            TouchButton::Interact => self.tea.as_ref(),
            TouchButton::Dive => self.jackbomb.as_ref(),
            TouchButton::RunLock => self.rabbit.as_ref(),
            TouchButton::Hint => self.cheshire.as_ref(),
            TouchButton::PrevToy => self.mallet.as_ref(),
            TouchButton::Inventory => self.eyestaff.as_ref(),
            TouchButton::NextToy => self.blunderbuss.as_ref(),
            _ => None,
        }
    }
}

/// Decode one game texture and fade its alpha to zero outside the inscribed
/// circle, so the square source never pokes out of a round button.
fn masked_texture(assets: &mut Assets, path: &str) -> Option<Texture2D> {
    let mut image = crate::texture::decode(assets, path).ok()?;
    circular_mask(&mut image);
    let tex = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
    tex.set_filter(FilterMode::Linear);
    Some(tex)
}

/// The White Rabbit, recolored at load: the source
/// (`ui/credits/rabbit.tga`) is BLACK ink on transparency, so on a dark
/// medallion it was invisible and needed a light coin behind it (the
/// white coin the user rejected in v0.32.0.22). The ink is re-tinted to
/// LAVENDER (205, 195, 235) — bright enough to read on the dark violet
/// CORRE medallion — so the rabbit reads with no coin and nothing white
/// behind it. Only dark ink pixels are tinted (alpha > 0.15 and
/// luminance < 0.75); the drawing itself is untouched.
fn rabbit_texture(assets: &mut Assets) -> Option<Texture2D> {
    let mut image = crate::texture::decode(assets, "ui/credits/rabbit.tga").ok()?;
    recolor_rabbit_pixels(&mut image.pixels);
    circular_mask(&mut image);
    let tex = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
    tex.set_filter(FilterMode::Linear);
    Some(tex)
}

/// Retinta la tinta del conejo a lavanda (186, 170, 220): solo los
/// pixeles oscuros con alfa (tinta) cambian; el dibujo y el fondo
/// transparente quedan intactos. Funcion pura para poder probarla.
fn recolor_rabbit_pixels(pixels: &mut [u8]) {
    for px in pixels.chunks_exact_mut(4) {
        let a = px[3] as f32 / 255.;
        let lum = (px[0] as f32 + px[1] as f32 + px[2] as f32) / 3. / 255.;
        if a > 0.15 && lum < 0.75 {
            let shade = 0.75 + 0.25 * lum;
            px[0] = (205. * shade) as u8;
            px[1] = (195. * shade) as u8;
            px[2] = (235. * shade) as u8;
        }
    }
}

/// The Cheshire Cat's real face: a crop of the face region of the character
/// skin atlas (`models/characters/cheshire/skin01.ftx`, x 52-98%, y 0-38%),
/// elliptically masked. Never the glowing eye — that is the Eyestaff.
fn cheshire_face_texture(assets: &mut Assets) -> Option<Texture2D> {
    let image = crate::texture::decode(assets, "models/characters/cheshire/skin01.ftx").ok()?;
    let (w, h) = (image.width as usize, image.height as usize);
    let (x0, y0) = ((w as f32 * 0.52) as usize, 0);
    let (x1, y1) = ((w as f32 * 0.98) as usize, (h as f32 * 0.38) as usize);
    let (cw, ch) = (x1 - x0, y1 - y0);
    let mut pixels = Vec::with_capacity(cw * ch * 4);
    for y in y0..y1 {
        let start = (y * w + x0) * 4;
        pixels.extend_from_slice(&image.pixels[start..start + cw * 4]);
    }
    let mut face = crate::texture::RgbaImage {
        width: cw as u16,
        height: ch as u16,
        pixels,
    };
    circular_mask(&mut face);
    let tex = Texture2D::from_rgba8(face.width, face.height, &face.pixels);
    tex.set_filter(FilterMode::Linear);
    Some(tex)
}

fn circular_mask(image: &mut crate::texture::RgbaImage) {
    let (w, h) = (image.width as usize, image.height as usize);
    if w == 0 || h == 0 {
        return;
    }
    for y in 0..h {
        for x in 0..w {
            let nx = (x as f32 + 0.5) / w as f32 * 2. - 1.;
            let ny = (y as f32 + 0.5) / h as f32 * 2. - 1.;
            let d = (nx * nx + ny * ny).sqrt();
            // Fully opaque inside r=0.92, feathered out to r=1.0.
            let keep = (1. - (d - 0.92) / 0.08).clamp(0., 1.);
            let i = (y * w + x) * 4 + 3;
            image.pixels[i] = (image.pixels[i] as f32 * keep) as u8;
        }
    }
}

const STICK_DEADZONE: f32 = 0.14;
/// Recorrido util del dedo, como multiplo del radio VISUAL del
/// joystick (v0.32.0.27, pedido del usuario: "no hacerlo mas grande
/// pero que se pueda usar con mas espacio para moverlo"). El dibujo
/// no cambia (mismo centro, mismo radio, mismo reloj); lo que crece
/// es la distancia que el dedo puede viajar desde el centro antes
/// de llegar a la velocidad maxima: antes saturaba al llegar al
/// borde visual (1,0x el radio, 115 px a 720p) y ahora satura a
/// 1,5x el radio (173 px a 720p), con lo que hay mas espacio para
/// modular la velocidad sin que se sienta apretado. El pomo se
/// dibuja en proporcion (offset / factor), asi que llega al borde
/// visual justo cuando el movimiento llega al maximo. La zona
/// muerta NO crece: sigue siendo 0,14x el radio visual en pixeles.
const STICK_TRAVEL_FACTOR: f32 = 1.5;
const LOOK_RADIANS_PER_HEIGHT: f32 = 3.2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TouchMode {
    #[default]
    Auto,
    On,
    Off,
}

impl TouchMode {
    pub const ALL: [Self; 3] = [Self::Auto, Self::On, Self::Off];

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::On => "Always On",
            Self::Off => "Off",
        }
    }

    pub fn next(self, delta: f32) -> Self {
        let index = Self::ALL.iter().position(|&m| m == self).unwrap_or(0) as i32;
        let step = if delta < 0. { -1 } else { 1 };
        Self::ALL[(index + step).rem_euclid(Self::ALL.len() as i32) as usize]
    }
}

/// Unifies mouse cursor state and primary touch point for menus, chapters and inventory UI.
///
/// A global set of "draining" touch IDs filters out fingers that were already held
/// when a modal (menu/chapters/etc.) opened. Without this, a still-held finger on
/// the MENU/MAP/... button is reported as `pointer_pressed=true` on the modal's
/// first frames (Stationary phase, but `touches()` is read raw), which
/// hit-tests whatever button lies under it and instantly dismisses the modal.
///
/// Call [`drain_active_touches`] on entry to a modal (after the prior `suppress()`
/// + `next_frame().await`) to snapshot currently-live fingers; those fingers are
/// ignored for click purposes until they leave the screen.
///
/// Presses are detected by touch-ID edge AND include *fast taps*. macroquad keeps
/// only the LAST event per finger, so a tap that goes down AND up between two
/// frames reaches us as a single Ended/Cancelled point (its Started was
/// overwritten, and the entry is purged at the end of the frame). Such a point is
/// a complete click and must fire — dropping it is why buttons felt broken on
/// slow devices where frames are longer than a tap.
pub fn pointer_state() -> (Vec2, bool, bool) {
    let ts = touches();
    let mut pressed = false;
    let mut press_pos: Option<Vec2> = None;
    let mut live_pos: Option<Vec2> = None;
    let mut down = false;
    let mut now: BTreeSet<u64> = BTreeSet::new();
    {
        let prev = PREV_POINTER_IDS.with(|s| s.borrow().clone());
        for t in &ts {
            if is_draining(t.id) {
                continue;
            }
            now.insert(t.id);
            let live = !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled);
            if live {
                down = true;
                if live_pos.is_none() {
                    live_pos = Some(t.position);
                }
            }
            if !prev.contains(&t.id) {
                // New pointer id: a fresh finger (any phase — Android is free to
                // skip the Started) or a complete fast tap in one batch.
                pressed = true;
                if press_pos.is_none() {
                    press_pos = Some(t.position);
                }
            }
        }
    }
    PREV_POINTER_IDS.with(|s| *s.borrow_mut() = now);
    if let Some(pos) = press_pos.or(live_pos) {
        (pos, pressed, down)
    } else {
        (
            Vec2::from(mouse_position()),
            is_mouse_button_pressed(MouseButton::Left),
            is_mouse_button_down(MouseButton::Left),
        )
    }
}

thread_local! {
    static DRAINING_IDS: RefCell<BTreeSet<u64>> = RefCell::new(BTreeSet::new());
    static PREV_POINTER_IDS: RefCell<BTreeSet<u64>> = RefCell::new(BTreeSet::new());
}

fn is_draining(id: u64) -> bool {
    DRAINING_IDS.with(|s| s.borrow().contains(&id))
}

/// Mark every currently-held touch finger as "draining": it will be ignored by
/// [`pointer_state`] for click/press purposes until the finger lifts. Use this
/// when entering a modal menu/chapters/inventory so the finger that opened the
/// modal cannot accidentally hit a button and immediately close it.
pub fn drain_active_touches() {
    let ts: Vec<TouchPoint> = touches().into_iter().map(Into::into).collect();
    DRAINING_IDS.with(|s| {
        let mut s = s.borrow_mut();
        for t in &ts {
            if matches!(t.phase, TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary) {
                s.insert(t.id);
            }
        }
        let live: BTreeSet<u64> = ts
            .iter()
            .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
            .map(|t| t.id)
            .collect();
        s.retain(|id| live.contains(id));
    });
    // Also seed PREV_POINTER_IDS with every id currently present (ANY phase):
    // a finger already held — or a fast tap that just completed and only exists
    // as an Ended point — must not fire as a fresh press on the modal's first
    // frame.
    PREV_POINTER_IDS.with(|s| {
        *s.borrow_mut() = ts.iter().map(|t| t.id).collect();
    });
}

/// Clear all drain state. Called implicitly when the drained fingers lift,
/// or explicitly when returning to a state where leftover fingers should be
/// treated as fresh (e.g. entering gameplay from the launcher).
pub fn clear_drain() {
    DRAINING_IDS.with(|s| s.borrow_mut().clear());
    PREV_POINTER_IDS.with(|s| s.borrow_mut().clear());
}

/// Seed the per-frame touch-id tracker with the fingers currently on screen.
/// Used when entering a fresh screen (e.g. the launcher) so that already-held
/// fingers aren't falsely reported as a new "press" on the very first frame.
pub fn seed_pointer_state() {
    drain_active_touches();
    // drain_active_touches both drains AND seeds PREV_POINTER_IDS — but we
    // actually don't want to DRAIN those fingers, only seed the tracker.
    // So drop the draining set it populated.
    DRAINING_IDS.with(|s| s.borrow_mut().clear());
}

// Keep DRAINING_IDS trimmed using the per-frame `points` slice (caller already
// has it from `touches()`). Does NOT re-read `touches()` so unit tests that
// drive TouchState::update with synthetic events don't need a GL context.
pub fn tick_drain_from(points: &[TouchPoint]) {
    DRAINING_IDS.with(|s| {
        let live: BTreeSet<u64> = points
            .iter()
            .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
            .map(|t| t.id)
            .collect();
        s.borrow_mut().retain(|id| live.contains(id));
    });
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchPoint {
    pub id: u64,
    pub phase: TouchPhase,
    pub position: Vec2,
}

impl From<Touch> for TouchPoint {
    fn from(t: Touch) -> Self {
        Self {
            id: t.id,
            phase: t.phase,
            position: t.position,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TouchContext {
    pub in_gameplay: bool,
    pub paused: bool,
    pub inventory_open: bool,
    pub help_open: bool,
    pub alive: bool,
    pub swimming: bool,
    pub climbing_rope: bool,
    pub flying: bool,
    pub dialogue_active: bool,
    pub cinematic_active: bool,
    pub can_interact: bool,
    /// true solo en el editor de controles: dibuja tambien la pildora
    /// de saltar escena para poder moverla/escalarla.
    pub editor: bool,
}

/// Per-button / per-joystick layout customization persisted in `Preferences::touch_layout`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchControlCustom {
    /// Horizontal offset as a fraction of screen width (-1.0 .. +1.0).
    pub offset_x: f32,
    /// Vertical offset as a fraction of screen height (-1.0 .. +1.0).
    pub offset_y: f32,
    /// Individual size multiplier for this control (0.4 .. 2.2).
    pub scale: f32,
    /// Individual opacity multiplier for this control (0.1 .. 1.0).
    pub opacity: f32,
    /// Whether this control is visible and active on the touch HUD.
    pub visible: bool,
}

impl Default for TouchControlCustom {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            opacity: 1.0,
            visible: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchElement {
    Stick,
    Button(TouchButton),
}

impl TouchElement {
    pub const ALL: [Self; 19] = [
        Self::Stick,
        Self::Button(TouchButton::PrimaryAttack),
        Self::Button(TouchButton::AlternateAttack),
        Self::Button(TouchButton::Jump),
        Self::Button(TouchButton::Interact),
        Self::Button(TouchButton::Dive),
        Self::Button(TouchButton::RunLock),
        Self::Button(TouchButton::Hint),
        Self::Button(TouchButton::PrevToy),
        Self::Button(TouchButton::Inventory),
        Self::Button(TouchButton::NextToy),
        Self::Button(TouchButton::Menu),
        Self::Button(TouchButton::Chapters),
        Self::Button(TouchButton::ViewToggle),
        Self::Button(TouchButton::Help),
        Self::Button(TouchButton::Recover),
        Self::Button(TouchButton::QuickSave),
        Self::Button(TouchButton::QuickLoad),
        Self::Button(TouchButton::SkipScene),
    ];

    pub const fn config_key(self) -> &'static str {
        match self {
            Self::Stick => "stick",
            Self::Button(b) => b.config_key(),
        }
    }

    pub fn title(self) -> String {
        let (en, es) = match self {
            Self::Stick => ("Movement Joystick (STICK)", "Joystick de movimiento (STICK)"),
            Self::Button(TouchButton::PrimaryAttack) => {
                ("Primary Attack (ATK 1)", "Ataque principal (ATAQUE 1)")
            }
            Self::Button(TouchButton::AlternateAttack) => {
                ("Alternate Attack (ATK 2)", "Ataque alternativo (ATAQUE 2)")
            }
            Self::Button(TouchButton::Jump) => {
                ("Jump / Climb / Rise (JUMP)", "Saltar / Escalar / Subir (SALTO)")
            }
            Self::Button(TouchButton::Interact) => {
                ("Interact / Use (USE)", "Interactuar / Usar (USAR)")
            }
            Self::Button(TouchButton::Dive) => {
                ("Crouch / Dive (CROUCH)", "Agacharse / Bucear (AGACHARSE)")
            }
            Self::Button(TouchButton::RunLock) => {
                ("Run / Sprint Lock (RUN)", "Correr / Bloqueo de sprint (CORRER)")
            }
            Self::Button(TouchButton::Hint) => {
                ("Cheshire Cat Hint (CAT)", "Pista de Cheshire (GATO)")
            }
            Self::Button(TouchButton::PrevToy) => {
                ("Previous Toy (< TOY)", "Juguete anterior (< JUGUETE)")
            }
            Self::Button(TouchButton::Inventory) => {
                ("Toy Inventory (TOYS)", "Inventario de juguetes (JUGUETES)")
            }
            Self::Button(TouchButton::NextToy) => {
                ("Next Toy (TOY >)", "Juguete siguiente (JUGUETE >)")
            }
            Self::Button(TouchButton::Menu) => {
                ("Pause / Main Menu (MENU)", "Pausa / Menu principal (MENU)")
            }
            Self::Button(TouchButton::Chapters) => {
                ("Chapters / Map (MAP)", "Capitulos / Mapa (MAPA)")
            }
            Self::Button(TouchButton::ViewToggle) => {
                ("Camera View Toggle (VIEW)", "Cambiar vista de camara (VISTA)")
            }
            Self::Button(TouchButton::Help) => ("Help Overlay (HELP)", "Ayuda (AYUDA)"),
            Self::Button(TouchButton::Recover) => {
                ("Safe Footing (FOOT)", "Pie seguro (PIE)")
            }
            Self::Button(TouchButton::QuickSave) => {
                ("Quick Save (SAVE)", "Guardado rapido (GUARDAR)")
            }
            Self::Button(TouchButton::QuickLoad) => {
                ("Quick Load (LOAD)", "Carga rapida (CARGAR)")
            }
            Self::Button(TouchButton::SkipScene) => {
                ("Skip Cutscene (SKIP)", "Saltar escena (SALTAR)")
            }
        };
        etr(en, es)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchButton {
    PrimaryAttack = 0,
    AlternateAttack = 1,
    Jump = 2,
    Interact = 3,
    Dive = 4,
    RunLock = 5,
    Hint = 6,
    PrevToy = 7,
    NextToy = 8,
    Inventory = 9,
    ViewToggle = 10,
    Help = 11,
    Recover = 12,
    QuickSave = 13,
    QuickLoad = 14,
    SkipScene = 15,
    Menu = 16,
    Chapters = 17,
}

impl TouchButton {
    const fn bit(self) -> u32 {
        1 << (self as u8)
    }

    pub const fn config_key(self) -> &'static str {
        match self {
            Self::PrimaryAttack => "atk1",
            Self::AlternateAttack => "atk2",
            Self::Jump => "jump",
            Self::Interact => "use",
            Self::Dive => "dive",
            Self::RunLock => "run",
            Self::Hint => "hint",
            Self::PrevToy => "prev_toy",
            Self::NextToy => "next_toy",
            Self::Inventory => "toys",
            Self::ViewToggle => "view",
            Self::Help => "help",
            Self::Recover => "foot",
            Self::QuickSave => "save",
            Self::QuickLoad => "load",
            Self::SkipScene => "skip",
            Self::Menu => "menu",
            Self::Chapters => "map",
        }
    }

    fn allows_look_drag(self) -> bool {
        matches!(
            self,
            Self::PrimaryAttack | Self::AlternateAttack | Self::Jump | Self::Dive
        )
    }

    fn binding_name(self, alive: bool) -> Option<&'static str> {
        match self {
            Self::PrimaryAttack => Some("Mouse 1"),
            Self::AlternateAttack => Some("Mouse 2"),
            Self::Jump => Some("Space"),
            Self::Interact => Some("E"),
            Self::Dive => Some("Ctrl"),
            Self::RunLock => Some("Shift"),
            Self::Hint => Some("C"),
            Self::PrevToy => Some("Wheel Up"),
            Self::NextToy => Some("Wheel Down"),
            Self::Inventory => Some("I"),
            Self::ViewToggle => Some("V"),
            Self::Help => Some("H"),
            Self::Recover => Some(if alive { "R" } else { "Enter" }),
            Self::QuickSave => Some("F5"),
            Self::QuickLoad => Some("F9"),
            Self::SkipScene => Some("Enter"),
            Self::Chapters => Some("Tab"),
            Self::Menu => None,
        }
    }
}

#[derive(Clone, Copy)]
struct ButtonRegion {
    button: TouchButton,
    center: Vec2,
    radius: f32,
    rect: Option<Rect>,
    label: &'static str,
    highlight: bool,
    opacity: f32,
    visible: bool,
    modal: bool,
}

impl ButtonRegion {
    fn circle(
        button: TouchButton,
        center: Vec2,
        radius: f32,
        label: &'static str,
        highlight: bool,
    ) -> Self {
        Self {
            button,
            center,
            radius,
            rect: None,
            label,
            highlight,
            opacity: 1.0,
            visible: true,
            modal: false,
        }
    }

    fn pill(button: TouchButton, rect: Rect, label: &'static str, highlight: bool) -> Self {
        Self {
            button,
            center: rect.center(),
            radius: rect.w.max(rect.h) * 0.5,
            rect: Some(rect),
            label,
            highlight,
            opacity: 1.0,
            visible: true,
            modal: false,
        }
    }

    fn pill_modal(button: TouchButton, rect: Rect, label: &'static str, highlight: bool) -> Self {
        let mut s = Self::pill(button, rect, label, highlight);
        s.modal = true;
        s
    }

    fn apply_custom(&mut self, prefs: &Preferences, w: f32, h: f32) {
        // Caza .20 (#15): sin retorno temprano para modales. La pildora
        // de saltar escena se mueve/escala/oculta en el editor como las
        // demas, y ese custom DEBE verse en juego: antes se ignoraba y
        // la personalizacion no hacia nada. Las otras dos pildoras
        // modales (reintentar, cerrar juguetes) se crean DESPUES del
        // bucle apply_custom de su rama, asi que siguen en su posicion
        // fijada por el juego.
        let custom = prefs.touch_control(self.button.config_key());
        let scale = custom.scale.clamp(0.4, 2.2);
        self.opacity = custom.opacity.clamp(0.1, 1.0);
        self.visible = custom.visible;
        let shift = vec2(custom.offset_x * w, custom.offset_y * h);
        if let Some(r) = self.rect {
            let nw = r.w * scale;
            let nh = r.h * scale;
            let cx = (r.center().x + shift.x).clamp(nw * 0.5 + 4., (w - nw * 0.5 - 4.).max(nw * 0.5 + 4.));
            let cy = (r.center().y + shift.y).clamp(nh * 0.5 + 4., (h - nh * 0.5 - 4.).max(nh * 0.5 + 4.));
            self.center = vec2(cx, cy);
            self.radius = nw.max(nh) * 0.5;
            self.rect = Some(Rect::new(cx - nw * 0.5, cy - nh * 0.5, nw, nh));
        } else {
            let nr = self.radius * scale;
            let cx = (self.center.x + shift.x).clamp(nr + 4., (w - nr - 4.).max(nr + 4.));
            let cy = (self.center.y + shift.y).clamp(nr + 4., (h - nr - 4.).max(nr + 4.));
            self.center = vec2(cx, cy);
            self.radius = nr;
        }
    }

    fn contains(&self, p: Vec2) -> bool {
        if let Some(r) = self.rect {
            let pad = 4.;
            Rect::new(r.x - pad, r.y - pad, r.w + pad * 2., r.h + pad * 2.).contains(p)
        } else {
            // Hit un poco menor que el circulo dibujado (0.88x): en 16:9
            // (1280x720, r = 0.085*720 = 61.2 px) la distancia minima
            // entre centros del cluster es 109 px (JUMP-DIVE) y con el
            // factor viejo 1.12 el diametro tactil era 137 px, asi que un
            // toque en la franja podia disparar el boton vecino. Con 0.88
            // el diametro tactil es ~108 px < 109 px: sin solape. El
            // desempate por orden inverso de dibujo se mantiene por si
            // acaso, pero ya no decide toques normales.
            self.center.distance_squared(p) <= (self.radius * 0.88).powi(2)
        }
    }
}

struct Layout {
    scale: f32,
    stick_default: Vec2,
    stick_radius: f32,
    stick_opacity: f32,
    stick_visible: bool,
    screen: Vec2,
    buttons: Vec<ButtonRegion>,
}

impl Layout {
    fn build(screen: Vec2, prefs: &Preferences, ctx: TouchContext) -> Self {
        let (w, h) = (screen.x.max(320.), screen.y.max(240.));
        let base_scale = (h / 720.).clamp(0.65, 2.2).min(w / 1080.).max(0.55);
        let s = base_scale * prefs.touch_scale.clamp(0.6, 1.6);
        // "All Size": el slider global (touch_scale 0.6-1.6) multiplica el
        // tamano visible de TODO: joystick, plaquitas, medallones y
        // juguetes. Antes solo alimentaba grosores y fuentes, asi que el
        // slider no agrandaba nada.
        let gs = prefs.touch_scale.clamp(0.6, 1.6);
        // v0.32.0.24 (error 1): All Size agranda los radios pero los
        // centros son fijos, asi que a gs > ~1.0 los circulos tactiles
        // (radio * 0.88, ver ButtonRegion::contains) del cluster se
        // cruzan: a 1280x720 SALTAR-AGACHARSE estan a 109,4 px y la suma
        // de radios tactiles es 107,7*gs, asi que el solape empieza en
        // gs ~= 1,02 y un toque entre ambos dispara siempre AGACHARSE
        // (ultimo dibujado). El crecimiento efectivo de cada grupo de
        // medallones se capa a lo que cabe entre sus centros mas cercanos
        // (margen 3%): a All Size 1.0 nada cambia (el layout aprobado),
        // y al subir el slider los medallones simplemente dejan de crecer
        // antes de solaparse. CORRE no necesita capa: su unico vecino es
        // el stick, y en juego los botones se comprueban antes que la
        // zona del stick (assign_new_touch), asi que un toque en CORRE
        // siempre llega a CORRE. Los retoques del editor (apply_custom)
        // pueden mover/escalar botones a mano y quedan fuera de esta
        // capa: son decision del usuario.
        // v0.32.0.26 (caza 2, error N1): el suelo 1.0 de la capa suponia
        // que a gs = 1.0 nunca hay solape, y eso solo es verdad si el
        // aspecto es >= ~1,75. La distancia SALTAR-AGACHARSE es casi
        // toda horizontal (dx = 0,085*w, dy = 0,016*h), asi que al
        // estrecharse la pantalla se acorta mientras el radio (0,085*h)
        // no cambia: a 1920x1200 ya se solapan 15,2 px a 1.0, a 1024x768
        // 27,0 px y en un plegable 2208x1768 hasta 74,7 px. Por eso el
        // suelo solo vale 1.0 cuando a 1.0 NO hay solape (la distancia
        // minima entre centros es >= la suma de radios tactiles); cuando
        // a 1.0 ya hay solape, la capa baja de 1.0 lo justo para
        // deshacerlo (margen 3%, suelo 0,5 para no desvanecer los
        // medallones en aspectos extremos). A 1280x720, 1600x720 y
        // 2340x1080 nada cambia: ahi min >= suma de radios y el suelo
        // sigue siendo 1.0, asi que el layout aprobado queda exacto.
        let capped_gs = |centers: &[(f32, f32)], r_base: f32| -> f32 {
            let mut min = f32::MAX;
            for i in 0..centers.len() {
                for j in i + 1..centers.len() {
                    let dx = (centers[i].0 - centers[j].0) * w;
                    let dy = (centers[i].1 - centers[j].1) * h;
                    min = min.min((dx * dx + dy * dy).sqrt());
                }
            }
            // Suma de radios tactiles a escala g: 2 * r_base * 0.88 * g.
            let cap = 0.97 * min / (2. * r_base * 0.88);
            // Solo se baja de 1.0 si a 1.0 ya hay solape real.
            cap.max(if min < 2. * r_base * 0.88 { 0.5 } else { 1. })
        };
        let gs_cluster = gs.min(capped_gs(
            &[
                (0.915, 0.756),
                (0.847, 0.880),
                (0.847, 0.585),
                (0.780, 0.709),
                (0.932, 0.569),
                (0.760, 0.879),
            ],
            0.085 * h,
        ));
        let gs_toy = gs.min(capped_gs(
            &[(0.44, 0.92), (0.50, 0.92), (0.56, 0.92)],
            0.052 * h,
        ));
        let left_handed = prefs.touch_left_handed;
        let mirror_x = |x: f32| if left_handed { w - x } else { x };

        let stick_custom = prefs.touch_control("stick");
        // Final HUD (user's Canva arrangement, measured on 2048x945):
        // big stick bottom-left, centre 14.6% W / 79.9% H, radius 16.0% H.
        let stick_radius = 0.160 * h * gs * stick_custom.scale.clamp(0.4, 2.2);
        let raw_stick = vec2(mirror_x(0.146 * w), 0.799 * h)
            + vec2(stick_custom.offset_x * w, stick_custom.offset_y * h);
        let stick_default = vec2(
            raw_stick
                .x
                .clamp(stick_radius + 8., (w - stick_radius - 8.).max(stick_radius + 8.)),
            raw_stick
                .y
                .clamp(stick_radius + 8., (h - stick_radius - 8.).max(stick_radius + 8.)),
        );
        let stick_opacity = stick_custom.opacity.clamp(0.1, 1.0);
        let stick_visible = stick_custom.visible;
        let mut buttons = Vec::with_capacity(18);

        // Top utility bar (leaves top-center clear for boss health meters).
        // Small plaques like the originals, text small enough to fit, a bit
        // more separated (gap 1.4% W) and a bit more to the centre (left
        // group starts at 4.0% W, right group at 76.0% W) — not in the corner.
        // Labels in Spanish (user report 2026-12-09: the English plaques
        // looked like the old buttons were still there). NOTE: "MENU" stays
        // without accent — the game's Asrafel bitmap font has NO glyph for
        // uppercase É (fonts/asrafel.ritualfont index 201 = -1), so "MENÚ"
        // would render as "MEN". All other labels are plain ASCII.
        let top_y = 0.017 * h;
        let pill_h = 0.030 * h * gs;
        let pill_w = 0.041 * w * gs;
        let gap = 0.014 * w;
        // Caza .20 (#16): la pildora se ensancha segun su etiqueta.
        // Con All Size al minimo (0,6) la pildora era de 31,5 px y
        // "REINTENTAR" quedaba a ~4,5 px, ilegible. El ancho es el
        // mayor entre el base y el texto medido (fuente del dibujo,
        // minimo 11 px) mas un margen; con tope 0.11*w por pildora
        // para que los grupos no se solapen en pantallas chicas.
        // Cada grupo se coloca acumulando anchos, y el grupo derecho
        // se desplaza a la izquierda lo justo si se saldria de la
        // pantalla; las posiciones base no cambian cuando todo cabe.
        let plaque_font = (pill_h * 0.52).clamp(11., 28.);
        let pill_w_for = |label: &str| {
            // Ancho estimado sin medir con la fuente (Layout::build
            // tambien corre en tests sin contexto macroquad, y
            // measure_text ahi rompe): Verdana ~0.62*fuente por
            // caracter (medido: "REINTENTAR" suma 71 px a 12 px
            // nativos = 0.59x; 0.62 deja margen para las mayusculas
            // anchas). Mas 10*s de margen interior (el dibujo reserva
            // 8*s). El factor esta ajustado para NO ensanchar nada a
            // tamano normal: el layout aprobado v19 fija las 7
            // plaquitas en 0.041*W y el test lo comprueba; solo crece
            // la pildora cuando la etiqueta no cabe (All Size bajo).
            let tw = label.chars().count() as f32 * plaque_font * 0.62;
            pill_w.max(tw + 10. * s).min(0.11 * w)
        };
        let mut x = 0.040 * w;
        for (btn, label, highlight) in [
            (TouchButton::Menu, "MENU", false),
            (TouchButton::Chapters, "MAPA", false),
            (TouchButton::ViewToggle, "VISTA", false),
            (TouchButton::Help, "AYUDA", ctx.help_open),
        ] {
            let pw = pill_w_for(label);
            buttons.push(ButtonRegion::pill(
                btn,
                Rect::new(x, top_y, pw, pill_h),
                label,
                highlight,
            ));
            x += pw + gap;
        }

        let right_labels = [
            (
                TouchButton::Recover,
                if ctx.alive { "PIE" } else { "REINTENTAR" },
                !ctx.alive,
            ),
            (TouchButton::QuickSave, "GUARDAR", false),
            (TouchButton::QuickLoad, "CARGAR", false),
        ];
        let right_widths: Vec<f32> = right_labels
            .iter()
            .map(|(_, label, _)| pill_w_for(label))
            .collect();
        let right_total: f32 =
            right_widths.iter().sum::<f32>() + gap * (right_widths.len() - 1) as f32;
        let mut rx = (0.760 * w).min(w - 8. - right_total);
        for ((btn, label, highlight), pw) in
            right_labels.into_iter().zip(right_widths.into_iter())
        {
            buttons.push(ButtonRegion::pill(
                btn,
                Rect::new(rx, top_y, pw, pill_h),
                label,
                highlight,
            ));
            rx += pw + gap;
        }

        // v0.32.0.23: la pildora "MANTEN PARA SALTAR" ya no aparece en
        // juego (ni en cinematicas ni en la intro): el usuario la quito
        // porque no le servia, y el salto vuelve a ser solo aplastar la
        // pantalla (any_touch_down). En el editor sigue apareciendo
        // como boton normal para moverla, escalarla u ocultarla.
        if ctx.editor {
            // En el editor la pildora de saltar escena se dibuja como
            // boton normal (no modal) en su misma posicion, para poder
            // moverla, escalarla y ocultarla como los demas.
            buttons.push(ButtonRegion::pill(
                TouchButton::SkipScene,
                Rect::new(w - 196. * s, 58. * s, 178. * s, 38. * s),
                "MANTEN PARA SALTAR",
                true,
            ));
        }

        if !ctx.alive {
            for b in &mut buttons {
                b.apply_custom(prefs, w, h);
            }
            buttons.push(ButtonRegion::pill_modal(
                TouchButton::Recover,
                // Caza .20 (#21): debajo del panel de muerte (hud.rs:
                // y = h*0.34, alto 145*overlay_scale), no a 156*s fijo.
                // Con la y vieja la pildora solapaba el panel 15 px a
                // 1024x600 y 25 px a 800x480. La escala se calcula con
                // w/h (misma formula que overlay_scale) para no pedir
                // el tamano de pantalla a macroquad aqui: Layout::build
                // tambien corre en tests sin contexto.
                Rect::new(
                    (w - 220. * s) * 0.5,
                    h * 0.34
                        + 145. * (h / 900.).max(1.).min(w / 900.).clamp(0.6, 4.)
                        + 12. * s,
                    220. * s,
                    44. * s,
                ),
                "TOCA PARA REINTENTAR",
                true,
            ));
            return Self {
                scale: s,
                stick_default,
                stick_radius,
                stick_opacity,
                stick_visible,
                screen: vec2(w, h),
                buttons,
            };
        }

        if ctx.inventory_open {
            for b in &mut buttons {
                b.apply_custom(prefs, w, h);
            }
            buttons.push(ButtonRegion::pill_modal(
                TouchButton::Inventory,
                Rect::new((w - 180. * s) * 0.5, h - 56. * s, 180. * s, 40. * s),
                "CERRAR JUGUETES",
                true,
            ));
            return Self {
                scale: s,
                stick_default,
                stick_radius,
                stick_opacity,
                stick_visible,
                screen: vec2(w, h),
                buttons,
            };
        }

        // Bottom-center toy selector: three separate round medallions, not
        // pills — JUGUETE 1/2/3 in the user's arrangement, centres 44/50/56%
        // W at 92% H, radius 5.2% H, with air between them. Functions
        // UNCHANGED: previous toy / toy inventory / next toy (the toy icons
        // are decorative, exactly as approved in the mockup).
        let toy_r = 0.052 * h * gs_toy;
        for (btn, fx, label) in [
            (TouchButton::PrevToy, 0.44, "< JUGUETE"),
            (TouchButton::Inventory, 0.50, "JUGUETES"),
            (TouchButton::NextToy, 0.56, "JUGUETE >"),
        ] {
            buttons.push(ButtonRegion::circle(
                btn,
                vec2(fx * w, 0.92 * h),
                toy_r,
                label,
                false,
            ));
        }

        // CORRER: one round button only — White Rabbit medallion, left edge
        // above the stick, centre 5.0% W / 53.0% H (where the user marked
        // white), radius 5.9% H. The old "RUN" pill is GONE, not hidden
        // behind this one: this is the single RunLock region.
        buttons.push(ButtonRegion::circle(
            TouchButton::RunLock,
            vec2(mirror_x(0.05 * w), 0.53 * h),
            0.059 * h * gs,
            "CORRE",
            false,
        ));

        // Action cluster on the opposite thumb side — the user's 2x3 grid,
        // measured on 2048x945 (centres in % W / % H, radius 8.5% H each):
        // top row JUMP (dice) 84.7/58.5 + CROUCH (jackbomb) 93.2/56.9,
        // middle USE (teapot) 78.0/70.9 + ATK 1 (Vorpal Blade) 91.5/75.6,
        // bottom CAT (Cheshire face) 76.0/87.9 + ATK 2 (cards) 84.7/88.0.
        // Round, icon-only, a little transparent like the stick — the same
        // single draw pass replaces the old buttons; nothing of the old
        // cluster is drawn underneath.
        let jump_label = if ctx.swimming {
            "SUBIR"
        } else if ctx.climbing_rope {
            "ESCALAR"
        } else if ctx.flying {
            "ARRIBA"
        } else {
            "SALTAR"
        };
        let use_label = if ctx.dialogue_active {
            "SIGUIENTE"
        } else if ctx.climbing_rope {
            "SOLTAR"
        } else {
            "USAR"
        };
        let dive_label = if ctx.swimming {
            "BUCEAR"
        } else if ctx.climbing_rope || ctx.flying {
            "BAJAR"
        } else {
            "AGACHARSE"
        };
        buttons.push(ButtonRegion::circle(
            TouchButton::PrimaryAttack,
            vec2(mirror_x(0.915 * w), 0.756 * h),
            0.085 * h * gs_cluster,
            "ATK 1",
            false,
        ));
        buttons.push(ButtonRegion::circle(
            TouchButton::AlternateAttack,
            vec2(mirror_x(0.847 * w), 0.880 * h),
            0.085 * h * gs_cluster,
            "ATK 2",
            false,
        ));
        buttons.push(ButtonRegion::circle(
            TouchButton::Jump,
            vec2(mirror_x(0.847 * w), 0.585 * h),
            0.085 * h * gs_cluster,
            jump_label,
            ctx.swimming || ctx.climbing_rope,
        ));
        buttons.push(ButtonRegion::circle(
            TouchButton::Interact,
            vec2(mirror_x(0.780 * w), 0.709 * h),
            0.085 * h * gs_cluster,
            use_label,
            ctx.can_interact || ctx.dialogue_active,
        ));
        buttons.push(ButtonRegion::circle(
            TouchButton::Dive,
            vec2(mirror_x(0.932 * w), 0.569 * h),
            0.085 * h * gs_cluster,
            dive_label,
            ctx.swimming || ctx.climbing_rope || ctx.flying,
        ));
        buttons.push(ButtonRegion::circle(
            TouchButton::Hint,
            vec2(mirror_x(0.760 * w), 0.879 * h),
            0.085 * h * gs_cluster,
            "GATO",
            false,
        ));

        for b in &mut buttons {
            b.apply_custom(prefs, w, h);
        }
        // MENÚ nunca se oculta: es la única forma táctil de abrir el menú
        // (sin él solo quedaría teclado Esc/Back o Start del mando).
        for b in &mut buttons {
            if b.button == TouchButton::Menu {
                b.visible = true;
            }
        }

        Self {
            scale: s,
            stick_default,
            stick_radius,
            stick_opacity,
            stick_visible,
            screen: vec2(w, h),
            buttons,
        }
    }

    fn hit_button(&self, p: Vec2) -> Option<TouchButton> {
        self.buttons
            .iter()
            .rev()
            .find(|b| b.visible && b.contains(p))
            .map(|b| b.button)
    }

    fn hit_editor_element(&self, p: Vec2) -> Option<TouchElement> {
        if let Some(b) = self.buttons.iter().rev().find(|b| !b.modal && b.contains(p)) {
            return Some(TouchElement::Button(b.button));
        }
        if self.stick_default.distance_squared(p) <= (self.stick_radius * 1.08).powi(2) {
            return Some(TouchElement::Stick);
        }
        None
    }

    fn in_stick_zone(&self, p: Vec2) -> bool {
        if !self.stick_visible {
            return false;
        }
        // Zona del joystick flotante (v0.32.0.27, como lo explico el
        // usuario: la pantalla es un rectangulo partido en 4 partes,
        // y el joystick usa SOLO el cuarto inferior izquierdo).
        // Solo dentro de ese cuarto se activa y se mueve; en los
        // otros tres cuartos el dedo es camara o botones. Si el
        // editor/zurdo pone el reposo a la derecha, el cuarto es el
        // inferior derecho, el espejo del mismo cuarto.
        let on_move_side = if self.stick_default.x <= self.screen.x * 0.5 {
            p.x < self.screen.x * 0.5
        } else {
            p.x > self.screen.x * 0.5
        };
        on_move_side && p.y > self.screen.y * 0.5
    }

    /// Donde puede ponerse el centro flotante del joystick: donde
    /// cae el dedo, siempre dentro de su cuarto (inferior izquierdo
    /// en la posicion de siempre), recortado ademas para que el
    /// dibujo quepa entero en pantalla. Nunca aparece en el centro,
    /// a la derecha ni arriba con las plaquitas.
    fn clamp_stick_origin(&self, p: Vec2) -> Vec2 {
        let r = self.stick_radius;
        // El dibujo entero dentro del cuarto: el centro se recorta
        // un radio antes de los bordes internos, para que el circulo
        // no se asome al centro ni a la mitad de arriba.
        let (min_x, max_x) = if self.stick_default.x <= self.screen.x * 0.5 {
            (r + 8., (self.screen.x * 0.5 - r).max(r + 8.))
        } else {
            (
                (self.screen.x * 0.5 + r).min(self.screen.x - r - 8.),
                self.screen.x - r - 8.,
            )
        };
        let min_y = (self.screen.y * 0.5 + r).min(self.screen.y - r - 8.);
        vec2(
            p.x.clamp(min_x, max_x.max(min_x)),
            p.y.clamp(min_y, (self.screen.y - r - 8.).max(min_y)),
        )
    }
}

#[derive(Default)]
pub struct TouchState {
    pub context: TouchContext,
    stick_touch: Option<u64>,
    stick_origin: Vec2,
    stick_pos: Vec2,
    move_axis: Vec2,
    look_touch: Option<u64>,
    look_prev: Vec2,
    look_delta: Vec2,
    button_touches: BTreeMap<u64, TouchButton>,
    suppressed_ids: BTreeSet<u64>,
    down: u32,
    pressed: u32,
    tapped: bool,
    pub sprint_locked: bool,
    had_touch_input: bool,
}

impl TouchState {
    pub fn set_context(&mut self, context: TouchContext) {
        // Caza .20 (#28): morir desbloquea el sprint. Sin esto, el
        // bloqueo sobrevivía a la muerte y al reintentar Alice volvía
        // a correr sola al moverse, sin haber tocado CORRE.
        if self.context.alive && !context.alive {
            self.sprint_locked = false;
        }
        self.context = context;
    }

    pub fn had_touch(&self) -> bool {
        self.had_touch_input
    }

    pub fn active_touches(&self) -> bool {
        self.stick_touch.is_some()
            || self.look_touch.is_some()
            || !self.button_touches.is_empty()
            || self.down != 0
    }

    pub fn any_touch_down(&self) -> bool {
        self.active_touches()
    }

    pub fn menu_pressed(&self) -> bool {
        self.ui_pressed(KeyCode::Escape)
    }

    /// True when a fresh tap landed anywhere this frame — including *fast taps*
    /// that only ever appear as a single Ended point (see [`pointer_state`]).
    /// Computed in [`TouchState::update`] from the same batch the HUD uses.
    pub fn screen_tapped(&self) -> bool {
        self.tapped || is_mouse_button_pressed(MouseButton::Left)
    }

    pub fn suppress(&mut self) {
        if let Some(id) = self.stick_touch.take() {
            self.suppressed_ids.insert(id);
        }
        if let Some(id) = self.look_touch.take() {
            self.suppressed_ids.insert(id);
        }
        for id in self.button_touches.keys().copied().collect::<Vec<_>>() {
            self.suppressed_ids.insert(id);
        }
        self.button_touches.clear();
        self.move_axis = Vec2::ZERO;
        self.look_delta = Vec2::ZERO;
        self.down = 0;
        self.pressed = 0;
        // Caza .20 (#28): abrir un menu (o perder el foco, o apagar
        // el tactil) desbloquea el sprint. Sin esto, al volver del
        // menu Alice seguia corriendo sin haber tocado CORRE.
        self.sprint_locked = false;
    }

    fn assign_new_touch(
        &mut self,
        t: &TouchPoint,
        layout: &Layout,
        _screen: Vec2,
        can_press_buttons: bool,
    ) {
        // Try to claim this touch as a button / stick / look finger.
        // Order: button hit first, then stick zone, then look (camera drag).
        // When `can_press_buttons` is false (i.e. we are picking up an
        // orphaned Moved/Stationary event after a suppress/menu boundary),
        // skip button claims. A real button press always arrives as Started
        // (or a fast Ended tap) in the same batch — re-binding a lingering
        // held finger as a new button press would auto-close menus and
        // re-fire HUD actions the user never re-tapped.
        if can_press_buttons {
            if let Some(button) = layout.hit_button(t.position) {
                if button == TouchButton::RunLock {
                    // Run is a pure toggle: each press flips the lock. The finger does NOT
                    // hold it down — sprint only stays on while `sprint_locked` is true.
                    self.sprint_locked = !self.sprint_locked;
                }
                self.button_touches.insert(t.id, button);
                if button.allows_look_drag() && self.look_touch.is_none() {
                    self.look_touch = Some(t.id);
                    self.look_prev = t.position;
                }
                return;
            }
        }
        if self.stick_touch.is_none() && layout.in_stick_zone(t.position) {
            self.stick_touch = Some(t.id);
            // Joystick FLOTANTE (v0.32.0.27, como los juegos de
            // ahora, pedido del usuario): el centro nace donde cae
            // el dedo dentro de su zona, no en un lugar estatico, y
            // sigue el arrastre (ver update). El tamano visual no
            // cambia; al soltar vuelve a su posicion de reposo, la
            // del editor (layout.stick_default).
            self.stick_origin = layout.clamp_stick_origin(t.position);
            self.stick_pos = self.stick_origin;
            self.move_axis = Vec2::ZERO;
            return;
        }
        if self.look_touch.is_none() {
            self.look_touch = Some(t.id);
            self.look_prev = t.position;
        }
    }

    pub fn update(
        &mut self,
        points: &[TouchPoint],
        screen: Vec2,
        prefs: &Preferences,
        focused: bool,
    ) {
        self.look_delta = Vec2::ZERO;
        self.tapped = false;
        // Trim global drain list each gameplay frame so lifted fingers stop being filtered.
        tick_drain_from(points);
        if !focused || prefs.touch_mode == TouchMode::Off {
            self.suppress();
            return;
        }
        if !points.is_empty() {
            self.had_touch_input = true;
        }

        let live_ids: BTreeSet<u64> = points
            .iter()
            .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
            .map(|t| t.id)
            .collect();
        self.suppressed_ids.retain(|id| live_ids.contains(id));

        let layout = Layout::build(screen, prefs, self.context);

        // First pass: identify rapid taps so their `pressed` edge always fires
        // even if finger-down and finger-up happen within the same event batch.
        let mut started_ids: BTreeSet<u64> = BTreeSet::new();
        let mut ended_ids: BTreeSet<u64> = BTreeSet::new();
        let mut orphan_end_ids: BTreeSet<u64> = BTreeSet::new();
        for t in points {
            if self.suppressed_ids.contains(&t.id) || !t.position.is_finite() {
                continue;
            }
            let known = self.stick_touch == Some(t.id)
                || self.look_touch == Some(t.id)
                || self.button_touches.contains_key(&t.id);
            match t.phase {
                TouchPhase::Started => {
                    started_ids.insert(t.id);
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    ended_ids.insert(t.id);
                    if !known {
                        orphan_end_ids.insert(t.id);
                    }
                }
                _ => {}
            }
        }
        // A fast tap whose Down and Up both arrive this frame, OR whose Up arrives
        // alone (OS coalesced events / dropped Started). Keep the entry alive for
        // one tick so the pressed edge fires, and release it next frame cleanly.
        let paired_taps: BTreeSet<u64> = &started_ids & &ended_ids;
        let same_frame_taps: BTreeSet<u64> = &paired_taps | &orphan_end_ids;
        self.tapped = !started_ids.is_empty() || !same_frame_taps.is_empty();

        for t in points {
            if self.suppressed_ids.contains(&t.id) || !t.position.is_finite() {
                continue;
            }
            let known = self.stick_touch == Some(t.id)
                || self.look_touch == Some(t.id)
                || self.button_touches.contains_key(&t.id);
            match t.phase {
                TouchPhase::Started => {
                    // A genuine new finger — can press any button/stick/look.
                    self.assign_new_touch(t, &layout, screen, true);
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if !known {
                        // Orphaned motion: Android/miniquad can skip the Started event
                        // (e.g. when multiple fingers land/change within the same frame,
                        // or during a brief app/input hiccup). Claim stick/look drags on
                        // the fly so camera/joystick stay responsive, but DO NOT bind
                        // this to a HUD button — a real button press always arrives as
                        // a Started (or fast Ended tap) event; otherwise a still-held
                        // finger crossing the suppress/menu boundary would re-fire the
                        // Menu button and instantly close the menu we just opened.
                        self.assign_new_touch(t, &layout, screen, false);
                    }
                    if self.stick_touch == Some(t.id) {
                        // Recorrido mas amplio que el dibujo (ver
                        // STICK_TRAVEL_FACTOR): el dedo viaja hasta
                        // 1,5x el radio visual antes de saturar, el
                        // pomo se dibuja en proporcion y la zona
                        // muerta queda en los mismos pixeles de antes.
                        let visual_r = layout.stick_radius.max(1.);
                        let travel_r = visual_r * STICK_TRAVEL_FACTOR;
                        let mut offset = t.position - self.stick_origin;
                        // Flotante: si el dedo se sale del recorrido,
                        // el centro lo sigue lo justo para que el
                        // desplazamiento quede en el maximo, siempre
                        // dentro de su zona (abajo a la izquierda; el
                        // recorte impide que aparezca en el centro, a
                        // la derecha o arriba con las plaquitas).
                        if offset.length() > travel_r {
                            let excess = offset - offset.clamp_length_max(travel_r);
                            self.stick_origin =
                                layout.clamp_stick_origin(self.stick_origin + excess);
                            offset = t.position - self.stick_origin;
                        }
                        let clamped = offset.clamp_length_max(travel_r);
                        self.stick_pos =
                            self.stick_origin + clamped / STICK_TRAVEL_FACTOR;
                        let norm = vec2(offset.x / travel_r, -offset.y / travel_r);
                        let len = norm.length();
                        let deadzone = STICK_DEADZONE / STICK_TRAVEL_FACTOR;
                        if len <= deadzone {
                            self.move_axis = Vec2::ZERO;
                        } else {
                            let scaled =
                                ((len.min(1.) - deadzone) / (1. - deadzone)).clamp(0., 1.);
                            self.move_axis = norm / len * scaled;
                        }
                    }
                    if self.look_touch == Some(t.id) {
                        let delta = t.position - self.look_prev;
                        self.look_prev = t.position;
                        if delta.is_finite() {
                            self.look_delta += delta;
                        }
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if !known {
                        // A tap whose Started was never seen (dropped by OS/driver)
                        // — this can still be a valid quick tap on a button, so allow
                        // button claims here so the pressed edge fires before we
                        // release it below. Moved/Stationary orphans (above) stay
                        // non-button so lingering held fingers don't re-fire HUD taps.
                        self.assign_new_touch(t, &layout, screen, true);
                    }
                    if self.stick_touch == Some(t.id) {
                        self.stick_touch = None;
                        self.move_axis = Vec2::ZERO;
                        // Al soltar, el flotante vuelve a su posicion
                        // de reposo de siempre (la del editor).
                        self.stick_origin = layout.stick_default;
                        self.stick_pos = layout.stick_default;
                    }
                    if self.look_touch == Some(t.id) {
                        self.look_touch = None;
                    }
                    if !same_frame_taps.contains(&t.id) {
                        self.button_touches.remove(&t.id);
                    }
                }
            }
        }

        if self.stick_touch.is_some_and(|id| !live_ids.contains(&id) && !same_frame_taps.contains(&id))
        {
            self.stick_touch = None;
            self.move_axis = Vec2::ZERO;
            self.stick_origin = layout.stick_default;
            self.stick_pos = layout.stick_default;
        }
        if self.look_touch.is_some_and(|id| !live_ids.contains(&id) && !same_frame_taps.contains(&id)) {
            self.look_touch = None;
        }
        self.button_touches
            .retain(|id, _| live_ids.contains(id) || same_frame_taps.contains(id));

        // Compute held-button mask. RunLock is NEVER held by finger pressure —
        // sprint only activates via the toggle (sprint_locked) while moving.
        let mut next_down = 0u32;
        for &button in self.button_touches.values() {
            if button != TouchButton::RunLock {
                next_down |= button.bit();
            }
        }
        if self.sprint_locked && self.move_axis != Vec2::ZERO {
            next_down |= TouchButton::RunLock.bit();
        }
        self.pressed = next_down & !self.down;
        self.down = next_down;
    }

    pub fn move_axis(&self) -> Vec2 {
        self.move_axis
    }

    /// Relative camera rotation in radians for this frame, independent of frame rate.
    pub fn look_radians(&self, screen_height: f32, prefs: &Preferences) -> Vec2 {
        if self.look_delta == Vec2::ZERO {
            return Vec2::ZERO;
        }
        let h = screen_height.max(240.);
        let sens = if prefs.touch_sensitivity.is_finite() && prefs.touch_sensitivity > 0. {
            prefs.touch_sensitivity
        } else {
            1.
        };
        let invert = if prefs.invert_touch { -1. } else { 1. };
        vec2(
            self.look_delta.x / h * LOOK_RADIANS_PER_HEIGHT * sens,
            self.look_delta.y / h * LOOK_RADIANS_PER_HEIGHT * sens * invert,
        )
    }

    pub fn action(&self, original: &str, edge: bool) -> bool {
        let mask = if edge { self.pressed } else { self.down };
        if mask == 0 {
            return false;
        }
        [
            TouchButton::PrimaryAttack,
            TouchButton::AlternateAttack,
            TouchButton::Jump,
            TouchButton::Interact,
            TouchButton::Dive,
            TouchButton::RunLock,
            TouchButton::Hint,
            TouchButton::PrevToy,
            TouchButton::NextToy,
            TouchButton::Inventory,
            TouchButton::ViewToggle,
            TouchButton::Help,
            TouchButton::Recover,
            TouchButton::QuickSave,
            TouchButton::QuickLoad,
            TouchButton::SkipScene,
            TouchButton::Chapters,
        ]
        .into_iter()
        .any(|btn| {
            mask & btn.bit() != 0 && btn.binding_name(self.context.alive) == Some(original)
        })
    }

    pub fn ui_pressed(&self, key: KeyCode) -> bool {
        match key {
            KeyCode::Escape => self.pressed & TouchButton::Menu.bit() != 0,
            KeyCode::Tab => self.pressed & TouchButton::Chapters.bit() != 0,
            KeyCode::Enter => {
                self.pressed & (TouchButton::SkipScene.bit() | TouchButton::Recover.bit()) != 0
            }
            _ => false,
        }
    }

    /// Sol radial suave de la Variante D2: 12 rayos apenas mas claros
    /// que el fondo del medallon, sin rayar. Es lo que hace que el
    /// medallon se vea mas claro y moderno sin lineas blancas.
    fn draw_sunburst(cx: f32, cy: f32, r: f32, tint: Color) {
        for i in 0..12 {
            let a0 = ((i * 30 - 90) as f32).to_radians();
            let a1 = ((i * 30 - 90 + 8) as f32).to_radians();
            draw_triangle(
                vec2(cx, cy),
                vec2(cx + r * a0.cos(), cy + r * a0.sin()),
                vec2(cx + r * a1.cos(), cy + r * a1.sin()),
                tint,
            );
        }
    }

    /// Tinte del sol radial por boton: color del arma, mitad + 45,
    /// como en la maqueta D2. CORRE y el joystick llevan su propio
    /// tinte y no usan este mapa.
    fn sunburst_tint(button: TouchButton) -> (f32, f32, f32) {
        let (r, g, b) = match button {
            TouchButton::PrimaryAttack => (138, 111, 192), // Vorpal morado
            TouchButton::AlternateAttack => (166, 58, 58), // cartas rojo
            TouchButton::Jump => (110, 31, 31),            // dados rojo oscuro
            TouchButton::Interact => (117, 214, 206),      // tetera turquesa
            TouchButton::Dive => (46, 82, 48),             // jackbomb verde
            TouchButton::Hint => (111, 160, 124),          // Gato verde
            TouchButton::PrevToy => (31, 90, 85),          // mazo teal
            TouchButton::Inventory => (192, 122, 46),      // baston naranja
            TouchButton::NextToy => (138, 111, 192),       // trabuco violeta
            _ => (86, 76, 108),
        };
        (
            (r / 2 + 45) as f32 / 255.,
            (g / 2 + 45) as f32 / 255.,
            (b / 2 + 45) as f32 / 255.,
        )
    }

    /// Una plaquita rectangular: relleno navy solido, borde plateado
    /// limpio y texto Verdana blanco con sombra. La dibuja el HUD en
    /// juego (plaquitas de arriba y pildoras modales).
    fn draw_pill(ui: &Ui, rect: Rect, label: &str, held: bool, highlight: bool, s: f32) {
        let fill = if held {
            Color::new(0.65, 0.23, 0.23, 1.0)
        } else if highlight {
            Color::new(0.44, 0.63, 0.49, 1.0)
        } else {
            Color::new(0.08, 0.11, 0.20, 1.0)
        };
        let ring = Color::new(0.86, 0.84, 0.92, 1.0);
        let text = Color::new(1.0, 1.0, 1.0, 1.0);
        let draw_rect = Rect::new(
            rect.x.round(),
            rect.y.round(),
            rect.w.round(),
            rect.h.round(),
        );
        draw_rectangle(draw_rect.x, draw_rect.y, draw_rect.w, draw_rect.h, fill);
        // Orillas .22: borde plateado solido de 3.5*s (antes 3*s). El
        // borde fino se veia tenue y gastado; el rectangulo no cambia
        // de tamano ni de sitio.
        draw_rectangle_lines(
            draw_rect.x,
            draw_rect.y,
            draw_rect.w,
            draw_rect.h,
            3.5 * s,
            ring,
        );
        // Small plaques: text sized to the plaque height so it fits.
        // BitmapFont::draw auto-shrinks to the rect width; the
        // widest label, "REINTENTAR" (Verdana glyph sum 71 px at
        // 12 px native), fits the ~73.5 px inner width at 2048x945
        // with only a mild shrink, and stays solid and legible.
        ui.center_body(
            label,
            Rect::new(
                (rect.x + 4. * s).round(),
                (rect.y + 4. * s).round(),
                (rect.w - 8. * s).round(),
                (rect.h - 8. * s).round(),
            ),
            (rect.h * 0.52).clamp(11., 28.),
            text,
        );
    }

    pub fn draw(&self, ui: &Ui, prefs: &Preferences, icons: &HudIcons) {
        if prefs.touch_mode == TouchMode::Off {
            return;
        }
        let screen = vec2(screen_width(), screen_height());
        let layout = Layout::build(screen, prefs, self.context);
        let alpha = prefs.touch_opacity.clamp(0.2, 1.0);
        let s = layout.scale;

        // Draw virtual movement stick when alive, visible, and inventory is closed.
        if layout.stick_visible
            && self.context.alive
            && !self.context.inventory_open
            && !self.context.paused
        {
            let sa = alpha * layout.stick_opacity;
            // Acabado D2 (v0.32.0.23): el joystick es un medallon mas
            // claro (58, 50, 76) con sol radial suave y anillo de
            // bronce, como los medallones de accion. Sin lineas
            // blancas: el anillo plateado de la .22 es lo que el
            // usuario rechazo. El reloj del pomo no cambia.
            let stick_base = Color::new(0.227, 0.196, 0.298, 0.85 * sa);
            let stick_active = Color::new(0.44, 0.63, 0.49, 0.82 * sa);
            let stick_border = Color::new(0.588, 0.518, 0.408, 1.0);
            let center = if self.stick_touch.is_some() {
                self.stick_origin
            } else {
                layout.stick_default
            };
            let knob = if self.stick_touch.is_some() {
                self.stick_pos
            } else {
                center
            };
            let r = layout.stick_radius;
            draw_circle(center.x, center.y, r, stick_base);
            Self::draw_sunburst(
                center.x,
                center.y,
                r - 2. * s,
                Color::new(0.337, 0.298, 0.424, 0.216 * sa),
            );
            draw_circle_lines(center.x, center.y, r, 5. * s, stick_border);
            let knob_r = (r * 0.38).max(16. * s);
            // The golden pause watch IS the knob (as in the user's Canva):
            // it rides the knob position and moves with the drag. If the
            // watch texture failed to load, fall back to the plain knob.
            if let Some(watch) = &icons.watch {
                let size = r * 1.1;
                let mut c = WHITE;
                c.a = sa;
                draw_texture_ex(
                    watch,
                    knob.x - size * 0.5,
                    knob.y - size * 0.5,
                    c,
                    DrawTextureParams {
                        dest_size: Some(vec2(size, size)),
                        ..Default::default()
                    },
                );
                draw_circle_lines(knob.x, knob.y, size * 0.5, 4. * s, stick_border);
            } else {
                draw_circle(
                    knob.x,
                    knob.y,
                    knob_r,
                    if self.stick_touch.is_some() {
                        stick_active
                    } else {
                        Color::new(0.33, 0.26, 0.47, 0.72 * sa)
                    },
                );
                draw_circle_lines(knob.x, knob.y, knob_r, 4. * s, stick_border);
            }
        }

        // Draw buttons. ONE draw pass per button: the new design REPLACES
        // the old buttons — nothing of the old HUD is drawn underneath.
        for b in &layout.buttons {
            if !b.visible {
                continue;
            }
            let ba = alpha * b.opacity;
            let held = self.down & b.button.bit() != 0
                || (b.button == TouchButton::RunLock && self.sprint_locked);
            // Acabado D2 (v0.32.0.23): medallon mas claro (58, 50, 76)
            // con sol radial suave y anillo de bronce (150, 132, 104).
            // Sin lineas blancas: el anillo plateado de la .22 es lo
            // que el usuario rechazo. CORRE lleva su propio medallon
            // violeta oscuro (64, 44, 96) con anillo violeta, sin
            // moneda blanca ni disco claro detras.
            let is_run = b.button == TouchButton::RunLock;
            let fill = if held {
                Color::new(0.65, 0.23, 0.23, 0.82 * ba)
            } else if b.highlight {
                Color::new(0.44, 0.63, 0.49, 0.72 * ba)
            } else if is_run {
                Color::new(0.251, 0.173, 0.376, 1.0 * ba)
            } else {
                Color::new(0.227, 0.196, 0.298, 1.0 * ba)
            };
            let ring = if held || b.highlight {
                Color::new(0.71, 0.62, 0.49, 1.0)
            } else if is_run {
                Color::new(0.541, 0.435, 0.753, 1.0)
            } else {
                Color::new(0.588, 0.518, 0.408, 1.0)
            };
            let ring_w = if is_run { 4. * s } else { 5. * s };
            let (tr, tg, tb) = if is_run {
                (110. / 255., 95. / 255., 150. / 255.)
            } else {
                Self::sunburst_tint(b.button)
            };
            let sun = Color::new(tr, tg, tb, 0.216 * ba);
            let btn_text = Color::new(0.86, 0.84, 0.92, 0.92 * ba);
            if let Some(rect) = b.rect {
                // Top plaques, exactly as in the user's final guide v19:
                // dark navy plaque, light silver/white border, white Spanish
                // text — SAME size and positions as v0.32.0.16 (4.1% W x
                // 3.0% H). Sharpness v0.32.0.17 (fully opaque fill/ring/text)
                // was not enough: the text itself was still broken and
                // washed out because Asrafel is the game's distressed
                // gothic font — at ~15 px its glyphs render at half native
                // size and fall apart (verified against the real fonts:
                // "REINTENTAR" in Asrafel is thin and torn, in Verdana it
                // is solid and legible). The plaque text now uses the clean
                // Verdana body font with a 1 px black shadow
                // (Ui::center_body); Asrafel stays for big titles, where
                // the distressed look reads well. Rects stay rounded to
                // whole pixels. Verdana has no É/Ñ, but the plaque labels
                // are plain ASCII (MENU/MAPA/VISTA/AYUDA/PIE/GUARDAR/
                // CARGAR/REINTENTAR), so nothing is lost.
                Self::draw_pill(ui, rect, b.label, held, b.highlight, s);
            } else if let Some(tex) = icons.icon(b.button) {
                // Medallon D2: disco mas claro, sol radial suave,
                // anillo de bronce, icono real grande. Sin texto que
                // sature el boton — excepto CORRE, que lleva su
                // "CORRE" en lavanda dentro del circulo.
                draw_circle(b.center.x, b.center.y, b.radius, fill);
                Self::draw_sunburst(b.center.x, b.center.y, b.radius - 2. * s, sun);
                draw_circle_lines(b.center.x, b.center.y, b.radius, ring_w, ring);
                let mut c = WHITE;
                c.a = ba;
                if b.button == TouchButton::RunLock {
                    // D2: el conejo ya va recoloreado a lavanda en la
                    // carga (rabbit_texture), asi que se lee directo
                    // sobre el medallon violeta oscuro: SIN moneda
                    // blanca y SIN disco claro detras. El texto
                    // "CORRE" va en lavanda, en Verdana limpia.
                    let size = b.radius * 1.85;
                    draw_texture_ex(
                        tex,
                        b.center.x - size * 0.5,
                        b.center.y - size * 0.5 - b.radius * 0.12,
                        c,
                        DrawTextureParams {
                            dest_size: Some(vec2(size, size)),
                            ..Default::default()
                        },
                    );
                    let tw = b.radius * 0.9;
                    let th = b.radius * 0.42;
                    ui.center_body(
                        "CORRE",
                        Rect::new(
                            b.center.x - tw * 0.5,
                            b.center.y + b.radius * 0.42,
                            tw,
                            th,
                        ),
                        (b.radius * 0.30).clamp(10., 22.),
                        Color::new(0.804, 0.765, 0.922, 0.92 * ba),
                    );
                } else {
                    // D2: el icono se dibuja mas grande (1.95*r, antes
                    // 1.85*r). La textura ya viene recortada en
                    // circulo, asi que nada se sale del anillo.
                    let size = b.radius * 1.95;
                    draw_texture_ex(
                        tex,
                        b.center.x - size * 0.5,
                        b.center.y - size * 0.5,
                        c,
                        DrawTextureParams {
                            dest_size: Some(vec2(size, size)),
                            ..Default::default()
                        },
                    );
                }
            } else {
                draw_circle(b.center.x, b.center.y, b.radius, fill);
                Self::draw_sunburst(b.center.x, b.center.y, b.radius - 2. * s, sun);
                draw_circle_lines(b.center.x, b.center.y, b.radius, ring_w, ring);
                let w = b.radius * 1.65;
                let h = 20. * s;
                ui.center(
                    b.label,
                    Rect::new(b.center.x - w * 0.5, b.center.y - h * 0.5, w, h),
                    (16.5 * s).clamp(11., 28.),
                    btn_text,
                );
            }
        }
    }
}

/// Interactive visual drag-and-drop Touch Controls Studio used in the Android Launcher.
/// Allows moving buttons and the virtual joystick, resizing individual controls,
/// toggling per-control visibility and opacity, and disabling touch controls for gamepad play.
pub struct TouchEditor {
    pub selected: TouchElement,
    dragging: bool,
    drag_last: Vec2,
    pub status: String,
}

impl Default for TouchEditor {
    fn default() -> Self {
        Self {
            selected: TouchElement::Button(TouchButton::PrimaryAttack),
            dragging: false,
            drag_last: Vec2::ZERO,
            status: etr(
                "Drag any button or joystick to move. Tap to select & adjust size/visibility.",
                "Arrastra cualquier boton o el joystick para moverlo. Toca para elegirlo y ajustar tamano y visibilidad.",
            ),
        }
    }
}

impl TouchEditor {
    /// Inspector panel rect + its own scale. The panel is capped so its
    /// right edge never passes 0.69*w, leaving the USAR action button
    /// (left edge 0.78*w - radius) touchable and draggable (caza .20
    /// #17: at 1280x720 the old panel x 253-1027 covered USAR).
    fn inspector_panel(w: f32, h: f32, s: f32) -> (Rect, f32) {
        let ps = s.min(0.38 * w / 580.);
        let panel_w = (580. * ps).min(w - 32.);
        let panel_h = (318. * ps).min(h - 110.);
        (
            Rect::new((w - panel_w) * 0.5, (h - panel_h) * 0.42, panel_w, panel_h),
            ps,
        )
    }

    /// Draw and update the full-screen Touch Controls Studio.
    /// Returns `true` when the user taps `Done & Save` to return to the Launcher.
    pub fn update_and_draw(&mut self, prefs: &mut Preferences) -> bool {
        let (w, h) = (screen_width().max(320.), screen_height().max(240.));
        let screen = vec2(w, h);
        let s = (h / 540.).clamp(0.65, 2.4).min(w / 900.);
        clear_background(Color::from_hex(0x0d0a12));

        // Draw subtle alignment grid & center axes.
        let grid_col = Color::new(0.45, 0.36, 0.52, 0.14);
        let axis_col = Color::new(0.54, 0.44, 0.75, 0.26);
        let step = (64. * s).max(24.);
        let mut gx = step;
        while gx < w {
            draw_line(gx, 0., gx, h, 1., grid_col);
            gx += step;
        }
        let mut gy = step;
        while gy < h {
            draw_line(0., gy, w, gy, 1., grid_col);
            gy += step;
        }
        draw_line(w * 0.5, 0., w * 0.5, h, 1.5, axis_col);
        draw_line(0., h * 0.5, w, h * 0.5, 1.5, axis_col);

        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            editor: true,
            ..Default::default()
        };
        let layout = Layout::build(screen, prefs, ctx);

        // Inspector panel positioned in center-upper area so top bar, bottom bar, left stick,
        // and right action cluster remain completely unobstructed.
        // Caza .20 (#17): a 1280x720 el panel (x 253-1027, y 124-548)
        // tapaba el boton USAR (998,510) r=61 y no se podia tocar ni
        // arrastrar. El panel usa su propia escala `ps`, capada para
        // que su borde derecho no pase de 0.69*w: asi USAR (borde
        // izquierdo 0.78*w - radio) queda siempre libre, tambien con
        // All Size al maximo, y el joystick (izquierda) tampoco lo
        // tapa. El contenido del panel escala con `ps`, asi que las
        // filas siguen cabiendo.
        let (panel, ps) = Self::inspector_panel(w, h, s);

        let (pointer_pos, pointer_pressed, pointer_down) = pointer_state();
        let on_panel = panel.contains(pointer_pos) && !self.dragging;

        // Handle direct canvas drag-and-drop when touching outside the inspector panel.
        if pointer_pressed && !on_panel {
            if let Some(elem) = layout.hit_editor_element(pointer_pos) {
                self.selected = elem;
                self.dragging = true;
                self.drag_last = pointer_pos;
                self.status = format!("{}: {}", etr("Selected", "Elegido"), elem.title());
            }
        } else if pointer_down && self.dragging {
            let delta = pointer_pos - self.drag_last;
            self.drag_last = pointer_pos;
            if delta.length_squared() > 0.01 && delta.is_finite() {
                let key = self.selected.config_key();
                let custom = prefs.touch_control_mut(key);
                custom.offset_x = (custom.offset_x + delta.x / w).clamp(-0.92, 0.92);
                custom.offset_y = (custom.offset_y + delta.y / h).clamp(-0.92, 0.92);
            }
        } else if !pointer_down && self.dragging {
            self.dragging = false;
            let _ = prefs.save();
        }

        // Rebuild layout after any drag update so visuals are 100% immediate.
        let layout = Layout::build(screen, prefs, ctx);
        let global_alpha = prefs.touch_opacity.clamp(0.2, 1.0);

        // 1. Draw the Virtual Joystick on the editor canvas.
        {
            let is_sel = self.selected == TouchElement::Stick;
            let vis = layout.stick_visible && prefs.touch_mode != TouchMode::Off;
            let sa = if vis {
                global_alpha * layout.stick_opacity
            } else {
                0.28
            };
            let fill = if vis {
                Color::new(0.11, 0.08, 0.14, 0.68 * sa)
            } else {
                Color::new(0.30, 0.11, 0.11, 0.35)
            };
            let ring = if is_sel {
                Color::from_hex(0x8a6fc0)
            } else if vis {
                Color::new(0.54, 0.44, 0.75, 0.85 * sa)
            } else {
                Color::from_hex(0xa63a3a)
            };
            let c = layout.stick_default;
            let r = layout.stick_radius;
            draw_circle(c.x, c.y, r, fill);
            draw_circle_lines(c.x, c.y, r, if is_sel { 3.5 * s } else { 2. * s }, ring);
            let knob_r = (r * 0.38).max(16. * s);
            draw_circle(c.x, c.y, knob_r, Color::new(0.33, 0.26, 0.47, 0.78 * sa));
            draw_circle_lines(c.x, c.y, knob_r, 2. * s, ring);
            let tag = if !layout.stick_visible {
                etr("STICK [HIDDEN]", "JOYSTICK [OCULTO]")
            } else {
                etr("STICK", "JOYSTICK")
            };
            let fs = (16. * s).round();
            let tw = measure_text(&tag, None, fs as u16, 1.0).width;
            draw_text(&tag, c.x - tw * 0.5, c.y + 6. * s, fs, WHITE);
        }

        // 2. Draw all Touch Buttons on the editor canvas.
        for b in &layout.buttons {
            if b.modal {
                continue;
            }
            let is_sel = self.selected == TouchElement::Button(b.button);
            let vis = b.visible && prefs.touch_mode != TouchMode::Off;
            let ba = if vis { global_alpha * b.opacity } else { 0.30 };
            let fill = if vis {
                Color::new(0.11, 0.08, 0.14, 0.72 * ba)
            } else {
                Color::new(0.30, 0.11, 0.11, 0.36)
            };
            let ring = if is_sel {
                Color::from_hex(0x8a6fc0)
            } else if vis {
                Color::new(0.54, 0.44, 0.75, 0.88 * ba)
            } else {
                Color::from_hex(0xa63a3a)
            };
            let label = if b.visible {
                b.label.to_string()
            } else {
                format!("{} [{}]", b.label, etr("OFF", "OCULTO"))
            };
            let fs = (15. * s).clamp(11., 24.).round();
            let tw = measure_text(&label, None, fs as u16, 1.0).width;
            if let Some(rect) = b.rect {
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if is_sel { 3.2 * s } else { 2. * s },
                    ring,
                );
                draw_text(
                    &label,
                    rect.center().x - tw * 0.5,
                    rect.center().y + fs * 0.34,
                    fs,
                    WHITE,
                );
            } else {
                draw_circle(b.center.x, b.center.y, b.radius, fill);
                draw_circle_lines(
                    b.center.x,
                    b.center.y,
                    b.radius,
                    if is_sel { 3.5 * s } else { 2.2 * s },
                    ring,
                );
                draw_text(
                    &label,
                    b.center.x - tw * 0.5,
                    b.center.y + fs * 0.34,
                    fs,
                    WHITE,
                );
            }
        }

        // 3. Draw Floating Inspector Panel (dimmed while actively dragging a button).
        let panel_alpha = if self.dragging { 0.38 } else { 0.95 };
        draw_rectangle(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            Color::new(0.11, 0.08, 0.14, panel_alpha),
        );
        draw_rectangle_lines(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            2. * ps,
            Color::new(0.54, 0.44, 0.75, panel_alpha),
        );

        let px = panel.x + 16. * ps;
        let mut py = panel.y + 26. * ps;
        draw_text(
            &etr(
                "Touch Controls Studio (Drag buttons on screen)",
                "Estudio de controles tactiles (arrastra los botones)",
            ),
            px,
            py,
            (20. * ps).round(),
            Color::new(0.86, 0.84, 0.92, panel_alpha),
        );
        py += 10. * ps;

        let click = (pointer_pressed && !self.dragging).then_some(pointer_pos);
        let draw_btn = |rect: Rect, text: &str, fill_hex: u32, active: bool| {
            let mut c = Color::from_hex(fill_hex);
            c.a = panel_alpha;
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, c);
            let mut border_c = Color::from_hex(if active { 0xdcd5ea } else { 0x6b5585 });
            border_c.a = panel_alpha;
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if active { 2.6 * ps } else { 1.4 * ps },
                border_c,
            );
            let mut fs = (16. * ps).round();
            let mut tw = measure_text(text, None, fs as u16, 1.0).width;
            let max_w = (rect.w - 8. * ps).max(8.);
            if tw > max_w {
                fs = (fs * max_w / tw).floor().max(9.);
                tw = measure_text(text, None, fs as u16, 1.0).width;
            }
            draw_text(
                text,
                rect.center().x - tw * 0.5,
                rect.center().y + fs * 0.34,
                fs,
                Color::new(1., 1., 1., panel_alpha),
            );
        };

        // Row 1: Touch Mode (Auto / Always On / OFF for Gamepad)
        let row_h = 34. * ps;
        let mode_w = (panel.w - 32. * ps - 16. * ps) / 3.;
        for (i, (mode, label)) in [
            (TouchMode::Auto, etr("Touch: Auto", "Tactil: auto")),
            // Unificado con el launcher: "Touch: ON", no "Always On".
            (TouchMode::On, etr("Touch: ON", "Tactil: activado")),
            (TouchMode::Off, etr("Touch: OFF (Gamepad)", "Tactil: OFF (mando)")),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Rect::new(px + i as f32 * (mode_w + 8. * ps), py, mode_w, row_h);
            let active = prefs.touch_mode == mode;
            let fill = if active {
                if mode == TouchMode::Off {
                    0xa63a3a
                } else {
                    0x6fa07c
                }
            } else {
                0x2b2233
            };
            draw_btn(r, &label, fill, active);
            if click.is_some_and(|p| r.contains(p)) {
                prefs.touch_mode = mode;
                let _ = prefs.save();
                self.status = if mode == TouchMode::Off {
                    etr(
                        "Touch controls DISABLED (Gamepad mode active).",
                        "Controles tactiles DESACTIVADOS (modo mando activo).",
                    )
                } else {
                    format!(
                        "{}: {}.",
                        etr("Touch mode set to", "Modo tactil"),
                        if crate::android::i18n::is_es() {
                            touch_mode_name_es(mode)
                        } else {
                            mode.name()
                        }
                    )
                };
            }
        }
        py += row_h + 10. * ps;

        // Row 2: Selected Control Switcher (< Prev | Selected Name | Next >)
        let prev_btn = Rect::new(px, py, 76. * ps, row_h);
        let next_btn = Rect::new(panel.right() - 16. * ps - 76. * ps, py, 76. * ps, row_h);
        let name_box = Rect::new(
            prev_btn.right() + 8. * ps,
            py,
            next_btn.x - prev_btn.right() - 16. * ps,
            row_h,
        );
        draw_btn(prev_btn, &etr("< Prev", "< Anterior"), 0x354552, false);
        draw_btn(next_btn, &etr("Next >", "Siguiente >"), 0x354552, false);
        let selected_name = self.selected.title();
        draw_btn(name_box, &selected_name, 0x241c2c, true);
        if click.is_some_and(|p| prev_btn.contains(p)) {
            let idx = TouchElement::ALL
                .iter()
                .position(|&e| e == self.selected)
                .unwrap_or(0);
            self.selected = TouchElement::ALL
                [(idx + TouchElement::ALL.len() - 1) % TouchElement::ALL.len()];
        } else if click.is_some_and(|p| next_btn.contains(p)) {
            let idx = TouchElement::ALL
                .iter()
                .position(|&e| e == self.selected)
                .unwrap_or(0);
            self.selected = TouchElement::ALL[(idx + 1) % TouchElement::ALL.len()];
        }
        py += row_h + 10. * ps;

        // Row 3: Selected Control Visibility, Size, and Opacity
        let sel_key = self.selected.config_key();
        let sel_cfg = prefs.touch_control(sel_key);
        let vis_btn = Rect::new(px, py, 148. * ps, row_h);
        let vis_label = if sel_cfg.visible {
            etr("Visible: ON", "Visible: SI")
        } else {
            etr("Visible: HIDDEN", "Visible: OCULTO")
        };
        draw_btn(
            vis_btn,
            &vis_label,
            if sel_cfg.visible { 0x6fa07c } else { 0xa63a3a },
            true,
        );
        if click.is_some_and(|p| vis_btn.contains(p)) {
            // #12: MENÚ no se puede ocultar: sin él no hay forma táctil
            // de abrir el menú (Layout::build también lo fuerza visible).
            if self.selected == TouchElement::Button(TouchButton::Menu) {
                self.status = etr(
                    "Menu cannot be hidden: it is the only touch way to open the menu.",
                    "El menu no se puede ocultar: es la unica forma tactil de abrir el menu.",
                );
            } else {
                let c = prefs.touch_control_mut(sel_key);
                c.visible = !c.visible;
                let _ = prefs.save();
            }
        }

        let size_minus = Rect::new(vis_btn.right() + 10. * ps, py, 42. * ps, row_h);
        let size_label = Rect::new(size_minus.right() + 4. * ps, py, 102. * ps, row_h);
        let size_plus = Rect::new(size_label.right() + 4. * ps, py, 42. * ps, row_h);
        draw_btn(size_minus, "-", 0x4a354f, false);
        draw_btn(
            size_label,
            &format!("{} {:.0}%", etr("Size", "Tamano"), sel_cfg.scale * 100.),
            0x241c2c,
            false,
        );
        draw_btn(size_plus, "+", 0x4a354f, false);
        if click.is_some_and(|p| size_minus.contains(p)) {
            let c = prefs.touch_control_mut(sel_key);
            c.scale = (c.scale - 0.1).clamp(0.4, 2.2);
            let _ = prefs.save();
        } else if click.is_some_and(|p| size_plus.contains(p)) {
            let c = prefs.touch_control_mut(sel_key);
            c.scale = (c.scale + 0.1).clamp(0.4, 2.2);
            let _ = prefs.save();
        }

        let op_minus = Rect::new(size_plus.right() + 10. * ps, py, 38. * ps, row_h);
        let op_label = Rect::new(op_minus.right() + 4. * ps, py, 96. * ps, row_h);
        let op_plus = Rect::new(op_label.right() + 4. * ps, py, 38. * ps, row_h);
        draw_btn(op_minus, "-", 0x354552, false);
        draw_btn(
            op_label,
            &format!("{} {:.0}%", etr("Alpha", "Opacidad"), sel_cfg.opacity * 100.),
            0x241c2c,
            false,
        );
        draw_btn(op_plus, "+", 0x354552, false);
        if click.is_some_and(|p| op_minus.contains(p)) {
            let c = prefs.touch_control_mut(sel_key);
            c.opacity = (c.opacity - 0.1).clamp(0.1, 1.0);
            let _ = prefs.save();
        } else if click.is_some_and(|p| op_plus.contains(p)) {
            let c = prefs.touch_control_mut(sel_key);
            c.opacity = (c.opacity + 0.1).clamp(0.1, 1.0);
            let _ = prefs.save();
        }
        py += row_h + 10. * ps;

        // Row 4: Global Scale, Global Opacity, Left-Handed, Show All
        let g_minus = Rect::new(px, py, 38. * ps, row_h);
        let g_label = Rect::new(g_minus.right() + 4. * ps, py, 114. * ps, row_h);
        let g_plus = Rect::new(g_label.right() + 4. * ps, py, 38. * ps, row_h);
        draw_btn(g_minus, "-", 0x4a354f, false);
        draw_btn(
            g_label,
            &format!("{} {:.0}%", etr("All Size", "Tamano general"), prefs.touch_scale * 100.),
            0x241c2c,
            false,
        );
        draw_btn(g_plus, "+", 0x4a354f, false);
        if click.is_some_and(|p| g_minus.contains(p)) {
            prefs.touch_scale = (prefs.touch_scale - 0.1).clamp(0.6, 1.6);
            let _ = prefs.save();
        } else if click.is_some_and(|p| g_plus.contains(p)) {
            prefs.touch_scale = (prefs.touch_scale + 0.1).clamp(0.6, 1.6);
            let _ = prefs.save();
        }

        let lh_btn = Rect::new(g_plus.right() + 10. * ps, py, 165. * ps, row_h);
        draw_btn(
            lh_btn,
            &if prefs.touch_left_handed {
                etr("Left-Handed: ON", "Zurdo: SI")
            } else {
                etr("Left-Handed: OFF", "Zurdo: NO")
            },
            if prefs.touch_left_handed {
                0x5c3d6e
            } else {
                0x2b2233
            },
            prefs.touch_left_handed,
        );
        if click.is_some_and(|p| lh_btn.contains(p)) {
            prefs.touch_left_handed = !prefs.touch_left_handed;
            let _ = prefs.save();
        }

        let show_all_btn = Rect::new(
            lh_btn.right() + 10. * ps,
            py,
            panel.right() - 16. * ps - (lh_btn.right() + 10. * ps),
            row_h,
        );
        draw_btn(show_all_btn, &etr("Show All", "Mostrar todo"), 0x354552, false);
        if click.is_some_and(|p| show_all_btn.contains(p)) {
            for c in prefs.touch_layout.values_mut() {
                c.visible = true;
            }
            let _ = prefs.save();
            self.status = etr("All touch buttons set to Visible.", "Todos los botones tactiles ahora son visibles.");
        }
        py += row_h + 12. * ps;

        // Row 5: Reset Selected, Reset All, Save & Done
        let reset_one = Rect::new(px, py, 155. * ps, 38. * ps);
        let reset_all = Rect::new(reset_one.right() + 10. * ps, py, 165. * ps, 38. * ps);
        let done_btn = Rect::new(
            reset_all.right() + 10. * ps,
            py,
            panel.right() - 16. * ps - (reset_all.right() + 10. * ps),
            38. * ps,
        );
        draw_btn(reset_one, &etr("Reset Selected", "Restablecer elegido"), 0x4a2323, false);
        draw_btn(reset_all, &etr("Reset All Default", "Restablecer todo"), 0x4a2323, false);
        draw_btn(done_btn, &etr("Save & Done", "Guardar y salir"), 0x6fa07c, true);

        if click.is_some_and(|p| reset_one.contains(p)) {
            prefs.reset_touch_control(sel_key);
            let _ = prefs.save();
            self.status = format!("{} {} {}", etr("Reset", "Restablecer"), self.selected.title(), etr("to default.", "a su valor."));
        } else if click.is_some_and(|p| reset_all.contains(p)) {
            prefs.reset_all_touch_controls();
            prefs.touch_scale = 1.0;
            prefs.touch_opacity = 0.78;
            prefs.touch_left_handed = false;
            let _ = prefs.save();
            self.status = etr("All touch controls reset to defaults.", "Todos los controles tactiles restablecidos.");
        } else if click.is_some_and(|p| done_btn.contains(p))
            || is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::Back)
        {
            let _ = prefs.save();
            return true;
        }

        // E6 (v0.32.0.24): el status existia pero nunca se dibujaba
        // (asignado en 7 sitios, jamas leido: codigo muerto). Se muestra
        // aqui, bajo la fila 5, en hasta 2 lineas dentro del panel — por
        // ejemplo al tocar "Visible" sobre MENU se ve la explicacion de
        // que no se puede ocultar.
        {
            let status_fs = (14. * ps).round().max(9.);
            let max_w = (panel.w - 32. * ps).max(40.);
            let mut lines: Vec<String> = Vec::new();
            let mut cur = String::new();
            for word in self.status.split_whitespace() {
                let trial = if cur.is_empty() {
                    word.to_owned()
                } else {
                    format!("{cur} {word}")
                };
                if measure_text(&trial, None, status_fs as u16, 1.0).width > max_w
                    && !cur.is_empty()
                {
                    lines.push(std::mem::take(&mut cur));
                    cur = word.to_owned();
                } else {
                    cur = trial;
                }
            }
            if !cur.is_empty() {
                lines.push(cur);
            }
            for (i, line) in lines.iter().take(2).enumerate() {
                draw_text(
                    line,
                    px,
                    py + 16. * ps + i as f32 * 17. * ps,
                    status_fs,
                    Color::new(0.86, 0.84, 0.92, panel_alpha),
                );
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_status_has_a_default_message_to_show() {
        // E6 (v0.32.0.24): el status del editor se dibuja en el panel
        // (update_and_draw), asi que nunca debe arrancar vacio.
        assert!(!TouchEditor::default().status.is_empty());
    }

    #[test]
    fn multitouch_stick_and_look_operate_independently() {
        let mut touch = TouchState::default();
        touch.set_context(TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        });
        let prefs = Preferences::default();
        let screen = vec2(1920., 1080.);

        // Finger 1 starts on left stick zone; Finger 2 starts on right look area.
        touch.update(
            &[
                TouchPoint {
                    id: 1,
                    phase: TouchPhase::Started,
                    position: vec2(200., 880.),
                },
                TouchPoint {
                    id: 2,
                    phase: TouchPhase::Started,
                    position: vec2(1200., 500.),
                },
            ],
            screen,
            &prefs,
            true,
        );
        assert_eq!(touch.move_axis(), Vec2::ZERO);
        assert_eq!(touch.look_radians(screen.y, &prefs), Vec2::ZERO);

        // Move Finger 1 forward-right and drag Finger 2 to look right/up.
        touch.update(
            &[
                TouchPoint {
                    id: 1,
                    phase: TouchPhase::Moved,
                    position: vec2(320., 740.),
                },
                TouchPoint {
                    id: 2,
                    phase: TouchPhase::Moved,
                    position: vec2(1320., 440.),
                },
            ],
            screen,
            &prefs,
            true,
        );
        // v0.32.0.27: joystick flotante, el centro nacio donde cayo
        // el dedo (200, 880) y el recorrido es 1,5x el radio visual.
        assert!(touch.move_axis().x > 0.1 && touch.move_axis().y > 0.5);
        // Sprint is no longer triggered by pushing the joystick past an outer ring —
        // it is exclusively controlled by the RUN toggle button.
        assert!(!touch.action("Shift", false));
        // Drag Finger 2 right/up: with the v0.32.0.19 default (camera
        // follows the finger, invert_touch = true) looking up gives a
        // positive pitch delta; flight-style (invert_touch = false) would
        // give a negative one here.
        let look = touch.look_radians(screen.y, &prefs);
        assert!(look.x > 0.1 && look.y > 0.05);

        // Tapping RUN toggles sprint lock; sprint becomes active while moving.
        let run_pos = Layout::build(screen, &prefs, touch.context)
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::RunLock)
            .unwrap()
            .center;
        touch.update(
            &[
                TouchPoint {
                    id: 1,
                    phase: TouchPhase::Moved,
                    position: vec2(320., 740.),
                },
                TouchPoint {
                    id: 2,
                    phase: TouchPhase::Moved,
                    position: vec2(1320., 440.),
                },
                TouchPoint {
                    id: 3,
                    phase: TouchPhase::Started,
                    position: run_pos,
                },
            ],
            screen,
            &prefs,
            true,
        );
        assert!(touch.action("Shift", false));

        // Release Finger 1; Finger 2 remains active. Sprint drops without movement.
        touch.update(
            &[
                TouchPoint {
                    id: 1,
                    phase: TouchPhase::Ended,
                    position: vec2(320., 740.),
                },
                TouchPoint {
                    id: 2,
                    phase: TouchPhase::Stationary,
                    position: vec2(1320., 440.),
                },
                TouchPoint {
                    id: 3,
                    phase: TouchPhase::Ended,
                    position: run_pos,
                },
            ],
            screen,
            &prefs,
            true,
        );
        assert_eq!(touch.move_axis(), Vec2::ZERO);
        assert!(!touch.action("Shift", false));
        assert_eq!(touch.look_radians(screen.y, &prefs), Vec2::ZERO);
    }

    #[test]
    fn floating_stick_born_where_finger_lands_and_returns_on_release() {
        // v0.32.0.27 (pedido del usuario): joystick flotante como los
        // juegos de ahora, con mas espacio de recorrido y sin crecer.
        // Solo dentro de su zona (abajo a la izquierda): no aparece en
        // el centro, ni a la derecha, ni arriba con las plaquitas.
        let prefs = Preferences::default();
        let screen = vec2(1280., 720.);
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        let layout = Layout::build(screen, &prefs, ctx);
        // El dibujo no cambia: centro 14,6%W/79,9%H, radio 16,0%H.
        assert!((layout.stick_default.x - 0.146 * 1280.).abs() < 0.01);
        assert!((layout.stick_default.y - 0.799 * 720.).abs() < 0.01);
        assert!((layout.stick_radius - 0.160 * 720.).abs() < 0.01);
        let r = layout.stick_radius;
        let travel = r * STICK_TRAVEL_FACTOR;

        let mut touch = TouchState::default();
        touch.set_context(ctx);
        // El dedo cae lejos del centro de reposo, dentro de su zona:
        // el centro flotante nace ahi, no en el lugar estatico.
        let land = vec2(340., 560.);
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Started,
                position: land,
            }],
            screen,
            &prefs,
            true,
        );
        assert_eq!(touch.stick_touch, Some(1));
        assert!(
            touch.stick_origin.distance(land) < 0.01,
            "floating origin must be born where the finger lands"
        );
        assert_eq!(touch.move_axis(), Vec2::ZERO);

        // Zona muerta en los mismos pixeles de siempre (0,14 x radio
        // visual): un arrastre corto no mueve, uno un poco mayor si.
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Moved,
                position: land + vec2(0.10 * r, 0.),
            }],
            screen,
            &prefs,
            true,
        );
        assert_eq!(touch.move_axis(), Vec2::ZERO);
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Moved,
                position: land + vec2(0.30 * r, 0.),
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch.move_axis().x > 0.05 && touch.move_axis().x < 0.3);

        // Al borde VISUAL todavia no satura (antes ahi ya era el
        // maximo): queda recorrido por delante.
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Moved,
                position: land + vec2(r, 0.),
            }],
            screen,
            &prefs,
            true,
        );
        assert!(
            touch.move_axis().x > 0.5 && touch.move_axis().x < 0.75,
            "at the visual edge it must not saturate yet: {}",
            touch.move_axis().x
        );

        // Al final del recorrido (1,5x el radio) llega al maximo, y
        // el pomo dibujado llega justo al borde visual, sin salirse.
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Moved,
                position: land + vec2(travel, 0.),
            }],
            screen,
            &prefs,
            true,
        );
        assert!((touch.move_axis().x - 1.).abs() < 0.001);
        assert!(
            (touch.stick_pos.distance(touch.stick_origin) - r).abs() < 0.01,
            "knob must reach exactly the visual edge at full speed"
        );

        // Si el dedo sigue mas alla, el centro lo sigue dentro de su
        // zona y el movimiento se queda en el maximo (sin pasarse).
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Moved,
                position: land + vec2(travel + 120., 0.),
            }],
            screen,
            &prefs,
            true,
        );
        assert!((touch.move_axis().length() - 1.).abs() < 0.001);
        assert!(
            touch.stick_origin.x > land.x,
            "floating centre must follow the finger past the travel edge"
        );
        assert!(
            touch.stick_origin.x <= screen.x * 0.5
                && touch.stick_origin.y >= screen.y * 0.5,
            "floating centre must stay in the bottom-left quarter"
        );

        // Arrastrar hasta la derecha del todo nunca lo saca de su
        // zona: ni centro, ni derecha, ni arriba.
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Moved,
                position: vec2(1200., 60.),
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch.stick_origin.x <= screen.x * 0.5);
        assert!(touch.stick_origin.y >= screen.y * 0.5);

        // Al soltar vuelve a su posicion de reposo de siempre.
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Ended,
                position: vec2(1200., 60.),
            }],
            screen,
            &prefs,
            true,
        );
        assert_eq!(touch.stick_touch, None);
        assert_eq!(touch.move_axis(), Vec2::ZERO);
        assert_eq!(touch.stick_origin, layout.stick_default);
        assert_eq!(touch.stick_pos, layout.stick_default);

        // Un dedo en el centro o a la derecha es camara, no joystick:
        // el flotante no aparece en cualquier parte de la pantalla.
        // Los otros tres cuartos: centro/derecha, abajo a la derecha
        // y arriba a la izquierda no activan el joystick.
        for pos in [
            vec2(640., 500.),
            vec2(1100., 600.),
            vec2(200., 100.),
            vec2(500., 300.),
        ] {
            let mut t = TouchState::default();
            t.set_context(ctx);
            t.update(
                &[TouchPoint {
                    id: 9,
                    phase: TouchPhase::Started,
                    position: pos,
                }],
                screen,
                &prefs,
                true,
            );
            assert_eq!(
                t.stick_touch, None,
                "stick must not be born outside its zone at {pos:?}"
            );
        }

        // Y dentro del cuarto inferior izquierdo, aunque sea lejos
        // del reposo y cerca del centro de la pantalla, si nace ahi.
        let mut t = TouchState::default();
        t.set_context(ctx);
        t.update(
            &[TouchPoint {
                id: 9,
                phase: TouchPhase::Started,
                position: vec2(600., 500.),
            }],
            screen,
            &prefs,
            true,
        );
        assert_eq!(t.stick_touch, Some(9));
        // Cerca del borde interno el centro se recorta un radio
        // para que el dibujo entero quede en el cuarto.
        assert!(t.stick_origin.x + layout.stick_radius <= screen.x * 0.5 + 0.01);
        assert!(t.stick_origin.y - layout.stick_radius >= screen.y * 0.5 - 0.01);

        // CORRE no se solapa con el joystick en reposo, y un dedo
        // sobre CORRE lo pulsa a el, no crea el joystick.
        let run = layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::RunLock)
            .unwrap();
        assert!(
            layout.stick_default.distance(run.center) > r + run.radius,
            "rest stick must not overlap CORRE"
        );
        let mut t = TouchState::default();
        t.set_context(ctx);
        t.update(
            &[TouchPoint {
                id: 5,
                phase: TouchPhase::Started,
                position: run.center,
            }],
            screen,
            &prefs,
            true,
        );
        assert_eq!(t.stick_touch, None);
        assert!(t.sprint_locked, "landing on CORRE must toggle sprint");
    }

    #[test]
    fn attack_button_allows_simultaneous_drag_aim_and_respects_suppression() {
        let mut touch = TouchState::default();
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        touch.set_context(ctx);
        let prefs = Preferences::default();
        let screen = vec2(1280., 720.);
        let layout = Layout::build(screen, &prefs, ctx);
        let atk = layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::PrimaryAttack)
            .unwrap()
            .center;

        touch.update(
            &[TouchPoint {
                id: 7,
                phase: TouchPhase::Started,
                position: atk,
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch.action("Mouse 1", true));
        assert!(touch.action("Mouse 1", false));

        // Dragging the same thumb while holding attack aims the camera without dropping the button.
        touch.update(
            &[TouchPoint {
                id: 7,
                phase: TouchPhase::Moved,
                position: atk + vec2(-45., 20.),
            }],
            screen,
            &prefs,
            true,
        );
        assert!(!touch.action("Mouse 1", true));
        assert!(touch.action("Mouse 1", false));
        assert!(touch.look_radians(screen.y, &prefs).x < -0.05);

        // Suppressing on a modal boundary ignores finger 7 until lifted.
        touch.suppress();
        touch.update(
            &[TouchPoint {
                id: 7,
                phase: TouchPhase::Moved,
                position: atk,
            }],
            screen,
            &prefs,
            true,
        );
        assert!(!touch.action("Mouse 1", false));
        assert_eq!(touch.look_radians(screen.y, &prefs), Vec2::ZERO);
    }

    #[test]
    fn touch_look_direction_follows_finger_by_default_and_flips_with_invert() {
        // Dragging up must look up with the default (invert_touch = true)
        // and look down with flight-style (invert_touch = false).
        let screen = vec2(1920., 1080.);
        let mut prefs = Preferences::default();
        assert!(prefs.invert_touch);
        for (invert, want_positive) in [(true, true), (false, false)] {
            prefs.invert_touch = invert;
            let mut touch = TouchState::default();
            touch.set_context(TouchContext {
                in_gameplay: true,
                alive: true,
                ..Default::default()
            });
            touch.update(
                &[TouchPoint {
                    id: 1,
                    phase: TouchPhase::Started,
                    position: vec2(1200., 500.),
                }],
                screen,
                &prefs,
                true,
            );
            touch.update(
                &[TouchPoint {
                    id: 1,
                    phase: TouchPhase::Moved,
                    position: vec2(1200., 400.),
                }],
                screen,
                &prefs,
                true,
            );
            let look = touch.look_radians(screen.y, &prefs);
            assert!(
                (look.y > 0.05) == want_positive,
                "invert={invert}: look.y = {}",
                look.y
            );
        }
    }

    #[test]
    fn custom_button_position_size_visibility_and_gamepad_off_mode() {
        let mut touch = TouchState::default();
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        touch.set_context(ctx);
        let screen = vec2(1280., 720.);
        let mut prefs = Preferences::default();

        let default_layout = Layout::build(screen, &prefs, ctx);
        let default_jump = default_layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::Jump)
            .unwrap()
            .center;

        // Move Jump left by 20% screen width, double its size, and hide Hint.
        {
            let j = prefs.touch_control_mut("jump");
            j.offset_x = -0.20;
            j.scale = 1.5;
            let h = prefs.touch_control_mut("hint");
            h.visible = false;
        }
        let custom_layout = Layout::build(screen, &prefs, ctx);
        let moved_jump = custom_layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::Jump)
            .unwrap();
        assert!((moved_jump.center.x - (default_jump.x - 1280. * 0.20)).abs() < 1.0);
        assert!(moved_jump.visible);

        // Hidden Hint button does not register hits in gameplay, but remains selectable in the editor.
        let hint_pos = custom_layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::Hint)
            .unwrap()
            .center;
        assert_eq!(custom_layout.hit_button(hint_pos), None);
        assert_eq!(
            custom_layout.hit_editor_element(hint_pos),
            Some(TouchElement::Button(TouchButton::Hint))
        );

        // Disabling touch controls (TouchMode::Off for gamepad play) ignores all touch inputs.
        prefs.touch_mode = TouchMode::Off;
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Started,
                position: moved_jump.center,
            }],
            screen,
            &prefs,
            true,
        );
        assert!(!touch.action("Space", true));
    }

    /// Caza .17 (#2/#10/#12): el editor tiene 19 elementos (con
    /// SkipScene), la pildora de saltar escena aparece en el editor, y
    /// MENU nunca se oculta aunque se guarde oculto en preferencias.
    #[test]
    fn editor_has_skip_scene_and_menu_cannot_be_hidden() {
        assert_eq!(TouchElement::ALL.len(), 19);
        assert!(TouchElement::ALL.contains(&TouchElement::Button(TouchButton::SkipScene)));
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            editor: true,
            ..Default::default()
        };
        let mut prefs = Preferences::default();
        prefs.touch_control_mut("menu").visible = false;
        let layout = Layout::build(vec2(2048., 945.), &prefs, ctx);
        let menu = layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::Menu)
            .unwrap();
        assert!(menu.visible, "MENU debe seguir visible aunque se guarde oculto");
        assert!(
            layout
                .buttons
                .iter()
                .any(|b| b.button == TouchButton::SkipScene && !b.modal),
            "el editor debe mostrar la pildora de saltar escena"
        );
        // Titulo del editor en espanol (sin acentos) en modo ES.
        std::env::set_var("LOOKING_GLASS_ANDROID_LANG", "es");
        assert_eq!(
            TouchElement::Button(TouchButton::Menu).title(),
            "Pausa / Menu principal (MENU)"
        );
        std::env::set_var("LOOKING_GLASS_ANDROID_LANG", "en");
        assert_eq!(
            TouchElement::Button(TouchButton::Menu).title(),
            "Pause / Main Menu (MENU)"
        );
        std::env::remove_var("LOOKING_GLASS_ANDROID_LANG");
    }

    /// Caza .17 (#7): en 16:9 (1280x720) las zonas tactiles del cluster
    /// de acciones no se solapan: la distancia minima entre centros debe
    /// ser mayor que el diametro tactil (2 * 0.88 * radio).
    #[test]
    fn action_cluster_hit_zones_do_not_overlap_at_16_9() {
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        let prefs = Preferences::default();
        let layout = Layout::build(vec2(1280., 720.), &prefs, ctx);
        let circles: Vec<&ButtonRegion> = layout
            .buttons
            .iter()
            .filter(|b| b.rect.is_none() && !b.modal)
            .collect();
        for (i, a) in circles.iter().enumerate() {
            for b in circles.iter().skip(i + 1) {
                let dist = a.center.distance(b.center);
                let hit_d = (a.radius + b.radius) * 0.88;
                assert!(
                    dist > hit_d,
                    "{:?} y {:?} se solapan al tacto en 16:9: distancia {dist:.1} <= diametro tactil {hit_d:.1}",
                    a.button, b.button
                );
            }
        }
    }

    /// Caza .17 (#8): el slider "All Size" (touch_scale) agranda de verdad
    /// el joystick, las plaquitas y los medallones, y achica al bajarlo.
    #[test]
    fn all_size_slider_scales_stick_plaques_and_medallions() {
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        let mut small = Preferences::default();
        small.touch_scale = 0.6;
        let mut big = Preferences::default();
        big.touch_scale = 1.6;
        let base = Preferences::default();
        let l_small = Layout::build(vec2(2048., 945.), &small, ctx);
        let l_base = Layout::build(vec2(2048., 945.), &base, ctx);
        let l_big = Layout::build(vec2(2048., 945.), &big, ctx);
        assert!(l_small.stick_radius < l_base.stick_radius);
        assert!(l_big.stick_radius > l_base.stick_radius);
        let plaque = |l: &Layout| {
            l.buttons
                .iter()
                .find(|b| b.button == TouchButton::Menu)
                .unwrap()
                .rect
                .unwrap()
        };
        assert!(plaque(&l_small).w < plaque(&l_base).w);
        assert!(plaque(&l_big).w > plaque(&l_base).w);
        let medallion = |l: &Layout| {
            l.buttons
                .iter()
                .find(|b| b.button == TouchButton::PrimaryAttack)
                .unwrap()
                .radius
        };
        assert!(medallion(&l_small) < medallion(&l_base));
        assert!(medallion(&l_big) > medallion(&l_base));
    }

    /// Final HUD (user's Canva arrangement, 2026-12-09): the new design
    /// REPLACES the old buttons — exactly one region per control, at the
    /// measured positions, with no overlaps. If a position drifts, this
    /// test fails before any APK is built.
    #[test]
    fn final_hud_layout_matches_user_canva_arrangement() {
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        let prefs = Preferences::default();
        // The user's Canva reference is 2048x945.
        let screen = vec2(2048., 945.);
        let layout = Layout::build(screen, &prefs, ctx);
        let at = |b: TouchButton| {
            layout
                .buttons
                .iter()
                .find(|x| x.button == b)
                .unwrap_or_else(|| panic!("missing button {b:?}"))
        };
        let near = |got: f32, want: f32, tol: f32| (got - want).abs() <= tol;

        // Exactly one region per control (no old button left underneath).
        for b in [
            TouchButton::Menu,
            TouchButton::Chapters,
            TouchButton::ViewToggle,
            TouchButton::Help,
            TouchButton::Recover,
            TouchButton::QuickSave,
            TouchButton::QuickLoad,
            TouchButton::RunLock,
            TouchButton::PrimaryAttack,
            TouchButton::AlternateAttack,
            TouchButton::Jump,
            TouchButton::Interact,
            TouchButton::Dive,
            TouchButton::Hint,
            TouchButton::PrevToy,
            TouchButton::Inventory,
            TouchButton::NextToy,
        ] {
            assert_eq!(
                layout.buttons.iter().filter(|x| x.button == b).count(),
                1,
                "button {b:?} must appear exactly once"
            );
        }

        // Big stick bottom-left: centre 14.6% W / 79.9% H, radius 16.0% H.
        assert!(near(layout.stick_default.x, 0.146 * 2048., 6.));
        assert!(near(layout.stick_default.y, 0.799 * 945., 6.));
        assert!(near(layout.stick_radius, 0.160 * 945., 4.));

        // CORRER: single round button, left edge above the stick, 5.0% W /
        // 53.0% H, radius 5.9% H. No pill, no second RUN anywhere.
        let run = at(TouchButton::RunLock);
        assert!(run.rect.is_none(), "CORRER must be round, not a pill");
        assert!(near(run.center.x, 0.05 * 2048., 6.));
        assert!(near(run.center.y, 0.53 * 945., 6.));
        assert!(near(run.radius, 0.059 * 945., 4.));

        // Right 2x3 grid, radius 8.5% H, centres within 2% of measured.
        let grid = [
            (TouchButton::Jump, 0.847, 0.585),
            (TouchButton::Dive, 0.932, 0.569),
            (TouchButton::Interact, 0.780, 0.709),
            (TouchButton::PrimaryAttack, 0.915, 0.756),
            (TouchButton::Hint, 0.760, 0.879),
            (TouchButton::AlternateAttack, 0.847, 0.880),
        ];
        for (b, fx, fy) in grid {
            let r = at(b);
            assert!(near(r.center.x, fx * 2048., 0.02 * 2048.), "{b:?} x");
            assert!(near(r.center.y, fy * 945., 0.02 * 945.), "{b:?} y");
            assert!(near(r.radius, 0.085 * 945., 4.), "{b:?} radius");
        }
        // No two action circles overlap (touch area == drawn area).
        let circles: Vec<&ButtonRegion> = layout
            .buttons
            .iter()
            .filter(|b| b.rect.is_none())
            .collect();
        for (i, a) in circles.iter().enumerate() {
            for c in &circles[i + 1..] {
                let d = a.center.distance(c.center);
                assert!(
                    d >= a.radius + c.radius - 1.,
                    "{:?} and {:?} overlap (d={d:.1}, r={}+{})",
                    a.button,
                    c.button,
                    a.radius,
                    c.radius
                );
            }
        }

        // Toys: three separate round medallions at 44/50/56% W, 92% H.
        for (b, fx) in [
            (TouchButton::PrevToy, 0.44),
            (TouchButton::Inventory, 0.50),
            (TouchButton::NextToy, 0.56),
        ] {
            let t = at(b);
            assert!(t.rect.is_none(), "toy {b:?} must be round, not a pill");
            assert!(near(t.center.x, fx * 2048., 6.), "toy {b:?} x");
            assert!(near(t.center.y, 0.92 * 945., 6.), "toy {b:?} y");
        }
        assert!(
            at(TouchButton::NextToy).center.x - at(TouchButton::PrevToy).center.x
                > 2. * at(TouchButton::PrevToy).radius + 10.,
            "toys must be separated, not stuck together"
        );

        // Top plaques: small (height 3.0% H), left group from 4.0% W with
        // 1.4% W gaps, right group from 76.0% W, last one ending by 92% W.
        let top = [
            TouchButton::Menu,
            TouchButton::Chapters,
            TouchButton::ViewToggle,
            TouchButton::Help,
            TouchButton::Recover,
            TouchButton::QuickSave,
            TouchButton::QuickLoad,
        ];
        for b in top {
            let r = at(b).rect.expect("top button must be a plaque");
            assert!(near(r.h, 0.030 * 945., 3.), "{b:?} plaque height");
            assert!(near(r.w, 0.041 * 2048., 4.), "{b:?} plaque width");
        }
        assert!(near(at(TouchButton::Menu).rect.unwrap().x, 0.040 * 2048., 6.));
        assert!(near(
            at(TouchButton::QuickLoad).rect.unwrap().x + at(TouchButton::QuickLoad).rect.unwrap().w,
            0.911 * 2048.,
            8.
        ));
        // Top plaques carry the Spanish labels from the user's final guide
        // v19 (MENU has no accent: the Asrafel bitmap font has no É glyph).
        for (b, label) in [
            (TouchButton::Menu, "MENU"),
            (TouchButton::Chapters, "MAPA"),
            (TouchButton::ViewToggle, "VISTA"),
            (TouchButton::Help, "AYUDA"),
            (TouchButton::Recover, "PIE"),
            (TouchButton::QuickSave, "GUARDAR"),
            (TouchButton::QuickLoad, "CARGAR"),
        ] {
            assert_eq!(at(b).label, label, "{b:?} label");
            // Plaques render in the Verdana body font (Ui::center_body),
            // which has no É/Ñ glyphs: labels must stay plain ASCII.
            assert!(label.is_ascii(), "{b:?} label must be plain ASCII");
        }
        // Touch area of every button is its drawn area: tapping a centre
        // hits exactly that button.
        for b in [
            TouchButton::RunLock,
            TouchButton::PrimaryAttack,
            TouchButton::Jump,
            TouchButton::Hint,
            TouchButton::PrevToy,
        ] {
            assert_eq!(layout.hit_button(at(b).center), Some(b));
        }
        assert_eq!(layout.hit_button(layout.stick_default), None);
    }

    /// Every HUD button fires its own action (user request 2026-12-09):
    /// tap the drawn centre and the matching binding must trigger.
    /// Menu goes through ui_pressed(Escape); RunLock is a toggle that only
    /// fires Shift while the stick is moving.
    #[test]
    fn hud_buttons_fire_their_actions() {
        let screen = vec2(2048., 945.);
        let prefs = Preferences::default();
        let press = |touch: &mut TouchState, at: Vec2| {
            touch.update(
                &[TouchPoint {
                    id: 1,
                    phase: TouchPhase::Started,
                    position: at,
                }],
                screen,
                &prefs,
                true,
            );
        };
        let centre = |b: TouchButton, alive: bool| {
            let ctx = TouchContext {
                in_gameplay: true,
                alive,
                ..Default::default()
            };
            Layout::build(screen, &prefs, ctx)
                .buttons
                .iter()
                .find(|x| x.button == b)
                .unwrap()
                .center
        };
        // (button, binding) pairs: a tap on the drawn centre must fire it.
        for (b, binding) in [
            (TouchButton::Chapters, "Tab"),
            (TouchButton::ViewToggle, "V"),
            (TouchButton::Help, "H"),
            (TouchButton::Recover, "R"),
            (TouchButton::QuickSave, "F5"),
            (TouchButton::QuickLoad, "F9"),
            (TouchButton::PrimaryAttack, "Mouse 1"),
            (TouchButton::AlternateAttack, "Mouse 2"),
            (TouchButton::Jump, "Space"),
            (TouchButton::Interact, "E"),
            (TouchButton::Dive, "Ctrl"),
            (TouchButton::Hint, "C"),
            (TouchButton::PrevToy, "Wheel Up"),
            (TouchButton::Inventory, "I"),
            (TouchButton::NextToy, "Wheel Down"),
        ] {
            let mut touch = TouchState {
                context: TouchContext {
                    in_gameplay: true,
                    alive: true,
                    ..Default::default()
                },
                ..Default::default()
            };
            press(&mut touch, centre(b, true));
            assert!(
                touch.action(binding, true),
                "{b:?} tap must fire {binding}"
            );
        }
        // MENÚ: Escape through the UI path, not through action().
        {
            let mut touch = TouchState {
                context: TouchContext {
                    in_gameplay: true,
                    alive: true,
                    ..Default::default()
                },
                ..Default::default()
            };
            press(&mut touch, centre(TouchButton::Menu, true));
            assert!(touch.menu_pressed(), "Menu tap must fire Escape");
        }
        // PIE muerto: the top Recover pill fires Enter (REINTENTAR).
        {
            let mut touch = TouchState {
                context: TouchContext {
                    in_gameplay: true,
                    alive: false,
                    ..Default::default()
                },
                ..Default::default()
            };
            press(&mut touch, centre(TouchButton::Recover, false));
            assert!(
                touch.action("Enter", true),
                "dead Recover tap must fire Enter"
            );
        }
        // CORRER: each tap flips the toggle; Shift fires only while moving.
        {
            let mut touch = TouchState {
                context: TouchContext {
                    in_gameplay: true,
                    alive: true,
                    ..Default::default()
                },
                ..Default::default()
            };
            press(&mut touch, centre(TouchButton::RunLock, true));
            assert!(touch.sprint_locked, "first CORRE tap locks sprint");
            assert!(
                !touch.action("Shift", true),
                "Shift must not fire while standing still"
            );
            // Drag the stick so Alice moves, then Shift must fire.
            let stick = Layout::build(
                screen,
                &prefs,
                TouchContext {
                    in_gameplay: true,
                    alive: true,
                    ..Default::default()
                },
            )
            .stick_default;
            touch.update(
                &[TouchPoint {
                    id: 2,
                    phase: TouchPhase::Started,
                    position: stick,
                }],
                screen,
                &prefs,
                true,
            );
            // v0.32.0.27: recorrido 1,5x el radio visual (151 px a
            // 945p -> satura a 227 px), asi que el arrastre de prueba
            // es mas largo que el de antes (-100) para pasar de 0,5.
            touch.update(
                &[TouchPoint {
                    id: 2,
                    phase: TouchPhase::Moved,
                    position: stick + vec2(0., -170.),
                }],
                screen,
                &prefs,
                true,
            );
            assert!(
                touch.move_axis().length() > 0.5,
                "stick drag must move Alice"
            );
            assert!(
                touch.action("Shift", true),
                "CORRE + moving must fire Shift"
            );
            // Second tap unlocks.
            let mut touch2 = TouchState {
                context: TouchContext {
                    in_gameplay: true,
                    alive: true,
                    ..Default::default()
                },
                ..Default::default()
            };
            press(&mut touch2, centre(TouchButton::RunLock, true));
            press(&mut touch2, centre(TouchButton::RunLock, true));
            assert!(!touch2.sprint_locked, "second CORRE tap unlocks sprint");
        }
        // Joystick drag moves Alice; a free drag elsewhere turns the camera.
        {
            let mut touch = TouchState {
                context: TouchContext {
                    in_gameplay: true,
                    alive: true,
                    ..Default::default()
                },
                ..Default::default()
            };
            let stick = Layout::build(
                screen,
                &prefs,
                TouchContext {
                    in_gameplay: true,
                    alive: true,
                    ..Default::default()
                },
            )
            .stick_default;
            touch.update(
                &[TouchPoint {
                    id: 3,
                    phase: TouchPhase::Started,
                    position: stick,
                }],
                screen,
                &prefs,
                true,
            );
            touch.update(
                &[TouchPoint {
                    id: 3,
                    phase: TouchPhase::Moved,
                    position: stick + vec2(140., 0.),
                }],
                screen,
                &prefs,
                true,
            );
            assert!(touch.move_axis().x > 0.5, "stick right must move +X");
            let mut look = TouchState {
                context: TouchContext {
                    in_gameplay: true,
                    alive: true,
                    ..Default::default()
                },
                ..Default::default()
            };
            look.update(
                &[TouchPoint {
                    id: 4,
                    phase: TouchPhase::Started,
                    position: vec2(0.50 * 2048., 0.30 * 945.),
                }],
                screen,
                &prefs,
                true,
            );
            look.update(
                &[TouchPoint {
                    id: 4,
                    phase: TouchPhase::Moved,
                    position: vec2(0.50 * 2048. + 120., 0.30 * 945.),
                }],
                screen,
                &prefs,
                true,
            );
            assert!(
                look.look_radians(945., &prefs).x.abs() > 0.05,
                "free drag must turn the camera"
            );
        }
    }

    /// v0.32.0.23: la pildora "MANTEN PARA SALTAR" ya no aparece en
    /// juego: el usuario la quito porque no le servia. En el layout de
    /// una cinematica (y de la intro) no hay ningun boton SkipScene;
    /// el salto es solo aplastar la pantalla (any_touch_down).
    #[test]
    fn movie_context_layout_has_no_skip_pill() {
        let screen = vec2(1280., 720.);
        let prefs = Preferences::default();
        let ctx = TouchContext {
            cinematic_active: true,
            alive: true,
            ..Default::default()
        };
        let layout = Layout::build(screen, &prefs, ctx);
        assert!(
            layout
                .buttons
                .iter()
                .all(|b| b.button != TouchButton::SkipScene),
            "en una cinematica no debe haber pildora de saltar"
        );
    }

    /// v0.32.0.23: el salto vuelve a ser como venia antes de la .20:
    /// CUALQUIER dedo apoyado en la pantalla (joystick, zona vacia,
    /// centro o boton de accion) cuenta como "aplastar la pantalla"
    /// y, mantenido 0,65 s, salta la escena o la pelicula. Sin pildora
    /// y sin zona vacia quieta: el usuario lo pidio asi, y es el
    /// comportamiento original del port.
    #[test]
    fn any_touch_down_skips_a_scene_as_before() {
        let screen = vec2(1280., 720.);
        let prefs = Preferences::default();
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            cinematic_active: true,
            ..Default::default()
        };
        // Dedo en el joystick: cuenta (como venia originalmente).
        let mut touch = TouchState {
            context: ctx,
            ..Default::default()
        };
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Started,
                position: vec2(200., 580.),
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch.any_touch_down(), "stick hold must count");
        // Dedo en una zona vacia, lejos del centro: cuenta.
        let mut touch_empty = TouchState {
            context: ctx,
            ..Default::default()
        };
        touch_empty.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Started,
                position: vec2(700., 300.),
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch_empty.any_touch_down(), "empty-area hold must count");
        // Dedo en el centro: cuenta.
        let mut touch_centre = TouchState {
            context: ctx,
            ..Default::default()
        };
        touch_centre.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Started,
                position: screen * 0.5,
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch_centre.any_touch_down(), "centre hold must count");
        // Dedo en un boton de accion (SALTAR): cuenta.
        let mut touch_btn = TouchState {
            context: ctx,
            ..Default::default()
        };
        let jump_pos = Layout::build(screen, &prefs, ctx)
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::Jump)
            .unwrap()
            .center;
        touch_btn.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Started,
                position: jump_pos,
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch_btn.any_touch_down(), "action-button hold must count");
        // Sin ningun dedo: no cuenta.
        let touch_none = TouchState {
            context: ctx,
            ..Default::default()
        };
        assert!(!touch_none.any_touch_down(), "no touch must not count");
    }

    /// v0.32.0.23 (D2): el conejo se retinta a lavanda en la carga para
    /// que se lea sobre el medallon violeta oscuro sin moneda blanca:
    /// la tinta negra pasa a lavanda, el fondo transparente y los
    /// pixeles claros no se tocan.
    #[test]
    fn rabbit_recolor_tints_only_dark_ink_to_lavender() {
        // Tinta negra opaca -> lavanda (205, 195, 235) con shade 0.75.
        let mut px = vec![0u8, 0, 0, 255, 200, 200, 200, 255, 0, 0, 0, 0];
        recolor_rabbit_pixels(&mut px);
        assert_eq!(&px[0..4], &[153, 146, 176, 255]);
        // Pixel claro (lum > 0.75) no se toca aunque tenga alfa.
        assert_eq!(&px[4..8], &[200, 200, 200, 255]);
        // Transparente no se toca aunque sea negro.
        assert_eq!(&px[8..12], &[0, 0, 0, 0]);
        // El tinte del sol radial de cada arma es el color del arma,
        // mitad + 45 (misma receta que la maqueta D2).
        assert_eq!(TouchState::sunburst_tint(TouchButton::PrimaryAttack), {
            let (r, g, b) = (138 / 2 + 45, 111 / 2 + 45, 192 / 2 + 45);
            (r as f32 / 255., g as f32 / 255., b as f32 / 255.)
        });
    }

    /// Caza .20 (#28): el bloqueo de sprint no sobrevive al menu
    /// (suppress) ni a la muerte (contexto vivo -> muerto).
    #[test]
    fn sprint_lock_clears_on_suppress_and_on_death() {
        let screen = vec2(1280., 720.);
        let prefs = Preferences::default();
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        let run_pos = Layout::build(screen, &prefs, ctx)
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::RunLock)
            .unwrap()
            .center;
        let mut touch = TouchState {
            context: ctx,
            ..Default::default()
        };
        touch.update(
            &[TouchPoint {
                id: 1,
                phase: TouchPhase::Started,
                position: run_pos,
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch.sprint_locked, "CORRE tap locks sprint");
        touch.suppress();
        assert!(!touch.sprint_locked, "suppress must unlock sprint");
        // Volver a bloquear (otro dedo: el anterior quedo suprimido)
        // y morir: el cambio de contexto lo limpia.
        touch.update(
            &[TouchPoint {
                id: 2,
                phase: TouchPhase::Started,
                position: run_pos,
            }],
            screen,
            &prefs,
            true,
        );
        assert!(touch.sprint_locked, "CORRE tap locks sprint again");
        touch.set_context(TouchContext {
            in_gameplay: true,
            alive: false,
            ..Default::default()
        });
        assert!(!touch.sprint_locked, "death must unlock sprint");
    }

    /// Caza .20 (#17): el panel del inspector no tapa el boton USAR
    /// a 1280x720, ni con All Size al maximo.
    #[test]
    fn inspector_panel_leaves_use_button_touchable_at_1280x720() {
        let (w, h): (f32, f32) = (1280., 720.);
        let s = (h / 540.).clamp(0.65, 2.4).min(w / 900.);
        let (panel, _) = TouchEditor::inspector_panel(w, h, s);
        assert!(
            panel.right() <= 0.69 * w + 0.01,
            "panel right {} must clear the action cluster",
            panel.right()
        );
        // USAR: centro (0.78*w, 0.709*h), radio 0.085*h (All Size 1.0).
        let use_btn = vec2(0.780 * w, 0.709 * h);
        assert!(
            !panel.contains(use_btn),
            "panel must not cover the USAR centre"
        );
        assert!(
            panel.right() < use_btn.x - 0.085 * h,
            "panel must clear the whole USAR button"
        );
        // Tambien con All Size al maximo (1.6): radio mayor, sigue libre.
        assert!(
            panel.right() < use_btn.x - 0.085 * h * 1.6,
            "panel must clear USAR even at All Size 1.6"
        );
    }

    /// Caza .20 (#16): "REINTENTAR" cabe legible con All Size al
    /// minimo: a 1280x720 con All Size 0,6 la pildora era de 31,5 px
    /// y el texto quedaba a ~4,5 px. Ahora la pildora se ensancha
    /// segun la etiqueta (Verdana "REINTENTAR" = 71 px a 12 px).
    #[test]
    fn retry_plaque_widens_to_fit_its_label_at_min_all_size() {
        let screen = vec2(1280., 720.);
        let mut prefs = Preferences::default();
        prefs.touch_scale = 0.6;
        let ctx = TouchContext {
            in_gameplay: true,
            alive: false,
            ..Default::default()
        };
        let layout = Layout::build(screen, &prefs, ctx);
        let pill = layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::Recover)
            .unwrap();
        assert_eq!(pill.label, "REINTENTAR");
        let rect = pill.rect.unwrap();
        assert!(
            rect.w > 60.,
            "REINTENTAR pill must fit its label at All Size 0.6, was {} px",
            rect.w
        );
    }

    /// v0.32.0.24 (error 1): con All Size > 1.0 los radios crecen pero
    /// los centros son fijos, asi que los circulos tactiles (radio *
    /// 0.88) del cluster se cruzaban desde gs ~= 1,02 a 1280x720 y un
    /// toque entre SALTAR y AGACHARSE disparaba siempre AGACHARSE. El
    /// crecimiento efectivo esta capado por grupo: ningun par de
    /// medallones visibles puede solapar su zona de toque a 1.1/1.3/1.6,
    /// a 1280x720 ni a 1600x720. El stick queda fuera: los botones se
    /// comprueban antes que su zona, asi que no puede robarles un toque.
    /// v0.32.0.26 (caza 2, error N1): la capa tenia suelo 1.0, asi que
    /// en aspectos mas estrechos que 16:9 (16:10, 4:3, plegable) los
    /// medallones ya se solapaban a gs = 1.0. La capa ahora baja de 1.0
    /// solo cuando a 1.0 ya hay solape, asi que el test cubre tambien
    /// 1920x1200, 1024x768 y 2208x1768.
    #[test]
    fn all_size_above_one_never_overlaps_medallion_hit_circles() {
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        for (w, h) in [
            (1280., 720.),
            (1600., 720.),
            (2340., 1080.),
            (1920., 1200.),
            (1280., 800.),
            (1024., 768.),
            (2208., 1768.),
        ] {
            for gs in [1.0, 1.1, 1.3, 1.6] {
                let mut prefs = Preferences::default();
                prefs.touch_scale = gs;
                let layout = Layout::build(vec2(w, h), &prefs, ctx);
                let circles: Vec<&ButtonRegion> = layout
                    .buttons
                    .iter()
                    .filter(|b| b.visible && b.rect.is_none())
                    .collect();
                assert!(
                    circles.len() >= 10,
                    "expected the 10 medallions (cluster 6 + toys 3 + CORRE), got {}",
                    circles.len()
                );
                for i in 0..circles.len() {
                    for j in i + 1..circles.len() {
                        let a = circles[i];
                        let b = circles[j];
                        let dist = a.center.distance(b.center);
                        let hit = (a.radius + b.radius) * 0.88;
                        assert!(
                            dist + 0.01 >= hit,
                            "solape a {w}x{h} gs={gs}: {}-{} dist={dist:.1} suma radios tactiles={hit:.1}",
                            a.label, b.label
                        );
                    }
                }
            }
        }
    }

    /// v0.32.0.24 (error 1): la capa no toca el layout aprobado a All
    /// Size 1.0: radios y centros del cluster y los juguetes quedan
    /// exactamente como los aprobo el usuario.
    #[test]
    fn all_size_one_keeps_approved_medallion_sizes() {
        let prefs = Preferences::default();
        assert_eq!(prefs.touch_scale, 1.);
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        let layout = Layout::build(vec2(1280., 720.), &prefs, ctx);
        let jump = layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::Jump)
            .unwrap();
        assert!((jump.radius - 0.085 * 720.).abs() < 0.01);
        assert!((jump.center.x - 0.847 * 1280.).abs() < 0.01);
        assert!((jump.center.y - 0.585 * 720.).abs() < 0.01);
        let toy = layout
            .buttons
            .iter()
            .find(|b| b.button == TouchButton::Inventory)
            .unwrap();
        assert!((toy.radius - 0.052 * 720.).abs() < 0.01);
        assert!((toy.center.x - 0.50 * 1280.).abs() < 0.01);
    }

    /// v0.32.0.26 (caza 2, error N1): la capa baja de 1.0 SOLO en
    /// aspectos estrechos, donde a 1.0 ya hay solape. En el telefono del
    /// usuario (2340x1080) el radio queda exacto como lo aprobo; en
    /// 1024x768 (4:3) el cluster se achica a ~0,742x y en el plegable
    /// 2208x1768 a ~0,696x, lo justo para no solapar.
    #[test]
    fn all_size_one_shrinks_only_on_narrow_aspects() {
        let ctx = TouchContext {
            in_gameplay: true,
            alive: true,
            ..Default::default()
        };
        let prefs = Preferences::default();
        assert_eq!(prefs.touch_scale, 1.);
        // Aspectos anchos: radio exacto, sin encoger.
        for (w, h) in [(2340., 1080.), (1600., 720.)] {
            let layout = Layout::build(vec2(w, h), &prefs, ctx);
            let jump = layout
                .buttons
                .iter()
                .find(|b| b.button == TouchButton::Jump)
                .unwrap();
            assert!(
                (jump.radius - 0.085 * h).abs() < 0.01,
                "a {w}x{h} el radio debe quedar exacto a 1.0, era {}",
                jump.radius
            );
        }
        // Aspectos estrechos: el radio baja lo justo para no solapar.
        for (w, h, expected) in [(1024., 768., 0.742), (2208., 1768., 0.696)] {
            let layout = Layout::build(vec2(w, h), &prefs, ctx);
            let jump = layout
                .buttons
                .iter()
                .find(|b| b.button == TouchButton::Jump)
                .unwrap();
            let got = jump.radius / (0.085 * h);
            assert!(
                (got - expected).abs() < 0.005,
                "a {w}x{h} el factor debia ser ~{expected}, era {got:.3}"
            );
        }
    }
}
