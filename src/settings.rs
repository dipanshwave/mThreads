use crate::machines::Machine;
use crate::model::EntityType;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A user-defined transform that runs a local program (like Maltego "local transforms").
/// Placeholders in `args`: {value}, {type}, {props} (JSON).
/// The program prints one result per line: `Type|Value|Link label` or a JSON object
/// `{"type":"..","value":"..","label":"..","props":{..}}`.
#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
#[serde(default)]
pub struct LocalTransform {
    pub name: String,
    pub category: String,
    pub command: String,
    pub args: String,
    /// Comma-separated entity type ids, or `*` for any.
    pub inputs: String,
    pub timeout_secs: u64,
}

/// The app's colour theme.
#[derive(Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq, Debug)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    /// Black and green terminal look with monospace text.
    Hacker,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Dark, Theme::Light, Theme::Hacker];

    pub fn name(self) -> &'static str {
        match self {
            Theme::Dark => "Dark",
            Theme::Light => "Light",
            Theme::Hacker => "Hacker",
        }
    }

    pub fn is_dark(self) -> bool {
        self != Theme::Light
    }
}

/// How entities are drawn on the graph.
#[derive(Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq, Debug)]
pub enum NodeStyle {
    /// A pictogram per entity type, label underneath.
    #[default]
    Icons,
    /// Coloured circles with the type's short glyph.
    Circles,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Settings {
    pub doh_url: String,
    pub result_limit: usize,
    pub timeout_secs: u64,
    pub max_concurrent: usize,
    pub user_agent: String,
    pub ipinfo_token: String,
    pub virustotal_key: String,
    pub shodan_key: String,
    pub github_token: String,
    pub common_subdomains: String,
    pub local_transforms: Vec<LocalTransform>,
    pub custom_types: Vec<EntityType>,
    pub custom_machines: Vec<Machine>,
    pub theme: Theme,
    pub node_style: NodeStyle,
    /// Old on/off switch from before `theme` existed; read only to migrate old settings files.
    #[serde(skip_serializing)]
    pub dark_mode: bool,
    pub auto_layout: bool,
    pub lock_layout: bool,
    /// Set for the README demo, which runs on defaults: never write over the real file.
    #[serde(skip)]
    pub read_only: bool,
}

const COMMON: &str = "www, mail, webmail, smtp, pop, imap, ftp, vpn, remote, portal, api, dev, staging, test, beta, admin, blog, shop, store, cdn, static, assets, img, m, mobile, app, apps, login, sso, auth, git, gitlab, jenkins, jira, confluence, wiki, docs, support, help, status, ns1, ns2, mx, mx1, owa, autodiscover, exchange, intranet, extranet, cloud, db, sql, backup, files, download, media, news, forum, crm, erp, hr, pay, billing, secure, gateway, proxy, monitor, grafana, kibana";

impl Default for Settings {
    fn default() -> Self {
        Settings {
            doh_url: "https://dns.google/resolve".into(),
            result_limit: 50,
            timeout_secs: 25,
            max_concurrent: 8,
            user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) mThreads-OSINT/0.1".into(),
            ipinfo_token: String::new(),
            virustotal_key: String::new(),
            shodan_key: String::new(),
            github_token: String::new(),
            common_subdomains: COMMON.into(),
            local_transforms: vec![],
            custom_types: vec![],
            custom_machines: vec![],
            theme: Theme::Dark,
            node_style: NodeStyle::Icons,
            dark_mode: true,
            auto_layout: false,
            lock_layout: false,
            read_only: false,
        }
    }
}

impl Settings {
    /// Windows: %APPDATA%\MThreads. Linux/macOS: $XDG_CONFIG_HOME/mthreads or ~/.config/mthreads.
    pub fn dir() -> PathBuf {
        if cfg!(windows) {
            let base = std::env::var("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("."));
            base.join("MThreads")
        } else {
            let base = std::env::var("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
                .unwrap_or_else(|_| PathBuf::from("."));
            base.join("mthreads")
        }
    }

    pub fn load() -> Self {
        let (s, warning) = Self::load_checked();
        if let Some(w) = warning {
            eprintln!("{w}");
        }
        s
    }

    /// Load the settings. If the file exists but can't be read, keep a copy of it
    /// (so a later save can't wipe the API keys and local transforms in it), use the
    /// defaults, and return a warning for the user.
    pub fn load_checked() -> (Self, Option<String>) {
        let path = Self::dir().join("settings.json");
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Self::default(), None),
            Err(e) => {
                // can't read it, so can't copy it either: don't write over it this session
                let s = Self {
                    read_only: true,
                    ..Self::default()
                };
                return (
                    s,
                    Some(format!(
                        "Could not read {}: {}. Using default settings, and not saving changes this session.",
                        path.display(),
                        e
                    )),
                );
            }
        };
        let mut s = match serde_json::from_str::<Settings>(&text) {
            Ok(s) => s,
            Err(e) => {
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let backup = path.with_file_name(format!("settings.json.broken-{stamp}"));
                let mut s = Self::default();
                let kept = match std::fs::copy(&path, &backup) {
                    Ok(_) => format!("A copy was kept as {}.", backup.display()),
                    Err(_) => {
                        s.read_only = true;
                        "It could not be copied, so changes won't be saved this session."
                            .to_string()
                    }
                };
                return (
                    s,
                    Some(format!(
                        "Settings file {} is damaged ({}). Using default settings. {}",
                        path.display(),
                        e,
                        kept
                    )),
                );
            }
        };
        // settings saved before themes existed only have `dark_mode`
        if !text.contains("\"theme\"") && !s.dark_mode {
            s.theme = Theme::Light;
        }
        (s, None)
    }

    /// Write the settings atomically (temp file + rename), readable only by the user on
    /// Linux/macOS since the file holds API keys.
    pub fn save(&self) -> Result<(), String> {
        if self.read_only {
            return Ok(());
        }
        let d = Self::dir();
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = d.join(format!("settings.json.tmp-{}", std::process::id()));
        {
            use std::io::Write;
            let mut o = std::fs::OpenOptions::new();
            o.write(true).create(true).truncate(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                o.mode(0o600);
            }
            let mut f = o.open(&tmp).map_err(|e| e.to_string())?;
            f.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
            f.sync_all().map_err(|e| e.to_string())?;
        }
        let dest = d.join("settings.json");
        #[cfg(unix)]
        {
            // tighten an older file that was written world-readable
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(&tmp, &dest).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })
    }

    pub fn key(&self, name: &str) -> &str {
        match name {
            "virustotal" => &self.virustotal_key,
            "shodan" => &self.shodan_key,
            "ipinfo" => &self.ipinfo_token,
            "github" => &self.github_token,
            _ => "",
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    // One test, because it changes XDG_CONFIG_HOME for the whole process.
    #[test]
    fn damaged_file_is_kept_and_saves_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::temp_dir().join(format!("mthreads-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("mthreads")).unwrap();
        std::env::set_var("XDG_CONFIG_HOME", &base);
        let f = base.join("mthreads/settings.json");
        std::fs::write(&f, "{\"shodan_key\": \"KEEPME\", oops").unwrap();
        let (s, w) = Settings::load_checked();
        assert!(w.unwrap().contains("damaged"));
        let backup = std::fs::read_dir(base.join("mthreads"))
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("settings.json.broken-")
            })
            .expect("a copy of the damaged file");
        assert!(std::fs::read_to_string(backup.path())
            .unwrap()
            .contains("KEEPME"));
        s.save().unwrap();
        let mode = std::fs::metadata(&f).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let (again, w) = Settings::load_checked();
        assert!(w.is_none());
        assert_eq!(again.shodan_key, "");
        let ro = Settings {
            read_only: true,
            shodan_key: "X".into(),
            ..Settings::default()
        };
        ro.save().unwrap();
        assert_eq!(Settings::load_checked().0.shodan_key, "");
        let _ = std::fs::remove_dir_all(&base);
    }
}
