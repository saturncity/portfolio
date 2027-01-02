use std::{collections::HashSet, fs};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Network {
    pub sites: Vec<Site>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub key: String,
    pub parent: Option<String>,
    pub host: String,
    pub port: u16,
    pub title: String,
    pub blurb: String,
    pub template: Option<String>,
    pub footer: FooterColors,
    #[serde(default)]
    pub deploy: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FooterColors {
    paper: String,
    ink: String,
    muted: String,
    line: String,
    accent: String,
    on_accent: String,
}

impl FooterColors {
    pub fn variables(&self) -> [(&'static str, &str); 6] {
        [
            ("paper", &self.paper),
            ("ink", &self.ink),
            ("muted", &self.muted),
            ("line", &self.line),
            ("accent", &self.accent),
            ("on-accent", &self.on_accent),
        ]
    }
}

impl Network {
    pub fn load() -> Result<Self> {
        let config = fs::read_to_string("apps/sites.toml").context("reading apps/sites.toml")?;
        let network: Self = toml::from_str(&config).context("parsing apps/sites.toml")?;
        network.validate()?;
        Ok(network)
    }

    fn validate(&self) -> Result<()> {
        let mut keys = HashSet::new();
        let mut hosts = HashSet::new();
        let mut ports = HashSet::new();
        ensure!(!self.sites.is_empty(), "no sites configured");
        for site in &self.sites {
            // Keys become output directories and host routing configuration.
            ensure!(valid_label(&site.key), "invalid site key: {}", site.key);
            ensure!(
                site.host.split('.').all(valid_label),
                "invalid host: {}",
                site.host
            );
            ensure!(site.port != 0, "invalid port for {}", site.key);
            ensure!(keys.insert(&site.key), "duplicate key: {}", site.key);
            ensure!(hosts.insert(&site.host), "duplicate host: {}", site.host);
            ensure!(ports.insert(site.port), "duplicate port: {}", site.port);
            for (name, color) in site.footer.variables() {
                ensure!(
                    color.strip_prefix('#').is_some_and(|hex| {
                        matches!(hex.len(), 3 | 6) && hex.bytes().all(|b| b.is_ascii_hexdigit())
                    }),
                    "invalid footer {name} for {}: expected #RGB or #RRGGBB",
                    site.key
                );
            }

            if let Some(key) = &site.parent {
                ensure!(self.get(key)?.parent.is_none(), "{key} must be a root site");
            }
        }
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<&Site> {
        self.sites
            .iter()
            .find(|site| site.key == key)
            .with_context(|| format!("unknown site: {key}"))
    }

    pub fn select(&self, key: Option<&str>) -> Result<Vec<&Site>> {
        match key {
            Some(key) => Ok(vec![self.get(key)?]),
            None => Ok(self.sites.iter().collect()),
        }
    }

    pub fn deploy_targets(&self) -> impl Iterator<Item = &Site> {
        self.sites.iter().filter(|site| site.deploy)
    }
}

pub fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photography_stays_preview_only() -> Result<()> {
        let network = Network::load()?;
        assert_eq!(network.get("photography")?.host, "lenzj.art");
        assert!(network.deploy_targets().any(|site| site.key == "me"));
        assert!(
            !network
                .deploy_targets()
                .any(|site| site.host == "lenzj.art")
        );
        Ok(())
    }

    #[test]
    fn rejects_invalid_footer_colors() -> Result<()> {
        let mut network = Network::load()?;
        network.sites[0].footer.accent = "#fff; color: red".into();
        assert!(network.validate().is_err());
        Ok(())
    }

    #[test]
    fn rejects_collisions_and_invalid_site_references() -> Result<()> {
        let mut network = Network::load()?;
        network.sites[1].port = network.sites[0].port;
        assert!(network.validate().is_err());

        let mut network = Network::load()?;
        network.sites[1].parent = Some("unknown".into());
        assert!(network.validate().is_err());

        let mut network = Network::load()?;
        network.sites[0].key = "../outside".into();
        assert!(network.validate().is_err());
        assert!(network.select(Some("missing")).is_err());
        Ok(())
    }
}
