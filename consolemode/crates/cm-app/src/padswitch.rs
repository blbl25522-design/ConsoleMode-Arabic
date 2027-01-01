//! Sistema → Controles → PadSwitch (github.com/blbl25522-design/PadSwitch): the controllers as Xbox,
//! PS4 or themselves, picked from the couch. PadSwitch takes `--profile <id>`, `--hide on|off`,
//! `--startup on|off`, `--mode <type> <pad>`, `--rumble <percent> <pad>`, `--light <percent> <pad>`
//! and `--show`, hands them to the open one (or opens in the tray to do it), and writes what it runs,
//! its controllers and where it lives to `%LOCALAPPDATA%\PadSwitch\status.txt`.

use std::{path::{Path, PathBuf}, sync::Mutex, time::Duration};

use gpui::Context;

use crate::{home::Console, i18n::{n, t}, settings::{Row, Section, Value, intern}};

pub const SECTION: &str = n("Converter controles (PadSwitch)");
pub const TYPE_ROW: &str = n("Tipo dos controles");
pub const TYPE_DESC: &str = n("O PadSwitch transforma os controles em Xbox ou PS4. Se estiver fechado, ele abre na bandeja.");
pub const HIDE_ROW: &str = n("Esconder dos jogos os controles originais");
pub const HIDE_DESC: &str = n("Os jogos veem só o controle convertido, sem jogadores repetidos.");
pub const STARTUP_ROW: &str = n("Abrir o PadSwitch com o Windows");
pub const STARTUP_DESC: &str = n("Os controles já ficam convertidos ao ligar o PC.");
pub const OPEN_ROW: &str = n("Abrir o PadSwitch");
pub const OPEN_DESC: &str = n("Calibragem, botões, ordem dos jogadores e novos perfis ficam na janela do PadSwitch.");
pub const NO_PADS_ROW: &str = n("Controles");
pub const NOT_FOUND: &str = n("Não encontrado");
const NEEDS_HIDHIDE: &str = n("Requer HidHide");
const NO_PADS: &str = n("Nenhum controle conectado");
const CLOSED: &str = n("Escolha um perfil para abrir o PadSwitch");
const DOWNLOAD: &str = n("Baixar");
const CUSTOM: &str = n("Personalizado");
// one section per controller
const PAD_TYPE: &str = n("Converter este controle em");
const PAD_RUMBLE: &str = n("Vibração");
const PAD_RUMBLE_DESC: &str = n("Quanto da vibração do jogo chega ao controle.");
const PAD_LIGHT: &str = n("Luz do controle");
const CANNOT_CONVERT: &str = n("Não pode ser convertido");
const ORIGINAL: &str = n("Original");
const OFF: &str = n("Desligada");
const OWN_LIGHT: &str = n("A do próprio controle");

const ROWS: [&str; 4] = [TYPE_ROW, HIDE_ROW, STARTUP_ROW, OPEN_ROW];
const PAD_ROWS: [&str; 3] = [PAD_TYPE, PAD_RUMBLE, PAD_LIGHT];
const MODES: [&str; 3] = ["Original", "Xbox", "Ps4"];
const RUMBLE: [i32; 5] = [0, 25, 50, 75, 100];
const LIGHT: [i32; 5] = [-1, 0, 25, 50, 100];
const ORDER_ROW: &str = n("Ordem dos jogadores");
const ORDER_GO: &str = n("Começar");
const SETTINGS_ROW: &str = n("Calibragem e botões");
const SETTINGS_GO: &str = n("Abre o PadSwitch");
pub const PICK_NOW: &str = n("Jogador {0}: aperte A no seu controle");
pub const PICK_HINT: &str = n("Os jogadores apertam A, um de cada vez. B termina.");
const PICK_DONE: &str = n("Ordem dos jogadores salva");
const RELEASES: &str = "https://github.com/blbl25522-design/PadSwitch/releases/latest";
/// PadSwitch's ready-made profiles, by id.
const BUILT_INS: [(&str, &str); 4] = [
    ("*original", n("Todos originais (sem conversão)")),
    ("*xbox", n("Todos Xbox")),
    ("*ps4", n("Todos PS4")),
    ("*brawlhalla", n("Brawlhalla (até 8 jogadores)")),
];

/// The profile ids behind the choices shown now ("" for a setup that is no profile).
static IDS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// The controller sections shown now: their title and PadSwitch's key for the pad.
static PAD_SECTIONS: Mutex<Vec<(&'static str, String)>> = Mutex::new(Vec::new());

#[derive(Debug, PartialEq)]
pub struct PadLine { key: String, mode: usize, can_convert: bool, rumble: i32, light: i32, has_light: bool, battery: String, name: String }

struct State { exe: Option<String>, running: bool, profile: String, hide: bool, hidhide: bool, startup: bool, custom: Vec<String>, pads: Vec<PadLine>, picking: Option<(usize, usize)>, companions: Vec<String> }

/// The value shown on the right of a row of the PadSwitch panel in the session menu.
#[derive(Clone, Debug, PartialEq)]
pub enum GuideValue { Text(String), Toggle(bool), None }

/// What A does on a row of that panel.
#[derive(Clone, Debug, PartialEq)]
enum GuideAct { Nothing, Send(String), Order, Open }

/// One row of the PadSwitch panel in the session menu (☰ held).
#[derive(Clone, Debug, PartialEq)]
pub struct GuideRow { pub label: String, pub value: GuideValue, act: GuideAct }

impl GuideRow {
    pub fn active(&self) -> bool { self.act != GuideAct::Nothing }
}

/// `picking=2/4` in the status file: players picked so far, pads connected.
fn picking(text: &str) -> Option<(usize, usize)> {
    let v = field(text, "picking=")?;
    let (a, b) = v.split_once('/')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

/// The panel's rows: profile, hiding, player order, then each controller (type, rumble, light), then the window.
fn guide_rows(s: &State) -> Vec<GuideRow> {
    let row = |label: String, value: GuideValue, act: GuideAct| GuideRow { label, value, act };
    if s.exe.is_none() { return vec![row(t(NOT_FOUND).into(), GuideValue::Text(t(DOWNLOAD).into()), GuideAct::Send(String::new()))]; }
    let mut rows = Vec::new();
    // profile: A goes to the next one (PadSwitch's own, then the ones saved in it)
    let mut ids: Vec<(String, String)> = BUILT_INS.iter().map(|(id, l)| (id.to_string(), t(l).to_string())).collect();
    ids.extend(s.custom.iter().map(|c| (c.clone(), c.clone())));
    let at = ids.iter().position(|(id, _)| *id == s.profile);
    let shown = at.map(|i| ids[i].1.clone()).unwrap_or_else(|| t(CUSTOM).into());
    let next = &ids[at.map_or(0, |i| (i + 1) % ids.len())].0;
    rows.push(row(t(TYPE_ROW).into(), GuideValue::Text(shown), GuideAct::Send(format!("--profile \"{}\"", next.replace('"', "")))));
    if s.hidhide {
        rows.push(row(t(HIDE_ROW).into(), GuideValue::Toggle(s.hide), GuideAct::Send(format!("--hide {}", if s.hide { "off" } else { "on" }))));
    } else {
        rows.push(row(t(HIDE_ROW).into(), GuideValue::Text(t(NEEDS_HIDHIDE).into()), GuideAct::Nothing));
    }
    if !s.running {
        rows.push(row(t(CLOSED).into(), GuideValue::None, GuideAct::Nothing));
    } else if s.pads.is_empty() {
        rows.push(row(t(NO_PADS).into(), GuideValue::None, GuideAct::Nothing));
    } else {
        rows.push(row(t(ORDER_ROW).into(), GuideValue::Text(t(ORDER_GO).into()), GuideAct::Order));
    }
    for (i, p) in s.pads.iter().enumerate() {
        let key = p.key.replace('"', "");
        let name = if p.name.is_empty() { t(NO_PADS_ROW).to_string() } else { p.name.clone() };
        let label = if p.battery.is_empty() { format!("{}. {name}", i + 1) } else { format!("{}. {name} · {}", i + 1, p.battery) };
        if p.can_convert {
            let mode = [t(ORIGINAL), "Xbox", "PS4"][p.mode.min(2)].to_string();
            rows.push(row(label, GuideValue::Text(mode), GuideAct::Send(format!("--mode {} \"{key}\"", MODES[(p.mode + 1) % 3]))));
        } else {
            rows.push(row(label, GuideValue::Text(t(CANNOT_CONVERT).into()), GuideAct::Nothing));
        }
        let r = nearest(&RUMBLE, p.rumble);
        let rumble = if RUMBLE[r] == 0 { t(OFF).to_string() } else { format!("{}%", RUMBLE[r]) };
        rows.push(row(format!("{}. {}", i + 1, t(PAD_RUMBLE)), GuideValue::Text(rumble), GuideAct::Send(format!("--rumble {} \"{key}\"", RUMBLE[(r + 1) % RUMBLE.len()]))));
        if p.has_light {
            let l = nearest(&LIGHT, p.light);
            let light = match LIGHT[l] { -1 => t(OWN_LIGHT).to_string(), 0 => t(OFF).to_string(), v => format!("{v}%") };
            rows.push(row(format!("{}. {}", i + 1, t(PAD_LIGHT)), GuideValue::Text(light), GuideAct::Send(format!("--light {} \"{key}\"", LIGHT[(l + 1) % LIGHT.len()]))));
        }
    }
    rows.push(row(t(SETTINGS_ROW).into(), GuideValue::Text(t(SETTINGS_GO).into()), GuideAct::Open));
    rows
}

fn folder() -> Option<PathBuf> { std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("PadSwitch")) }

/// `key=value` from PadSwitch's small text files.
fn field(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| l.trim_start_matches('\u{feff}').strip_prefix(key)).map(|v| v.trim().to_string())
}

/// The sections of PadSwitch's profiles file: its own profiles, by name.
pub fn custom_profiles(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.trim_start_matches('\u{feff}').trim().strip_prefix('[').and_then(|l| l.strip_suffix(']')))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// The `pad=` lines of the status file: key, type, can convert, rumble, light, has light, battery, name.
pub fn pad_lines(text: &str) -> Vec<PadLine> {
    text.lines().filter_map(|l| l.strip_prefix("pad=")).filter_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() < 8 || f[0].is_empty() { return None; }
        Some(PadLine {
            key: f[0].to_string(),
            mode: MODES.iter().position(|m| *m == f[1]).unwrap_or(0),
            can_convert: f[2] == "1",
            rumble: f[3].parse().unwrap_or(100),
            light: f[4].parse().unwrap_or(-1),
            has_light: f[5] == "1",
            battery: f[6].trim().to_string(),
            name: f[7].trim().to_string(),
        })
    }).collect()
}

/// The option nearest to a value.
fn nearest(options: &[i32], v: i32) -> usize {
    (0..options.len()).min_by_key(|&i| (options[i] - v).abs()).unwrap_or(0)
}

fn read() -> State {
    let dir = folder();
    let text = |name: &str| dir.as_ref().and_then(|d| std::fs::read_to_string(d.join(name)).ok()).unwrap_or_default();
    let status = text("status.txt");
    let settings = text("settings.txt");
    let running = cm_platform::launch::is_running("PadSwitch");
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let exe = field(&status, "exe=")
        .into_iter()
        .chain([format!(r"{local}\Programs\PadSwitch\PadSwitch.exe"), format!(r"{local}\PadSwitch\PadSwitch.exe")])
        .find(|p| !p.is_empty() && Path::new(p).is_file());
    // the open PadSwitch says what it runs; a closed one starts with what it saved
    let live = |key: &str| if running { field(&status, key) } else { None };
    let profile = live("profile=").or_else(|| field(&settings, "profile=")).unwrap_or_default();
    let hide = live("hide=").or_else(|| field(&settings, "hide=")).as_deref() == Some("1");
    State {
        exe, running, profile, hide,
        hidhide: field(&status, "hidhide=").as_deref() != Some("0"),
        startup: field(&status, "startup=").as_deref() == Some("1"),
        custom: custom_profiles(&text("profiles.txt")),
        pads: if running { pad_lines(&status) } else { Vec::new() },
        picking: if running { picking(&status) } else { None },
        companions: if running { status.lines().filter_map(|l| l.strip_prefix("companion=")).map(|c| c.trim().to_string()).collect() } else { Vec::new() },
    }
}

impl Console {
    /// Controles opened, or a command went through: the rows show what PadSwitch runs now.
    pub(crate) fn refresh_padswitch(&mut self) {
        let s = read();
        let mut ids: Vec<String> = BUILT_INS.iter().map(|(id, _)| id.to_string()).collect();
        let mut labels: Vec<&'static str> = BUILT_INS.iter().map(|(_, label)| *label).collect();
        for name in &s.custom { ids.push(name.clone()); labels.push(intern(name)); }
        let sel = match ids.iter().position(|id| *id == s.profile) {
            Some(i) => i,
            None => { ids.push(String::new()); labels.push(CUSTOM); ids.len() - 1 }
        };
        *IDS.lock().unwrap_or_else(|e| e.into_inner()) = ids;
        let found = s.exe.is_some();
        let mut rows = vec![
            r(TYPE_ROW, TYPE_DESC, if found { Value::Choice(labels, sel) } else { Value::Info(NOT_FOUND) }),
            r(HIDE_ROW, HIDE_DESC, if !found { Value::DisabledLink } else if !s.hidhide { Value::Info(NEEDS_HIDHIDE) } else { Value::Toggle(s.hide) }),
            r(STARTUP_ROW, STARTUP_DESC, if found { Value::Toggle(s.startup) } else { Value::DisabledLink }),
        ];
        if found && s.pads.is_empty() { rows.push(r(NO_PADS_ROW, "", Value::Info(if s.running { NO_PADS } else { CLOSED }))); }
        rows.push(r(OPEN_ROW, OPEN_DESC, Value::Link(if found { None } else { Some(DOWNLOAD) })));

        // a section of its own for each controller, after PadSwitch's
        let mut pad_sections = Vec::new();
        let mut shown = Vec::new();
        for (i, p) in s.pads.iter().enumerate() {
            let title = intern(&format!("{}. {}", i + 1, if p.name.is_empty() { t(NO_PADS_ROW) } else { p.name.as_str() }));
            let battery = intern(&p.battery);
            let mut pad_rows = vec![
                r(PAD_TYPE, battery, if p.can_convert { Value::Choice(vec![ORIGINAL, "Xbox", "PS4"], p.mode) } else { Value::Info(CANNOT_CONVERT) }),
                r(PAD_RUMBLE, PAD_RUMBLE_DESC, Value::Choice(vec![OFF, "25%", "50%", "75%", "100%"], nearest(&RUMBLE, p.rumble))),
            ];
            if p.has_light { pad_rows.push(r(PAD_LIGHT, "", Value::Choice(vec![OWN_LIGHT, OFF, "25%", "50%", "100%"], nearest(&LIGHT, p.light)))); }
            pad_sections.push(Section { title, rows: pad_rows });
            shown.push((title, p.key.clone()));
        }
        let old: Vec<&'static str> = PAD_SECTIONS.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|(t, _)| *t).collect();
        *PAD_SECTIONS.lock().unwrap_or_else(|e| e.into_inner()) = shown;

        let (focus_cat, focus_sec) = (self.nav.category, self.nav.section);
        if let Some((ci, c)) = self.system.iter_mut().enumerate().find(|(_, c)| c.sections.iter().any(|x| x.title == SECTION)) {
            let at = c.sections.iter().position(|x| x.title == SECTION).unwrap_or(0);
            c.sections[at].rows = rows;
            while at + 1 < c.sections.len() && old.contains(&c.sections[at + 1].title) { c.sections.remove(at + 1); }
            for (j, sec) in pad_sections.into_iter().enumerate() { c.sections.insert(at + 1 + j, sec); }
            // the focus stays on a row that exists
            if focus_cat == Some(ci) {
                self.nav.section = focus_sec.min(c.sections.len() - 1);
                self.nav.row = self.nav.row.min(c.sections[self.nav.section].rows.len().saturating_sub(1));
            }
        }
    }

    pub(crate) fn is_padswitch_row(section: &str, title: &str) -> bool {
        (section == SECTION && ROWS.contains(&title))
            || (PAD_ROWS.contains(&title) && PAD_SECTIONS.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|(t, _)| *t == section))
    }

    /// A PadSwitch row was pressed or a choice picked: PadSwitch is told, then read again.
    pub(crate) fn padswitch_row_changed(&mut self, section: &str, title: &str, value: Value, cx: &mut Context<Self>) {
        let Some(exe) = read().exe else {
            crate::startup_log("PadSwitch: não encontrado, abrindo a página de download");
            cm_platform::launch::open(RELEASES);
            return;
        };
        let pad = PAD_SECTIONS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(t, _)| *t == section).map(|(_, k)| k.replace('"', ""));
        let on_off = |on: &bool| if *on { "on" } else { "off" };
        let args = match (pad, title, &value) {
            (None, TYPE_ROW, Value::Choice(_, i)) => {
                let id = IDS.lock().unwrap_or_else(|e| e.into_inner()).get(*i).cloned().unwrap_or_default();
                if id.is_empty() { return; }
                format!("--profile \"{}\"", id.replace('"', ""))
            }
            (None, HIDE_ROW, Value::Toggle(on)) => format!("--hide {}", on_off(on)),
            (None, STARTUP_ROW, Value::Toggle(on)) => format!("--startup {}", on_off(on)),
            (None, OPEN_ROW, _) => "--show".into(),
            (Some(key), PAD_TYPE, Value::Choice(_, i)) => format!("--mode {} \"{key}\"", MODES[(*i).min(2)]),
            (Some(key), PAD_RUMBLE, Value::Choice(_, i)) => format!("--rumble {} \"{key}\"", RUMBLE[(*i).min(4)]),
            (Some(key), PAD_LIGHT, Value::Choice(_, i)) => format!("--light {} \"{key}\"", LIGHT[(*i).min(4)]),
            _ => return,
        };
        if cm_platform::launch::start_exe(&exe, &args).is_none() {
            self.show_toast(t("Não foi possível abrir o PadSwitch"), cx);
            return self.refresh_padswitch();
        }
        crate::startup_log(&format!("PadSwitch: {args}"));
        // PadSwitch writes what it runs a moment later
        cx.spawn(async move |this, cx| {
            for wait in [700, 1500] {
                cx.background_executor().timer(Duration::from_millis(wait)).await;
                let _ = this.update(cx, |c, cx| { c.refresh_padswitch(); cx.notify(); });
            }
        }).detach();
    }
}

/// `--companion` went to the PadSwitch running now (sent once per PadSwitch run).
static COMPANION_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// mute.txt is being kept fresh.
static MUTING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Every few seconds: while PadSwitch hides the real controllers from games, it is asked to show them
/// to this app (HidHide's list of allowed programs); once it does, the controllers are read from them.
pub fn companion_tick() {
    use std::sync::atomic::Ordering;
    let s = read();
    let own = std::env::current_exe().ok().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let allowed = s.running && s.hide && !own.is_empty() && s.companions.iter().any(|c| c.eq_ignore_ascii_case(&own));
    crate::input::allow_real_pads(allowed);
    if !s.running { COMPANION_ASKED.store(false, Ordering::Relaxed); return; }
    if s.hide && !allowed && !own.is_empty() && !COMPANION_ASKED.swap(true, Ordering::Relaxed) {
        if let Some(exe) = s.exe {
            let args = format!("--companion \"{}\"", own.replace('"', ""));
            if cm_platform::launch::start_exe(&exe, &args).is_some() { crate::startup_log(&format!("PadSwitch: {args}")); }
        }
    }
}

/// While the session menu is open (and the real controllers are read here), PadSwitch keeps its
/// virtual pads at rest: the game behind does not move with the menu. A file touched twice a
/// second; PadSwitch lets go by itself 1.5 s after the last touch (this app closed or crashed).
pub fn mute_tick(on: bool) {
    use std::sync::atomic::Ordering;
    let Some(file) = folder().map(|d| d.join("mute.txt")) else { return };
    if on {
        let _ = std::fs::write(&file, "1");
        if !MUTING.swap(true, Ordering::Relaxed) { crate::startup_log("PadSwitch: controles virtuais em repouso (menu aberto)"); }
    } else if MUTING.swap(false, Ordering::Relaxed) {
        let _ = std::fs::remove_file(&file);
    }
}

impl Console {
    /// The PadSwitch panel of the session menu got focus, or a command went through: its rows, fresh.
    pub(crate) fn refresh_padswitch_guide(&mut self) {
        self.ps_rows = guide_rows(&read());
        if self.ps_picking.is_none() { self.guide_row = self.guide_row.min(self.ps_rows.len().saturating_sub(1)); }
    }

    /// Tells the open PadSwitch (or starts it in the tray); both PadSwitch views are read again a moment later.
    fn padswitch_send(&mut self, args: &str, cx: &mut Context<Self>) -> bool {
        let Some(exe) = read().exe else {
            cm_platform::launch::open(RELEASES);
            return false;
        };
        if cm_platform::launch::start_exe(&exe, args).is_none() {
            self.show_toast(t("Não foi possível abrir o PadSwitch"), cx);
            return false;
        }
        crate::startup_log(&format!("PadSwitch: {args}"));
        cx.spawn(async move |this, cx| {
            for wait in [500, 1200] {
                cx.background_executor().timer(Duration::from_millis(wait)).await;
                let _ = this.update(cx, |c, cx| { c.refresh_padswitch(); c.refresh_padswitch_guide(); cx.notify(); });
            }
        }).detach();
        true
    }

    /// A button on the PadSwitch panel: ↑↓ pick a row, A changes it. While players pick their order
    /// the pads belong to PadSwitch (A is theirs), and B ends it. False: not this panel's button.
    pub(crate) fn padswitch_guide_press(&mut self, p: crate::input::Pad, cx: &mut Context<Self>) -> bool {
        use crate::input::Pad;
        if self.ps_picking.is_some() {
            if p == Pad::B {
                self.padswitch_send("--order-stop", cx);
                self.ps_picking = None;
                self.sounds.play(crate::sound::Sound::Back);
            }
            return true;
        }
        let n = self.ps_rows.len();
        match p {
            Pad::Up | Pad::Down if n > 0 => {
                self.guide_row = if p == Pad::Up { (self.guide_row + n - 1) % n } else { (self.guide_row + 1) % n };
                self.sounds.play(crate::sound::Sound::Move);
                true
            }
            Pad::A => {
                let Some(act) = self.ps_rows.get(self.guide_row).map(|r| r.act.clone()) else { return true };
                match act {
                    GuideAct::Nothing => return true,
                    GuideAct::Send(args) if args.is_empty() => { cm_platform::launch::open(RELEASES); }
                    GuideAct::Send(args) => { self.padswitch_send(&args, cx); }
                    GuideAct::Order => {
                        if self.padswitch_send("--order", cx) { self.watch_order(cx); }
                    }
                    GuideAct::Open => {
                        // PadSwitch's window (calibration, buttons, new profiles) in front; the menu steps aside
                        if self.padswitch_send("--show", cx) {
                            cx.spawn(async move |this, cx| {
                                let mut found = None;
                                for _ in 0..10 {
                                    cx.background_executor().timer(Duration::from_millis(200)).await;
                                    found = cm_platform::session_menu_win::list_windows().into_iter()
                                        .find(|w| w.exe.as_deref().is_some_and(|e| e.to_ascii_lowercase().ends_with("\\padswitch.exe")))
                                        .map(|w| w.hwnd);
                                    if found.is_some() { break; }
                                }
                                let _ = this.update(cx, |c, cx| if matches!(c.view, crate::home::View::Guide { .. }) { c.dismiss_overlay(false, found, cx) });
                            }).detach();
                        }
                    }
                }
                self.sounds.play(crate::sound::Sound::Confirm);
                true
            }
            _ => false,
        }
    }

    /// Player order: the panel follows PadSwitch ("player N, press A") until every pad was picked.
    fn watch_order(&mut self, cx: &mut Context<Self>) {
        self.ps_picking = Some((0, read().pads.len()));
        cx.spawn(async move |this, cx| {
            let mut seen = false;
            for step in 0..600u32 {
                cx.background_executor().timer(Duration::from_millis(250)).await;
                let now = read().picking;
                seen |= now.is_some();
                let go_on = this.update(cx, |c, cx| {
                    if c.ps_picking.is_none() { return false; }
                    match now {
                        Some(p) => { c.ps_picking = Some(p); cx.notify(); true }
                        // PadSwitch had not started yet: a moment more
                        None if !seen && step < 12 => true,
                        None => {
                            c.ps_picking = None;
                            if seen { c.show_toast(t(PICK_DONE), cx); c.sounds.play(crate::sound::Sound::Confirm); }
                            c.refresh_padswitch_guide();
                            cx.notify();
                            false
                        }
                    }
                }).unwrap_or(false);
                if !go_on { break; }
            }
        }).detach();
    }
}

fn r(title: &'static str, desc: &'static str, value: Value) -> Row { Row { title, desc, value } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_padswitch_files() {
        let status = "\u{feff}exe=C:\\Games\\PadSwitch\\PadSwitch.exe\nprofile=*ps4\npaused=1\n";
        assert_eq!(field(status, "exe=").as_deref(), Some(r"C:\Games\PadSwitch\PadSwitch.exe"));
        assert_eq!(field(status, "profile=").as_deref(), Some("*ps4"));
        assert_eq!(field(status, "paused=").as_deref(), Some("1"));
        assert_eq!(field(status, "lang="), None);
        let profiles = "\u{feff}[Sofá]\nothers=Xbox\npad=abc\tPs4\tPad\n\n[ Rocket League ]\nothers=Ps4\n\n[]\n";
        assert_eq!(custom_profiles(profiles), vec!["Sofá".to_string(), "Rocket League".to_string()]);
        let pads = pad_lines("hide=1\npad=HID#054C\tPs4\t1\t50\t-1\t1\t80% charging\tDualSense\npad=bad\npad=#3\tXbox\t0\t100\t25\t0\tWired\tXbox 360\n");
        assert_eq!(pads.len(), 2);
        assert_eq!((pads[0].key.as_str(), pads[0].mode, pads[0].rumble, pads[0].light, pads[0].has_light), ("HID#054C", 2, 50, -1, true));
        assert_eq!((pads[1].mode, pads[1].can_convert, pads[1].name.as_str()), (1, false, "Xbox 360"));
        assert_eq!((nearest(&RUMBLE, 60), nearest(&LIGHT, -1), nearest(&LIGHT, 30)), (2, 0, 2));
        assert_eq!((picking("picking=2/4\n"), picking("hide=1\n"), picking("picking=x/4")), (Some((2, 4)), None, None));
    }
}
