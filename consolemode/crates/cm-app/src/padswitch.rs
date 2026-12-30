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

struct State { exe: Option<String>, running: bool, profile: String, hide: bool, hidhide: bool, startup: bool, custom: Vec<String>, pads: Vec<PadLine> }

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
    }
}
