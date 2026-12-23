//! Machines: automated chains of transforms (Maltego's "macros").
//! Each step runs its transforms on every entity discovered so far that the
//! transform accepts; a transform never runs twice on the same entity.

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Machine {
    pub name: String,
    pub description: String,
    pub steps: Vec<Vec<String>>,
}

fn m(name: &str, desc: &str, steps: &[&[&str]]) -> Machine {
    Machine {
        name: name.into(),
        description: desc.into(),
        steps: steps
            .iter()
            .map(|s| s.iter().map(|x| x.to_string()).collect())
            .collect(),
    }
}

pub fn builtin() -> Vec<Machine> {
    vec![
        m(
            "Footprint L1 (fast)",
            "Domain -> IPs, mail & name servers, website, WHOIS, then routing and location of the IPs.",
            &[
                &["dns.to_ip", "dns.to_mx", "dns.to_ns", "conv.to_website", "whois.domain"],
                &["dns.to_ip"],
                &["net.routing", "net.ip_location"],
            ],
        ),
        m(
            "Footprint L2 (subdomains)",
            "L1 plus subdomain discovery (certificate transparency + common names), reverse DNS and AS owners.",
            &[
                &["dns.crtsh", "dns.common", "dns.to_mx", "dns.to_ns", "dns.to_spf", "whois.domain"],
                &["dns.to_ip"],
                &["dns.ptr", "net.routing"],
                &["net.as_info"],
            ],
        ),
        m(
            "Footprint L3 (full infrastructure)",
            "L2 plus open ports, CVEs and hostnames for every IP, and IP ownership.",
            &[
                &["dns.crtsh", "dns.common", "dns.to_mx", "dns.to_ns", "dns.to_spf", "dns.to_soa", "whois.domain", "web.wayback"],
                &["dns.to_ip"],
                &["dns.ptr", "net.routing", "net.internetdb", "net.ip_org"],
                &["net.as_info", "cve.details"],
            ],
        ),
        m(
            "Company Stalker",
            "Domain/website -> emails, phones, social profiles and contacts, then profiles behind those emails.",
            &[
                &["web.emails", "web.phones", "web.socials", "whois.domain", "dns.to_soa", "web.securitytxt"],
                &["email.gravatar", "email.alias"],
                &["profile.alias"],
            ],
        ),
        m(
            "Email Investigation",
            "Email -> domain, username, Gravatar profile, then social profile discovery for the username.",
            &[
                &["conv.to_domain", "email.alias", "email.gravatar", "email.mxcheck"],
                &["alias.profiles"],
                &["github.details", "github.emails"],
            ],
        ),
        m(
            "Username Hunt",
            "Alias -> profiles on many platforms, then details from those profiles.",
            &[&["alias.profiles"], &["github.details", "github.emails"]],
        ),
        m(
            "Website Intelligence",
            "Website -> title, technologies, tracking IDs, contacts, social profiles, linked domains.",
            &[&[
                "web.title", "web.tech", "web.trackers", "web.emails", "web.phones", "web.socials", "web.domains",
            ]],
        ),
        m(
            "IP Intelligence",
            "IP -> reverse DNS, netblock, AS, owner, location, open ports and CVEs.",
            &[
                &["dns.ptr", "net.routing", "net.netblock_rdap", "net.ip_location", "net.ip_org", "net.internetdb"],
                &["net.as_info", "cve.details"],
            ],
        ),
        m(
            "Person Recon",
            "Person -> name parts, username and email guesses, Wikipedia, then username profile checks.",
            &[
                &["person.split", "person.aliases", "person.emails", "search.wiki"],
                &["alias.profiles"],
            ],
        ),
    ]
}

/// One step per line, transform ids separated by commas.
pub fn parse_steps(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|l| {
            l.split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn steps_text(m: &Machine) -> String {
    m.steps
        .iter()
        .map(|s| s.join(", "))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_text_round_trip() {
        let m = &builtin()[0];
        assert_eq!(parse_steps(&steps_text(m)), m.steps);
        assert_eq!(
            parse_steps("a, b\n\n c ,\n"),
            vec![vec!["a".to_string(), "b".into()], vec!["c".into()]]
        );
    }

    #[test]
    fn builtin_machines_only_use_existing_transforms() {
        let reg = crate::transforms::registry(&crate::settings::Settings::default());
        for m in builtin() {
            for id in m.steps.iter().flatten() {
                assert!(
                    reg.iter().any(|t| &t.id == id),
                    "machine '{}' uses unknown transform '{}'",
                    m.name,
                    id
                );
            }
        }
    }
}
