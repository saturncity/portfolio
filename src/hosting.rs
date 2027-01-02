use std::{fs, path::Path};

use anyhow::{Result, ensure};

use crate::{render, sites::Network};

// Never copy dist/ into a release. It can contain previews and stale builds.
pub fn package(network: &Network) -> Result<()> {
    let dir = Path::new("target/hosting");
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir.join("sites"))?;
    let mut routes = String::new();
    let mut ingress = String::from("ingress:\n");
    for site in network.deploy_targets() {
        render::build(network, site, &dir.join("sites").join(&site.key))?;
        routes.push_str(&format!("import site {} {}\n", site.key, site.host));
        ingress.push_str(&format!(
            "  - hostname: {}\n    service: http://web:8080\n",
            site.host
        ));
        println!("{} -> {}", site.host, site.key);
    }
    ensure!(!routes.is_empty(), "no sites enabled for hosting");
    fs::write(dir.join("routes.caddy"), routes)?;
    ingress.push_str("  - service: http_status:404\n");
    fs::write(dir.join("tunnel.yml"), ingress)?;
    for file in ["Caddyfile", "compose.yaml", "check-origin"] {
        fs::copy(Path::new("deploy").join(file), dir.join(file))?;
    }
    Ok(())
}
