//! WinRepairKit v2.0 - GUI (egui), Emerald theme.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Margin, RichText, Sense, Stroke, Vec2,
};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

// ---------- Emerald theme ----------
const KOFI_URL: &str = "https://ko-fi.com/raulcapelaru";
const BG: Color32 = Color32::from_rgb(0x0f, 0x14, 0x12);
const PANEL: Color32 = Color32::from_rgb(0x15, 0x1c, 0x19);
const CARD: Color32 = Color32::from_rgb(0x1b, 0x24, 0x20);
const BORDER: Color32 = Color32::from_rgb(0x26, 0x33, 0x2d);
const TEXT: Color32 = Color32::from_rgb(0xe6, 0xef, 0xe9);
const MUTED: Color32 = Color32::from_rgb(0x8a, 0xa0, 0x97);
const ACCENT: Color32 = Color32::from_rgb(0x34, 0xd3, 0x99);
const ACCENT2: Color32 = Color32::from_rgb(0x2d, 0xd4, 0xbf);
const ON_ACCENT: Color32 = Color32::from_rgb(0x06, 0x25, 0x1a);
const KOFI: Color32 = Color32::from_rgb(0xff, 0x7a, 0x70);
const WARN: Color32 = Color32::from_rgb(0xf5, 0x9e, 0x0b);

// ---------- Language ----------
#[derive(Clone, Copy, PartialEq)]
enum Lang {
    En,
    Ro,
}

#[cfg(windows)]
fn detect_lang() -> Lang {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    let id = unsafe { GetUserDefaultUILanguage() };
    if id & 0x3FF == 0x18 {
        Lang::Ro
    } else {
        Lang::En
    }
}
#[cfg(not(windows))]
fn detect_lang() -> Lang {
    Lang::En
}

struct Tr {
    tag: &'static str,
    run: &'static str,
    stop: &'static str,
    open_logs: &'static str,
    restore_opt: &'static str,
    ready: &'static str,
    done_ok: &'static str,
    done_warn: &'static str,
    cancelled: &'static str,
    restart_hint: &'static str,
    restart_now: &'static str,
    later: &'static str,
    console: &'static str,
    support: &'static str,
    support_hint: &'static str,
    titles: [&'static str; 5],
    descs: [&'static str; 5],
    steps: [&'static str; 13],
}

const EN: Tr = Tr {
    tag: "Repair toolkit for Windows 10 / 11",
    run: "Run",
    stop: "Stop",
    open_logs: "Open logs",
    restore_opt: "Create a restore point first",
    ready: "Ready",
    done_ok: "Finished. Review the console and the log for details.",
    done_warn: "Finished with warnings. Review the console and the log.",
    cancelled: "Stopped by user.",
    restart_hint: "A restart is recommended to finish the repair.",
    restart_now: "Restart now",
    later: "Later",
    console: "Console",
    support: "Support on Ko-fi",
    support_hint: "Free and open source",
    titles: ["Quick scan", "Full repair", "Repair + cleanup", "Windows Update reset", "Network reset"],
    descs: [
        "Checks image health, changes nothing",
        "DISM, then SFC",
        "Adds component cleanup and disk check",
        "Resets update services and caches",
        "DNS, Winsock and IP stack",
    ],
    steps: [
        "Restore point", "DISM check", "DISM scan", "DISM repair", "SFC", "Cleanup", "Disk check",
        "Stop services", "Reset caches", "Start services", "Flush DNS", "Winsock", "IP stack",
    ],
};

const RO: Tr = Tr {
    tag: "Trusă de reparare pentru Windows 10 / 11",
    run: "Pornește",
    stop: "Oprește",
    open_logs: "Deschide log-urile",
    restore_opt: "Creează întâi un punct de restaurare",
    ready: "Pregătit",
    done_ok: "Gata. Verifică consola și log-ul pentru detalii.",
    done_warn: "Terminat cu avertismente. Verifică consola și log-ul.",
    cancelled: "Oprit de utilizator.",
    restart_hint: "Se recomandă repornirea pentru a încheia repararea.",
    restart_now: "Repornește acum",
    later: "Mai târziu",
    console: "Consolă",
    support: "Susține pe Ko-fi",
    support_hint: "Gratuit și open-source",
    titles: ["Scanare rapidă", "Reparare completă", "Reparare + curățare", "Resetare Windows Update", "Resetare rețea"],
    descs: [
        "Verifică imaginea, nu modifică nimic",
        "DISM, apoi SFC",
        "Adaugă curățare și verificare disc",
        "Resetează serviciile și cache-ul de update",
        "DNS, Winsock și stiva IP",
    ],
    steps: [
        "Punct restaurare", "Verificare DISM", "Scanare DISM", "Reparare DISM", "SFC", "Curățare", "Verificare disc",
        "Oprire servicii", "Resetare cache", "Pornire servicii", "Golire DNS", "Winsock", "Stivă IP",
    ],
};

fn tr(l: Lang) -> &'static Tr {
    match l {
        Lang::En => &EN,
        Lang::Ro => &RO,
    }
}

// ---------- Actions and steps ----------
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Quick,
    Full,
    FullPlus,
    WinUpdate,
    Network,
}

const ACTIONS: [Action; 5] = [Action::Quick, Action::Full, Action::FullPlus, Action::WinUpdate, Action::Network];

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Restore = 0,
    DismCheck,
    DismScan,
    DismRepair,
    Sfc,
    Cleanup,
    Chkdsk,
    WuStop,
    WuReset,
    WuStart,
    Dns,
    Winsock,
    IpReset,
}

impl Action {
    fn index(self) -> usize {
        ACTIONS.iter().position(|a| *a == self).unwrap_or(0)
    }
    fn steps(self, restore: bool) -> Vec<Step> {
        let mut v = Vec::new();
        match self {
            Action::Quick => v.extend([Step::DismCheck, Step::DismScan]),
            Action::Full => v.extend([Step::DismRepair, Step::Sfc]),
            Action::FullPlus => v.extend([Step::DismRepair, Step::Sfc, Step::Cleanup, Step::Chkdsk]),
            Action::WinUpdate => v.extend([Step::WuStop, Step::WuReset, Step::WuStart]),
            Action::Network => v.extend([Step::Dns, Step::Winsock, Step::IpReset]),
        }
        if restore && matches!(self, Action::Full | Action::FullPlus) {
            v.insert(0, Step::Restore);
        }
        v
    }
    fn needs_restart(self) -> bool {
        !matches!(self, Action::Quick)
    }
}

// ---------- Shared state ----------
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Info,
    Progress,
    Error,
}

struct Shared {
    log: Vec<(Kind, String)>,
    running: bool,
    finished: bool,
    cancelled: bool,
    warned: bool,
    steps: Vec<Step>,
    idx: usize,
    frac: f32,
    pid: Option<u32>,
    start: Instant,
    log_file: PathBuf,
}

impl Shared {
    fn push(&mut self, kind: Kind, text: String) {
        if kind == Kind::Progress {
            if let Some((Kind::Progress, last)) = self.log.last_mut() {
                *last = text;
                return;
            }
        } else if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.log_file) {
            let s = self.start.elapsed().as_secs();
            let _ = writeln!(f, "[{:02}:{:02}:{:02}] {}", s / 3600, s / 60 % 60, s % 60, text);
        }
        self.log.push((kind, text));
        if self.log.len() > 5000 {
            self.log.drain(..1000);
        }
    }
}

type SharedRef = Arc<Mutex<Shared>>;

fn cmd(prog: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(prog);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

fn parse_percent(s: &str) -> Option<f32> {
    let idx = s.find('%')?;
    let rev: String = s[..idx].chars().rev().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let num: String = rev.chars().rev().collect();
    num.parse::<f32>().ok().map(|p| p.clamp(0.0, 100.0))
}

fn handle_segment(sh: &SharedRef, seg: &str) {
    let seg = seg.trim_end();
    if seg.trim().is_empty() {
        return;
    }
    let mut g = sh.lock().unwrap();
    if let Some(p) = parse_percent(seg) {
        g.frac = p / 100.0;
        g.push(Kind::Progress, seg.to_string());
    } else {
        g.push(Kind::Info, seg.to_string());
    }
}

/// Run a command, streaming its output (handles \r progress updates and UTF-16 output from sfc).
fn run_cmd(sh: &SharedRef, ctx: &egui::Context, prog: &str, args: &[&str]) -> i32 {
    run_cmd_named(sh, ctx, prog, args, None)
}

/// Same as `run_cmd`, but `echo` replaces the command line in the exit-code log entry.
fn run_cmd_named(sh: &SharedRef, ctx: &egui::Context, prog: &str, args: &[&str], echo: Option<&str>) -> i32 {
    let mut child = match cmd(prog).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(c) => c,
        Err(e) => {
            sh.lock().unwrap().push(Kind::Error, format!("Could not start {prog}: {e}"));
            return -1;
        }
    };
    sh.lock().unwrap().pid = Some(child.id());

    let err_handle = child.stderr.take().map(|mut e| {
        let sh2 = sh.clone();
        let ctx2 = ctx.clone();
        thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = e.read_to_end(&mut buf);
            buf.retain(|b| *b != 0);
            for line in String::from_utf8_lossy(&buf).lines() {
                if !line.trim().is_empty() {
                    sh2.lock().unwrap().push(Kind::Error, line.to_string());
                }
            }
            ctx2.request_repaint();
        })
    });

    if let Some(mut out) = child.stdout.take() {
        let mut buf = [0u8; 4096];
        let mut pending = String::new();
        loop {
            let n = match out.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            let clean: Vec<u8> = buf[..n].iter().copied().filter(|b| *b != 0).collect();
            for ch in String::from_utf8_lossy(&clean).chars() {
                if ch == '\r' || ch == '\n' {
                    handle_segment(sh, &pending);
                    pending.clear();
                } else {
                    pending.push(ch);
                }
            }
            ctx.request_repaint();
        }
        handle_segment(sh, &pending);
    }
    let code = child.wait().map(|s| s.code().unwrap_or(-1)).unwrap_or(-1);
    if let Some(h) = err_handle {
        let _ = h.join();
    }
    let mut g = sh.lock().unwrap();
    g.pid = None;
    match echo {
        Some(name) => g.push(Kind::Info, format!("{name} -> exit code {code}")),
        None => g.push(Kind::Info, format!("{prog} {} -> exit code {code}", args.join(" "))),
    }
    code
}

fn windir() -> PathBuf {
    PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()))
}

fn save_sfc_details(sh: &SharedRef, dir: &std::path::Path, stamp: u64) {
    let cbs = windir().join("Logs").join("CBS").join("CBS.log");
    if let Ok(bytes) = fs::read(&cbs) {
        let text = String::from_utf8_lossy(&bytes);
        let out: String = text.lines().filter(|l| l.contains("[SR]")).map(|l| format!("{l}\n")).collect();
        let dest = dir.join(format!("SFC_details_{stamp}.txt"));
        if fs::write(&dest, out).is_ok() {
            sh.lock().unwrap().push(Kind::Info, format!("SFC details saved: {}", dest.display()));
        }
    }
}

/// Returns true when the step counts as a warning.
fn exec_step(step: Step, sh: &SharedRef, ctx: &egui::Context, dir: &std::path::Path, stamp: u64) -> bool {
    match step {
        Step::Restore => {
            let ps = "try { Enable-ComputerRestore -Drive $env:SystemDrive; Checkpoint-Computer -Description 'WinRepairKit' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop; exit 0 } catch { exit 1 }";
            let c = run_cmd_named(sh, ctx, "powershell", &["-NoProfile", "-Command", ps], Some("Restore point"));
            let msg = if c == 0 {
                "Restore point created."
            } else {
                "Restore point skipped or failed (Windows allows one per 24 h)."
            };
            sh.lock().unwrap().push(Kind::Info, msg.into());
            false
        }
        Step::DismCheck => run_cmd(sh, ctx, "dism", &["/Online", "/Cleanup-Image", "/CheckHealth"]) != 0,
        Step::DismScan => run_cmd(sh, ctx, "dism", &["/Online", "/Cleanup-Image", "/ScanHealth"]) != 0,
        Step::DismRepair => run_cmd(sh, ctx, "dism", &["/Online", "/Cleanup-Image", "/RestoreHealth"]) != 0,
        Step::Sfc => {
            let c = run_cmd(sh, ctx, "sfc", &["/scannow"]);
            save_sfc_details(sh, dir, stamp);
            c != 0
        }
        Step::Cleanup => run_cmd(sh, ctx, "dism", &["/Online", "/Cleanup-Image", "/StartComponentCleanup"]) != 0,
        Step::Chkdsk => {
            let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
            run_cmd(sh, ctx, "chkdsk", &[&drive, "/scan"]) != 0
        }
        Step::WuStop => {
            for s in ["wuauserv", "cryptSvc", "bits", "msiserver"] {
                run_cmd(sh, ctx, "net", &["stop", s, "/y"]);
            }
            false
        }
        Step::WuReset => {
            let root = windir();
            let mut warned = false;
            for (src, dst) in [
                (root.join("SoftwareDistribution"), root.join("SoftwareDistribution.old")),
                (root.join("System32").join("catroot2"), root.join("System32").join("catroot2.old")),
            ] {
                let _ = fs::remove_dir_all(&dst);
                match fs::rename(&src, &dst) {
                    Ok(_) => sh.lock().unwrap().push(Kind::Info, format!("Renamed {}", src.display())),
                    Err(e) => {
                        warned = true;
                        sh.lock().unwrap().push(Kind::Error, format!("Could not rename {}: {e}", src.display()));
                    }
                }
            }
            warned
        }
        Step::WuStart => {
            for s in ["msiserver", "bits", "cryptSvc", "wuauserv"] {
                run_cmd(sh, ctx, "net", &["start", s]);
            }
            false
        }
        Step::Dns => run_cmd(sh, ctx, "ipconfig", &["/flushdns"]) != 0,
        Step::Winsock => run_cmd(sh, ctx, "netsh", &["winsock", "reset"]) != 0,
        Step::IpReset => run_cmd(sh, ctx, "netsh", &["int", "ip", "reset"]) != 0,
    }
}

fn worker(sh: SharedRef, ctx: egui::Context, steps: Vec<Step>, dir: PathBuf, stamp: u64) {
    for (i, step) in steps.iter().enumerate() {
        {
            let mut g = sh.lock().unwrap();
            if g.cancelled {
                break;
            }
            g.idx = i;
            g.frac = 0.0;
            g.push(Kind::Info, format!("== {} ==", EN.steps[*step as usize]));
        }
        ctx.request_repaint();
        let warn = exec_step(*step, &sh, &ctx, &dir, stamp);
        let mut g = sh.lock().unwrap();
        if warn && !g.cancelled {
            g.warned = true;
        }
        g.frac = 1.0;
        ctx.request_repaint();
    }
    let mut g = sh.lock().unwrap();
    g.idx = steps.len();
    g.running = false;
    g.finished = true;
    g.push(Kind::Info, "Done".into());
    ctx.request_repaint();
}

// ---------- App ----------
struct App {
    lang: Lang,
    selected: Action,
    restore: bool,
    restart_dismissed: bool,
    shared: SharedRef,
    log_dir: PathBuf,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.extreme_bg_color = PANEL;
        v.faint_bg_color = CARD;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT.linear_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.hyperlink_color = ACCENT2;
        let r = CornerRadius::same(6);
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
            w.corner_radius = r;
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.inactive.bg_fill = CARD;
        v.widgets.inactive.weak_bg_fill = CARD;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.hovered.bg_fill = CARD;
        v.widgets.hovered.weak_bg_fill = BORDER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        v.widgets.active.bg_fill = BORDER;
        v.widgets.active.weak_bg_fill = BORDER;
        cc.egui_ctx.set_visuals(v);
        cc.egui_ctx.global_style_mut(|s| {
            s.spacing.item_spacing = Vec2::new(8.0, 8.0);
            s.spacing.button_padding = Vec2::new(14.0, 7.0);
        });

        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let base = std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Desktop")).unwrap_or_else(std::env::temp_dir);
        let log_dir = base.join("WinRepairKit_Logs");
        let _ = fs::create_dir_all(&log_dir);
        let shared = Arc::new(Mutex::new(Shared {
            log: Vec::new(),
            running: false,
            finished: false,
            cancelled: false,
            warned: false,
            steps: Vec::new(),
            idx: 0,
            frac: 0.0,
            pid: None,
            start: Instant::now(),
            log_file: log_dir.join(format!("WinRepairKit_{stamp}.txt")),
        }));
        App { lang: detect_lang(), selected: Action::Full, restore: true, restart_dismissed: false, shared, log_dir }
    }

    fn start(&mut self, ctx: &egui::Context) {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let steps = self.selected.steps(self.restore);
        {
            let mut g = self.shared.lock().unwrap();
            g.log.clear();
            g.running = true;
            g.finished = false;
            g.cancelled = false;
            g.warned = false;
            g.idx = 0;
            g.frac = 0.0;
            g.steps = steps.clone();
            g.start = Instant::now();
            g.log_file = self.log_dir.join(format!("WinRepairKit_{stamp}.txt"));
            let title = EN.titles[self.selected.index()];
            g.push(Kind::Info, format!("WinRepairKit v2.0 - {title}"));
        }
        self.restart_dismissed = false;
        let (sh, c, dir) = (self.shared.clone(), ctx.clone(), self.log_dir.clone());
        thread::spawn(move || worker(sh, c, steps, dir, stamp));
    }

    /// Clear the previous run's progress, banner and console when another action is picked.
    fn reset_view(&mut self) {
        let mut g = self.shared.lock().unwrap();
        g.log.clear();
        g.finished = false;
        g.cancelled = false;
        g.warned = false;
        g.steps.clear();
        g.idx = 0;
        g.frac = 0.0;
        self.restart_dismissed = false;
    }

    fn stop(&mut self) {
        let mut g = self.shared.lock().unwrap();
        g.cancelled = true;
        g.push(Kind::Info, "Stopping...".into());
        if let Some(pid) = g.pid {
            #[cfg(windows)]
            {
                let _ = cmd("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).output();
            }
            #[cfg(not(windows))]
            {
                let _ = pid;
            }
        }
    }
}

/// Open a link in the default browser (eframe's own open_url needs a feature we don't enable).
fn open_url(url: &str) {
    #[cfg(windows)]
    {
        let _ = Command::new("explorer").arg(url).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

fn accent_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(ON_ACCENT).strong())
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .min_size(Vec2::new(120.0, 34.0)),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
}

fn outline_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).color(TEXT)).min_size(Vec2::new(90.0, 34.0)))
        .on_hover_cursor(CursorIcon::PointingHand)
}

fn nav_item(ui: &mut egui::Ui, title: &str, desc: &str, selected: bool, enabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::click());
    let hovered = resp.hovered() && enabled;
    let fill = if selected { CARD } else if hovered { CARD.linear_multiply(0.6) } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    if selected {
        let bar = egui::Rect::from_min_size(rect.min + Vec2::new(0.0, 8.0), Vec2::new(3.0, rect.height() - 16.0));
        ui.painter().rect_filled(bar, CornerRadius::same(2), ACCENT);
    }
    let tcol = if selected { ACCENT } else { TEXT };
    ui.painter().text(rect.min + Vec2::new(16.0, 11.0), Align2::LEFT_TOP, title, FontId::proportional(14.0), tcol);
    ui.painter().text(rect.min + Vec2::new(16.0, 31.0), Align2::LEFT_TOP, desc, FontId::proportional(11.5), MUTED);
    if enabled {
        resp.clone().on_hover_cursor(CursorIcon::PointingHand);
    }
    resp.clicked() && enabled
}

fn chip(ui: &mut egui::Ui, text: &str, state: u8) {
    // state: 0 pending, 1 active, 2 done
    let (fill, stroke, col) = match state {
        2 => (ACCENT, Stroke::NONE, ON_ACCENT),
        1 => (Color32::TRANSPARENT, Stroke::new(1.0, ACCENT2), ACCENT2),
        _ => (Color32::TRANSPARENT, Stroke::new(1.0, BORDER), MUTED),
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).color(col));
        });
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        let t = tr(self.lang);
        let mut want_start = false;
        let mut want_stop = false;
        let mut want_restart = false;
        let (running, finished) = {
            let g = self.shared.lock().unwrap();
            (g.running, g.finished)
        };

        egui::Panel::left("nav")
            .exact_size(250.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(PANEL).inner_margin(Margin::same(14)).stroke(Stroke::new(1.0, BORDER)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(RichText::new("WinRepair").size(21.0).strong());
                    ui.label(RichText::new("Kit").size(21.0).strong().color(ACCENT));
                });
                ui.label(RichText::new(t.tag).size(11.5).color(MUTED));
                ui.add_space(12.0);
                for a in ACTIONS {
                    let i = a.index();
                    if nav_item(ui, t.titles[i], t.descs[i], self.selected == a, !running) && self.selected != a {
                        self.selected = a;
                        self.reset_view();
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.lang, Lang::En, "EN");
                        ui.selectable_value(&mut self.lang, Lang::Ro, "RO");
                        ui.label(RichText::new("v2.0").size(11.0).color(MUTED));
                    });
                    ui.add_space(6.0);
                    let kofi = ui.add_sized(
                        [ui.available_width(), 32.0],
                        egui::Button::new(RichText::new(t.support).color(KOFI).strong())
                            .stroke(Stroke::new(1.0, KOFI.linear_multiply(0.6)))
                            .fill(Color32::TRANSPARENT),
                    );
                    if kofi.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        open_url(KOFI_URL);
                    }
                    ui.label(RichText::new(t.support_hint).size(11.5).color(MUTED));
                });
            });

        egui::Panel::bottom("actions")
            .frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(20, 14)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if running {
                        if outline_button(ui, t.stop).clicked() {
                            want_stop = true;
                        }
                    } else if accent_button(ui, t.run).clicked() {
                        want_start = true;
                    }
                    if matches!(self.selected, Action::Full | Action::FullPlus) {
                        ui.add_enabled(!running, egui::Checkbox::new(&mut self.restore, RichText::new(t.restore_opt).color(MUTED)));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if outline_button(ui, t.open_logs).clicked() {
                            #[cfg(windows)]
                            {
                                let _ = Command::new("explorer").arg(&self.log_dir).spawn();
                            }
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(20, 18)))
            .show(ui, |ui| {
                let i = self.selected.index();
                ui.label(RichText::new(t.titles[i]).size(22.0).strong());
                ui.label(RichText::new(t.descs[i]).color(MUTED));
                ui.add_space(4.0);

                let g = self.shared.lock().unwrap();
                let steps = if g.steps.is_empty() || (!running && !finished) { self.selected.steps(self.restore) } else { g.steps.clone() };
                let active = running || finished;
                ui.horizontal_wrapped(|ui| {
                    for (n, s) in steps.iter().enumerate() {
                        let st = if !active { 0 } else if n < g.idx { 2 } else if n == g.idx && running { 1 } else { 0 };
                        chip(ui, t.steps[*s as usize], st);
                    }
                });

                // overall progress
                let total = steps.len().max(1) as f32;
                let overall = if finished { 1.0 } else if running { ((g.idx as f32) + g.frac) / total } else { 0.0 };
                let label = if running && g.idx < steps.len() {
                    t.steps[steps[g.idx] as usize]
                } else if finished && g.cancelled {
                    t.cancelled
                } else if finished {
                    if g.warned { t.done_warn } else { t.done_ok }
                } else {
                    t.ready
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).color(if finished && g.warned { WARN } else { MUTED }).size(12.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{:.0}%", overall * 100.0)).color(TEXT).strong());
                    });
                });
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 10.0), Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(5), CARD);
                if overall > 0.0 {
                    let mut fill = rect;
                    fill.set_width(rect.width() * overall.clamp(0.0, 1.0));
                    ui.painter().rect_filled(fill, CornerRadius::same(5), ACCENT);
                }

                if finished && !g.cancelled && self.selected.needs_restart() && !self.restart_dismissed {
                    egui::Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, if g.warned { WARN } else { ACCENT }))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(t.restart_hint);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if outline_button(ui, t.later).clicked() {
                                        self.restart_dismissed = true;
                                    }
                                    if accent_button(ui, t.restart_now).clicked() {
                                        want_restart = true;
                                    }
                                });
                            });
                        });
                }

                ui.add_space(2.0);
                ui.label(RichText::new(t.console).size(12.0).color(MUTED));
                egui::Frame::new()
                    .fill(PANEL)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            for (kind, line) in g.log.iter() {
                                let col = match kind {
                                    Kind::Info => if line.starts_with("==") { ACCENT } else { MUTED },
                                    Kind::Progress => ACCENT2,
                                    Kind::Error => WARN,
                                };
                                ui.label(RichText::new(line).monospace().size(12.0).color(col));
                            }
                        });
                    });
            });

        if want_start {
            self.start(ctx);
        }
        if want_stop {
            self.stop();
        }
        if want_restart {
            let _ = cmd("shutdown").args(["/r", "/t", "10"]).spawn();
            self.restart_dismissed = true;
        }
    }
}

#[cfg(windows)]
fn ensure_admin() -> bool {
    let ok = cmd("net").arg("session").output().map(|o| o.status.success()).unwrap_or(false);
    if ok {
        return true;
    }
    if let Ok(exe) = std::env::current_exe() {
        let exe = exe.display().to_string().replace('\'', "''");
        let _ = cmd("powershell").args(["-NoProfile", "-Command", &format!("Start-Process -FilePath '{exe}' -Verb RunAs")]).status();
    }
    false
}
#[cfg(not(windows))]
fn ensure_admin() -> bool {
    true
}

fn main() -> eframe::Result {
    if !ensure_admin() {
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([980.0, 640.0])
            .with_min_inner_size([760.0, 520.0])
            .with_title("WinRepairKit")
            .with_icon(egui::IconData {
                rgba: include_bytes!("../assets/icon_128.rgba").to_vec(),
                width: 128,
                height: 128,
            }),
        ..Default::default()
    };
    eframe::run_native("WinRepairKit", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_parsing() {
        assert_eq!(parse_percent("[=====          20.0%          ]"), Some(20.0));
        assert_eq!(parse_percent("Verification 45% complete."), Some(45.0));
        assert_eq!(parse_percent("no progress here"), None);
    }

    #[test]
    fn steps_have_restore_only_for_repairs() {
        assert_eq!(Action::Quick.steps(true).len(), 2);
        assert!(Action::Full.steps(true).first() == Some(&Step::Restore));
        assert!(Action::Full.steps(false).first() != Some(&Step::Restore));
    }
}
