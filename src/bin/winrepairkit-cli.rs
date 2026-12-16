//! WinRepairKit v2.0 - Windows 10/11 repair tool (std only, no dependencies).

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq)]
enum Lang {
    En,
    Ro,
}

struct Tr {
    m1: &'static str,
    m2: &'static str,
    m3: &'static str,
    m4: &'static str,
    m5: &'static str,
    m0: &'static str,
    need_admin: &'static str,
    rp: &'static str,
    dism: &'static str,
    dism_note: &'static str,
    dism_fail: &'static str,
    sfc: &'static str,
    clean: &'static str,
    chk: &'static str,
    wu: &'static str,
    net: &'static str,
    quick: &'static str,
    ok: &'static str,
    warn: &'static str,
    log: &'static str,
    reboot: &'static str,
    press_enter: &'static str,
}

const EN: Tr = Tr {
    m1: "Quick scan, no changes",
    m2: "Full repair: DISM then SFC",
    m3: "Full repair plus cleanup and disk check",
    m4: "Reset Windows Update components",
    m5: "Reset network, DNS and Winsock",
    m0: "Exit",
    need_admin: "Administrator rights are required. Restarting as Administrator...",
    rp: "Creating a restore point...",
    dism: "DISM: repairing the Windows image",
    dism_note: "This can take 5-25 minutes. It is normal if it looks stuck.",
    dism_fail: "DISM reported an error. Check your internet connection or use an install ISO as source.",
    sfc: "SFC: repairing system files",
    clean: "Cleaning up the component store...",
    chk: "Scanning disk, read only...",
    wu: "Resetting Windows Update components...",
    net: "Resetting the network stack...",
    quick: "Checking image health, no changes are made...",
    ok: "Finished. Review the log for details.",
    warn: "Finished with warnings. Review the log.",
    log: "Log",
    reboot: "Restart the computer now? [y/N] ",
    press_enter: "Press Enter to continue...",
};

const RO: Tr = Tr {
    m1: "Scanare rapida, fara modificari",
    m2: "Reparare completa: DISM apoi SFC",
    m3: "Reparare completa plus curatare si verificare disc",
    m4: "Resetare componente Windows Update",
    m5: "Resetare retea, DNS si Winsock",
    m0: "Iesire",
    need_admin: "Sunt necesare drepturi de Administrator. Repornesc ca Administrator...",
    rp: "Se creeaza un punct de restaurare...",
    dism: "DISM: se repara imaginea Windows",
    dism_note: "Poate dura 5-25 minute. E normal sa para ca sta.",
    dism_fail: "DISM a raportat o eroare. Verifica internetul sau foloseste un ISO de instalare ca sursa.",
    sfc: "SFC: se repara fisierele de sistem",
    clean: "Se curata component store...",
    chk: "Se scaneaza discul, doar citire...",
    wu: "Se reseteaza componentele Windows Update...",
    net: "Se reseteaza stiva de retea...",
    quick: "Se verifica starea imaginii, fara modificari...",
    ok: "Gata. Verifica log-ul pentru detalii.",
    warn: "Terminat cu avertismente. Verifica log-ul.",
    log: "Log",
    reboot: "Repornesti calculatorul acum? [d/N] ",
    press_enter: "Apasa Enter pentru a continua...",
};

fn tr(l: Lang) -> &'static Tr {
    match l {
        Lang::En => &EN,
        Lang::Ro => &RO,
    }
}

#[cfg(windows)]
fn detect_lang() -> Lang {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // Primary language id 0x18 = Romanian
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

struct Ctx {
    lang: Lang,
    start: Instant,
    log_path: PathBuf,
    log_dir: PathBuf,
    stamp: u64,
    warned: bool,
}

impl Ctx {
    fn new(lang: Lang) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let base = std::env::var_os("USERPROFILE")
            .map(|p| PathBuf::from(p).join("Desktop"))
            .unwrap_or_else(std::env::temp_dir);
        let log_dir = base.join("WinRepairKit_Logs");
        let _ = fs::create_dir_all(&log_dir);
        let log_path = log_dir.join(format!("WinRepairKit_{stamp}.txt"));
        Ctx { lang, start: Instant::now(), log_path, log_dir, stamp, warned: false }
    }

    fn t(&self) -> &'static Tr {
        tr(self.lang)
    }

    fn log(&self, msg: &str) {
        let secs = self.start.elapsed().as_secs();
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.log_path) {
            let _ = writeln!(f, "[{:02}:{:02}:{:02}] {}", secs / 3600, secs / 60 % 60, secs % 60, msg);
        }
    }

    /// Run a program with inherited console output so DISM/SFC progress stays visible.
    fn run(&mut self, prog: &str, args: &[&str]) -> i32 {
        let code = Command::new(prog)
            .args(args)
            .status()
            .map(|s| s.code().unwrap_or(-1))
            .unwrap_or(-1);
        self.log(&format!("{} {} -> exit code {}", prog, args.join(" "), code));
        code
    }

    fn run_quiet(&mut self, prog: &str, args: &[&str]) -> i32 {
        let code = Command::new(prog)
            .args(args)
            .output()
            .map(|o| o.status.code().unwrap_or(-1))
            .unwrap_or(-1);
        self.log(&format!("{} {} -> exit code {}", prog, args.join(" "), code));
        code
    }

    fn restore_point(&mut self) {
        println!("\n{}", self.t().rp);
        let ps = "try { Enable-ComputerRestore -Drive $env:SystemDrive; \
                  Checkpoint-Computer -Description 'WinRepairKit' -RestorePointType MODIFY_SETTINGS \
                  -ErrorAction Stop; exit 0 } catch { exit 1 }";
        let code = self.run_quiet("powershell", &["-NoProfile", "-Command", ps]);
        self.log(if code == 0 { "Restore point created" } else { "Restore point skipped or failed" });
    }

    fn dism_repair(&mut self) {
        println!("\n{}\n{}\n", self.t().dism, self.t().dism_note);
        let code = self.run("dism", &["/Online", "/Cleanup-Image", "/RestoreHealth"]);
        if code != 0 {
            self.warned = true;
            println!("\n{}", self.t().dism_fail);
        }
    }

    fn sfc(&mut self) {
        println!("\n{}\n", self.t().sfc);
        let code = self.run("sfc", &["/scannow"]);
        if code != 0 {
            self.warned = true;
        }
        self.save_sfc_details();
    }

    /// Keep only the "[SR]" lines of CBS.log, which hold the SFC findings.
    fn save_sfc_details(&self) {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let cbs = PathBuf::from(root).join("Logs").join("CBS").join("CBS.log");
        if let Ok(bytes) = fs::read(&cbs) {
            let text = String::from_utf8_lossy(&bytes);
            let out: String = text.lines().filter(|l| l.contains("[SR]")).map(|l| format!("{l}\n")).collect();
            let dest = self.log_dir.join(format!("SFC_details_{}.txt", self.stamp));
            if fs::write(&dest, out).is_ok() {
                self.log(&format!("SFC details saved to {}", dest.display()));
            }
        }
    }

    fn quick_scan(&mut self) {
        println!("\n{}\n", self.t().quick);
        self.run("dism", &["/Online", "/Cleanup-Image", "/CheckHealth"]);
        let code = self.run("dism", &["/Online", "/Cleanup-Image", "/ScanHealth"]);
        if code != 0 {
            self.warned = true;
        }
    }

    fn full(&mut self, plus: bool) {
        self.restore_point();
        self.dism_repair();
        self.sfc();
        if plus {
            println!("\n{}\n", self.t().clean);
            self.run("dism", &["/Online", "/Cleanup-Image", "/StartComponentCleanup"]);
            println!("\n{}\n", self.t().chk);
            let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
            self.run("chkdsk", &[&drive, "/scan"]);
        }
    }

    fn reset_windows_update(&mut self) {
        println!("\n{}\n", self.t().wu);
        let services = ["wuauserv", "cryptSvc", "bits", "msiserver"];
        for s in services {
            self.run_quiet("net", &["stop", s, "/y"]);
        }
        let root = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()));
        let targets = [
            (root.join("SoftwareDistribution"), root.join("SoftwareDistribution.old")),
            (root.join("System32").join("catroot2"), root.join("System32").join("catroot2.old")),
        ];
        for (src, dst) in targets {
            let _ = fs::remove_dir_all(&dst);
            match fs::rename(&src, &dst) {
                Ok(_) => self.log(&format!("Renamed {}", src.display())),
                Err(e) => {
                    self.warned = true;
                    self.log(&format!("Could not rename {}: {e}", src.display()));
                }
            }
        }
        for s in services.iter().rev() {
            self.run_quiet("net", &["start", s]);
        }
    }

    fn reset_network(&mut self) {
        println!("\n{}\n", self.t().net);
        self.run("ipconfig", &["/flushdns"]);
        self.run("netsh", &["winsock", "reset"]);
        self.run("netsh", &["int", "ip", "reset"]);
    }

    fn finish(&self, interactive: bool) {
        let t = self.t();
        println!("\n============================================================");
        println!("  {}", if self.warned { t.warn } else { t.ok });
        println!("============================================================");
        println!("  {}: {}\n", t.log, self.log_path.display());
        if interactive && ask(t.reboot, self.lang) {
            let _ = Command::new("shutdown").args(["/r", "/t", "10"]).status();
        }
    }
}

fn read_line() -> String {
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().to_string()
}

fn ask(prompt: &str, lang: Lang) -> bool {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let a = read_line().to_lowercase();
    match lang {
        Lang::En => a == "y" || a == "yes",
        Lang::Ro => a == "d" || a == "da" || a == "y",
    }
}

fn is_admin() -> bool {
    Command::new("net")
        .arg("session")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn relaunch_as_admin(args: &[String]) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let exe = exe.display().to_string().replace('\'', "''");
    let arg_list = if args.is_empty() {
        String::new()
    } else {
        let joined: Vec<String> = args.iter().map(|a| format!("'{}'", a.replace('\'', "''"))).collect();
        format!(" -ArgumentList {}", joined.join(","))
    };
    let cmd = format!("Start-Process -FilePath '{exe}'{arg_list} -Verb RunAs");
    Command::new("powershell")
        .args(["-NoProfile", "-Command", &cmd])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    let _ = io::stdout().flush();
}

fn run_action(ctx: &mut Ctx, action: &str) -> bool {
    match action {
        "1" | "--quick" => ctx.quick_scan(),
        "2" | "--full" => ctx.full(false),
        "3" | "--full-plus" => ctx.full(true),
        "4" | "--wu" => ctx.reset_windows_update(),
        "5" | "--net" => ctx.reset_network(),
        _ => return false,
    }
    true
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    // --lang en|ro
    let mut lang = detect_lang();
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        if let Some(v) = args.get(i + 1) {
            lang = if v.eq_ignore_ascii_case("ro") { Lang::Ro } else { Lang::En };
        }
        args.drain(i..(i + 2).min(args.len()));
    }

    if !is_admin() {
        println!("{}", tr(lang).need_admin);
        let mut passthrough = args.clone();
        passthrough.extend(["--lang".into(), if lang == Lang::Ro { "ro".into() } else { "en".into() }]);
        relaunch_as_admin(&passthrough);
        return;
    }

    let mut ctx = Ctx::new(lang);
    ctx.log("WinRepairKit v2.0 started");

    // Unattended mode: winrepairkit.exe --full
    if let Some(a) = args.first() {
        if run_action(&mut ctx, a) {
            ctx.finish(false);
            return;
        }
    }

    loop {
        clear_screen();
        let t = ctx.t();
        println!("============================================================");
        println!("  WinRepairKit v2.0  -  Windows 10 / 11");
        println!("============================================================\n");
        println!("  [1] {}\n  [2] {}\n  [3] {}\n  [4] {}\n  [5] {}", t.m1, t.m2, t.m3, t.m4, t.m5);
        println!("  [L] Language / Limba\n  [0] {}\n", t.m0);
        println!("  {}: {}\n", t.log, ctx.log_path.display());
        print!("  > ");
        let _ = io::stdout().flush();
        let choice = read_line();

        match choice.to_lowercase().as_str() {
            "0" => return,
            "l" => ctx.lang = if ctx.lang == Lang::En { Lang::Ro } else { Lang::En },
            c => {
                if run_action(&mut ctx, c) {
                    ctx.finish(true);
                    ctx.warned = false;
                    print!("{}", ctx.t().press_enter);
                    let _ = io::stdout().flush();
                    read_line();
                }
            }
        }
    }
}
