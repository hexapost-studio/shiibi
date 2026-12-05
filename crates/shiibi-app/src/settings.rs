//! Réglages de l'utilisateur, liste des personnages installés, lancement à l'ouverture de session.
//!
//! Tout tient dans un petit fichier texte, dans le dossier de réglages du système :
//! - macOS : ~/Library/Application Support/shiibi/
//! - Windows : %APPDATA%\shiibi\
//! - Linux : $XDG_CONFIG_HOME/shiibi/ (ou ~/.config/shiibi/)
//!
//! On peut y déposer ses propres personnages dans `skins/` : ils apparaissent dans le menu.

use std::path::{Path, PathBuf};

/// Identifiant d'application (lancement automatique).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const APP_ID: &str = "studio.hexapost.shiibi";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// Dossier du personnage choisi (nom du dossier dans `skins/`).
    pub skin: Option<String>,
}

/// Un personnage trouvé sur le disque.
#[derive(Clone, Debug)]
pub struct SkinEntry {
    pub id: String,
    pub name: String,
    pub dir: PathBuf,
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)
}

/// Dossier des réglages (créé à la première sauvegarde).
pub fn config_dir() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library/Application Support/shiibi"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("shiibi"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| home().map(|h| h.join(".config")))
            .map(|c| c.join("shiibi"))
    }
}

/// Dossier où l'utilisateur dépose ses propres personnages.
pub fn user_skins_dir() -> Option<PathBuf> {
    config_dir().map(|d| d.join("skins"))
}

impl Settings {
    pub fn load() -> Self {
        let Some(p) = config_dir().map(|d| d.join("settings.toml")) else {
            return Self::default();
        };
        let Ok(text) = std::fs::read_to_string(p) else {
            return Self::default();
        };
        let mut s = Self::default();
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim().trim_matches('"').to_string();
                if k.trim() == "skin" && !v.is_empty() {
                    s.skin = Some(v);
                }
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(dir) = config_dir() else { return };
        let _ = std::fs::create_dir_all(&dir);
        let mut text = String::from("# Réglages de shiibi (modifiés depuis le menu de l'icône)\n");
        if let Some(s) = &self.skin {
            text += &format!("skin = \"{}\"\n", s.replace('"', ""));
        }
        if let Err(e) = std::fs::write(dir.join("settings.toml"), text) {
            eprintln!("shiibi : réglages non enregistrés : {e}");
        }
    }
}

/// Dossiers qui contiennent les personnages livrés avec l'application.
fn bundled_roots() -> Vec<PathBuf> {
    let mut roots = vec![PathBuf::from("skins")];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.push(dir.join("skins")); // Windows, Linux : à côté de l'exécutable
            roots.push(dir.join("../Resources/skins")); // paquet .app
            roots.push(dir.join("../share/shiibi/skins")); // installation Linux (AppImage, /usr)
            roots.push(dir.join("../../skins")); // target/release dans le dépôt
        }
    }
    #[cfg(debug_assertions)]
    roots.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skins")); // cargo run, cargo test
    roots
}

fn skin_name(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("template.toml")).ok()?;
    let mut in_meta = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_meta = l == "[meta]";
        } else if in_meta {
            if let Some((k, v)) = l.split_once('=') {
                if k.trim() == "name" {
                    return Some(v.trim().trim_matches('"').to_string());
                }
            }
        }
    }
    None
}

/// Tous les personnages installés : ceux de l'application, puis ceux de l'utilisateur
/// (qui remplacent un personnage livré du même nom de dossier). Mochi (`default`) en premier.
pub fn list_skins() -> Vec<SkinEntry> {
    let mut out: Vec<SkinEntry> = Vec::new();
    let mut roots: Vec<PathBuf> = bundled_roots().into_iter().filter(|r| r.is_dir()).take(1).collect();
    if let Some(d) = user_skins_dir() {
        crate::install::unpack_zips(&d); // personnages déposés en .zip (atelier en ligne)
        roots.push(d);
    }
    for root in roots {
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.join("template.toml").is_file()).collect();
        dirs.sort();
        for dir in dirs {
            let id = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let name = skin_name(&dir).unwrap_or_else(|| id.clone());
            let e = SkinEntry { id: id.clone(), name, dir };
            match out.iter_mut().find(|s| s.id == id) {
                Some(s) => *s = e,
                None => out.push(e),
            }
        }
    }
    out.sort_by_key(|s| (s.id != "default", s.name.to_lowercase()));
    out
}

/// Relance shiibi (après un changement de personnage) puis quitte ce processus.
pub fn relaunch() -> ! {
    if let Ok(exe) = std::env::current_exe() {
        let args: Vec<String> = std::env::args().skip(1).filter(|a| a == "--stats").collect();
        if let Err(e) = std::process::Command::new(exe).args(args).spawn() {
            eprintln!("shiibi : relance impossible : {e}");
        }
    }
    std::process::exit(0);
}

/// Atelier en ligne pour créer un personnage (page du dépôt public).
pub const ATELIER_URL: &str = "https://hexapost-studio.github.io/shiibi/atelier.html";

/// Page de dons.
pub const SUPPORT_URL: &str = "https://ko-fi.com/hexapost";

/// Ouvre une adresse web dans le navigateur par défaut.
pub fn open_url(url: &str) {
    let r = if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else if cfg!(windows) {
        std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    if let Err(e) = r {
        eprintln!("shiibi : impossible d'ouvrir {url} : {e}");
    }
}

/// Ouvre un dossier dans le gestionnaire de fichiers du système.
pub fn open_folder(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let cmd = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(cmd).arg(dir).spawn();
}

// ------------------------------------------------------------- lancement automatique

/// `reg.exe` sans fenêtre de console qui clignote (Windows).
#[cfg(windows)]
fn reg(args: &[&str]) -> std::io::Result<std::process::Output> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("reg").args(args).creation_flags(CREATE_NO_WINDOW).output()
}

#[cfg(target_os = "macos")]
fn login_file() -> Option<PathBuf> {
    home().map(|h| h.join(format!("Library/LaunchAgents/{APP_ID}.plist")))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn login_file() -> Option<PathBuf> {
    config_dir().and_then(|d| d.parent().map(|p| p.join("autostart/shiibi.desktop")))
}

/// shiibi démarre-t-il à l'ouverture de session ?
pub fn launch_at_login() -> bool {
    #[cfg(windows)]
    {
        reg(&["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "shiibi"])
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        let Some(f) = login_file() else { return false };
        let Ok(text) = std::fs::read_to_string(f) else { return false };
        // désactivé sans supprimer le fichier : macOS « Disabled », Linux « Hidden »
        !(text.contains("<key>Disabled</key><true/>") || text.contains("Hidden=true"))
    }
}

/// Active ou coupe le lancement à l'ouverture de session.
pub fn set_launch_at_login(on: bool) {
    let Ok(exe) = std::env::current_exe() else { return };
    let exe = exe.canonicalize().unwrap_or(exe);
    #[cfg(windows)]
    {
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let quoted = format!("\"{}\"", exe.display());
        let args: Vec<&str> =
            if on { vec!["add", key, "/v", "shiibi", "/t", "REG_SZ", "/d", &quoted, "/f"] } else { vec!["delete", key, "/v", "shiibi", "/f"] };
        let _ = reg(&args);
    }
    #[cfg(target_os = "macos")]
    {
        let Some(f) = login_file() else { return };
        let esc = exe.display().to_string().replace('&', "&amp;").replace('<', "&lt;");
        let disabled = if on { "" } else { "<key>Disabled</key><true/>" };
        let plist = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\"><dict>\
             <key>Label</key><string>{APP_ID}</string>\
             <key>ProgramArguments</key><array><string>{esc}</string></array>\
             <key>RunAtLoad</key><true/>{disabled}\
             </dict></plist>\n"
        );
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(f, plist);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let Some(f) = login_file() else { return };
        // dans une AppImage, l'exécutable réel est temporaire : on lance l'AppImage elle-même
        let target = std::env::var_os("APPIMAGE").map(PathBuf::from).unwrap_or(exe);
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=shiibi\nExec=\"{}\"\nX-GNOME-Autostart-enabled={}\nHidden={}\n",
            target.display(),
            on,
            !on
        );
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(f, entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liste_les_personnages_du_depot() {
        let skins = list_skins();
        let ids: Vec<&str> = skins.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids.first(), Some(&"default"), "{ids:?}");
        assert!(ids.contains(&"kaze") && ids.contains(&"pip"), "{ids:?}");
        assert_eq!(skins.iter().find(|s| s.id == "kaze").unwrap().name, "Kaze");
    }
}
