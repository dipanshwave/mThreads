//! Social media profiles: platforms, profile links and small coloured badges.
//!
//! A profile is a `SocialProfile` entity whose value is the profile link, with `platform`,
//! `username` and `url` properties. Badges use plain text in a platform colour (no logos).

use eframe::egui::Color32;

pub struct Platform {
    pub name: &'static str,
    /// Short text drawn on the badge.
    pub short: &'static str,
    pub color: [u8; 3],
    /// Profile link with `{u}` for the username; empty when there is no public link.
    pub url: &'static str,
    /// Host names that belong to this platform.
    pub hosts: &'static [&'static str],
    /// What to type, shown as a hint.
    pub hint: &'static str,
}

pub const PLATFORMS: &[Platform] = &[
    Platform {
        name: "LinkedIn",
        short: "in",
        color: [10, 102, 194],
        url: "https://www.linkedin.com/in/{u}",
        hosts: &["linkedin.com"],
        hint: "profile name, e.g. jane-doe-123",
    },
    Platform {
        name: "Instagram",
        short: "IG",
        color: [214, 41, 118],
        url: "https://www.instagram.com/{u}",
        hosts: &["instagram.com"],
        hint: "username",
    },
    Platform {
        name: "Facebook",
        short: "f",
        color: [24, 119, 242],
        url: "https://www.facebook.com/{u}",
        hosts: &["facebook.com", "fb.com"],
        hint: "username or profile id",
    },
    Platform {
        name: "X / Twitter",
        short: "X",
        color: [20, 20, 20],
        url: "https://x.com/{u}",
        hosts: &["x.com", "twitter.com"],
        hint: "@handle",
    },
    Platform {
        name: "TikTok",
        short: "TT",
        color: [37, 244, 238],
        url: "https://www.tiktok.com/@{u}",
        hosts: &["tiktok.com"],
        hint: "@username",
    },
    Platform {
        name: "YouTube",
        short: "YT",
        color: [255, 0, 0],
        url: "https://www.youtube.com/@{u}",
        hosts: &["youtube.com", "youtu.be"],
        hint: "@channel",
    },
    Platform {
        name: "GitHub",
        short: "GH",
        color: [110, 84, 148],
        url: "https://github.com/{u}",
        hosts: &["github.com"],
        hint: "username",
    },
    Platform {
        name: "Reddit",
        short: "r/",
        color: [255, 69, 0],
        url: "https://www.reddit.com/user/{u}",
        hosts: &["reddit.com"],
        hint: "username (without u/)",
    },
    Platform {
        name: "Telegram",
        short: "TG",
        color: [38, 165, 228],
        url: "https://t.me/{u}",
        hosts: &["t.me", "telegram.me"],
        hint: "@username",
    },
    Platform {
        name: "WhatsApp",
        short: "WA",
        color: [37, 211, 102],
        url: "https://wa.me/{u}",
        hosts: &["wa.me", "whatsapp.com"],
        hint: "phone with country code, e.g. 15551234567",
    },
    Platform {
        name: "Snapchat",
        short: "SC",
        color: [230, 210, 0],
        url: "https://www.snapchat.com/add/{u}",
        hosts: &["snapchat.com"],
        hint: "username",
    },
    Platform {
        name: "Threads",
        short: "@",
        color: [40, 40, 40],
        url: "https://www.threads.net/@{u}",
        hosts: &["threads.net", "threads.com"],
        hint: "@username",
    },
    Platform {
        name: "Bluesky",
        short: "BS",
        color: [17, 133, 254],
        url: "https://bsky.app/profile/{u}",
        hosts: &["bsky.app"],
        hint: "handle, e.g. jane.bsky.social",
    },
    Platform {
        name: "Pinterest",
        short: "P",
        color: [230, 0, 35],
        url: "https://www.pinterest.com/{u}",
        hosts: &["pinterest.com"],
        hint: "username",
    },
    Platform {
        name: "Discord",
        short: "DC",
        color: [88, 101, 242],
        url: "",
        hosts: &["discord.com", "discord.gg"],
        hint: "username",
    },
    Platform {
        name: "Twitch",
        short: "TV",
        color: [145, 70, 255],
        url: "https://www.twitch.tv/{u}",
        hosts: &["twitch.tv"],
        hint: "username",
    },
    Platform {
        name: "Medium",
        short: "M",
        color: [30, 30, 30],
        url: "https://medium.com/@{u}",
        hosts: &["medium.com"],
        hint: "@username",
    },
    Platform {
        name: "Mastodon",
        short: "MA",
        color: [99, 100, 255],
        url: "",
        hosts: &["mastodon.social"],
        hint: "@user@server",
    },
    Platform {
        name: "VK",
        short: "VK",
        color: [0, 119, 255],
        url: "https://vk.com/{u}",
        hosts: &["vk.com"],
        hint: "username or id",
    },
    Platform {
        name: "GitLab",
        short: "GL",
        color: [226, 67, 41],
        url: "https://gitlab.com/{u}",
        hosts: &["gitlab.com"],
        hint: "username",
    },
];

/// The platform with this name (also accepts the names used by transforms, e.g. "X/Twitter").
pub fn by_name(name: &str) -> Option<&'static Platform> {
    let n = name.to_lowercase().replace(' ', "");
    PLATFORMS.iter().find(|p| {
        let pn = p.name.to_lowercase().replace(' ', "");
        pn == n || (n == "x/twitter" || n == "twitter" || n == "x") && p.short == "X"
    })
}

/// The platform a link belongs to, from its host name.
pub fn by_url(url: &str) -> Option<&'static Platform> {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    let host = host.trim_start_matches("www.").trim_start_matches("m.");
    PLATFORMS.iter().find(|p| {
        p.hosts
            .iter()
            .any(|h| host == *h || host.ends_with(&format!(".{h}")))
    })
}

pub fn color(p: &Platform) -> Color32 {
    Color32::from_rgb(p.color[0], p.color[1], p.color[2])
}

/// A profile ready to become an entity.
#[derive(Debug, PartialEq)]
pub struct Profile {
    pub platform: &'static str,
    pub username: String,
    /// Profile link (may be empty for platforms without public links).
    pub url: String,
}

impl Profile {
    /// Entity value: the link when there is one, else "Platform: username".
    pub fn value(&self) -> String {
        if self.url.is_empty() {
            format!("{}: {}", self.platform, self.username)
        } else {
            self.url.clone()
        }
    }
}

/// Make a profile from what was typed: a profile link (its platform is detected) or a
/// username/handle for `platform`.
pub fn parse(input: &str, platform: &'static Platform) -> Option<Profile> {
    let t = input.trim();
    if t.is_empty() {
        return None;
    }
    if t.contains("://") || t.starts_with("www.") || by_url(t).is_some() && t.contains('/') {
        let url = if t.contains("://") {
            t.to_string()
        } else {
            format!("https://{t}")
        };
        let p = by_url(&url).unwrap_or(platform);
        let after_scheme = url.split("://").nth(1).unwrap_or("");
        let path = after_scheme.split_once('/').map(|x| x.1).unwrap_or("");
        let skip = ["in", "user", "u", "add", "profile", "channel", "c"];
        let username = path
            .split(['/', '?', '#'])
            .filter(|s| !s.is_empty() && !skip.contains(s))
            .map(|s| s.trim_start_matches('@').to_string())
            .next()
            .unwrap_or_default();
        return Some(Profile {
            platform: p.name,
            username,
            url: url.trim_end_matches('/').to_string(),
        });
    }
    // a bare handle; Mastodon handles are @user@server
    let handle = t.trim_start_matches('@');
    let handle = handle.strip_prefix("u/").unwrap_or(handle);
    let url = if platform.name == "Mastodon" {
        match handle.split_once('@') {
            Some((u, server)) => format!("https://{server}/@{u}"),
            None => String::new(),
        }
    } else if platform.url.is_empty() {
        String::new()
    } else {
        let u = if platform.name == "WhatsApp" {
            handle
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<String>()
        } else {
            handle.to_string()
        };
        platform.url.replace("{u}", &u)
    };
    Some(Profile {
        platform: platform.name,
        username: handle.to_string(),
        url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plat(n: &str) -> &'static Platform {
        by_name(n).unwrap()
    }

    #[test]
    fn handles_become_links() {
        let p = parse("@jane.doe", plat("Instagram")).unwrap();
        assert_eq!(p.url, "https://www.instagram.com/jane.doe");
        assert_eq!(p.username, "jane.doe");
        let p = parse("jane-doe-123", plat("LinkedIn")).unwrap();
        assert_eq!(p.url, "https://www.linkedin.com/in/jane-doe-123");
        let p = parse("@jane@infosec.exchange", plat("Mastodon")).unwrap();
        assert_eq!(p.url, "https://infosec.exchange/@jane");
        let p = parse("+1 (555) 123-4567", plat("WhatsApp")).unwrap();
        assert_eq!(p.url, "https://wa.me/15551234567");
        assert!(parse("   ", plat("GitHub")).is_none());
    }

    #[test]
    fn links_detect_their_platform() {
        // the chosen platform is ignored when the link says otherwise
        let p = parse("https://www.linkedin.com/in/jane-doe/", plat("Instagram")).unwrap();
        assert_eq!(p.platform, "LinkedIn");
        assert_eq!(p.username, "jane-doe");
        assert_eq!(p.url, "https://www.linkedin.com/in/jane-doe");
        let p = parse("twitter.com/janedoe", plat("GitHub")).unwrap();
        assert_eq!(p.platform, "X / Twitter");
        assert_eq!(p.url, "https://twitter.com/janedoe");
        assert_eq!(by_name("X/Twitter").unwrap().short, "X");
        let p = parse("discord_user", plat("Discord")).unwrap();
        assert_eq!(p.value(), "Discord: discord_user");
    }
}
