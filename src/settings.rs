use crate::machines::Machine;
use crate::model::EntityType;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A user-defined transform that runs a local program (like Maltego "local transforms").
/// Placeholders in `args`: {value}, {type}, {props} (JSON).
/// The program prints one result per line: `Type|Value|Link label` or a JSON object
/// `{"type":"..","value":"..","label":"..","source":"..","date":"..","props":{..}}`.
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
    /// Flag entities that at least this many different things lead to (see `Graph::shared`).
    pub shared_min: usize,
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
            shared_min: 10,
        }
    }
}

impl Settings {
    /// Windows: %APPDATA%\MThreads. macOS: ~/Library/Application Support/mThreads.
    /// Linux: $XDG_CONFIG_HOME/mthreads or ~/.config/mthreads.
    pub fn dir() -> PathBuf {
        if cfg!(windows) {
            let base = std::env::var("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("."));
            base.join("MThreads")
        } else if cfg!(target_os = "macos") {
            let home = std::env::var("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("."));
            home.join("Library/Application Support/mThreads")
        } else {
            let base = std::env::var("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
                .unwrap_or_else(|_| PathBuf::from("."));
            base.join("mthreads")
        }
    }

    pub fn load() -> Self {
        let Some(text) = std::fs::read_to_string(Self::dir().join("settings.json")).ok() else {
            return Self::default();
        };
        let Ok(mut s) = serde_json::from_str::<Settings>(&text) else {
            return Self::default();
        };
        // settings saved before themes existed only have `dark_mode`
        if !text.contains("\"theme\"") && !s.dark_mode {
            s.theme = Theme::Light;
        }
        s
    }

    pub fn save(&self) -> Result<(), String> {
        let d = Self::dir();
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(d.join("settings.json"), json).map_err(|e| e.to_string())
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
