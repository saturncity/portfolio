mod dev;
mod fonts;
mod footers;
mod hosting;
mod photography;
mod render;
mod sites;

use std::env;
use std::path::Path;

use anyhow::{Result, bail};
use sites::Network;

const USAGE: &str = "Usage: cargo run -- <command>

  dev [site]      Preview all sites or one site locally
  build [site]    Write production files to dist/<site>/
  footers         Build the footer gallery and 1920×1080 comparison in target/footers/
  package         Assemble the Docker Compose release in target/hosting/
  deploy-targets  Print enabled site keys and hostnames";

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let network = Network::load()?;
    let command = args[0].as_str();
    match command {
        "build" | "dev" if args.len() <= 2 => {
            let sites = network.select(args.get(1).map(String::as_str))?;
            if command == "dev" {
                dev::serve(&network, sites)
            } else {
                for site in sites {
                    let output = Path::new("dist").join(&site.key);
                    render::build(&network, site, &output)?;
                    println!("{} -> {}", site.host, output.display());
                }
                Ok(())
            }
        }
        "footers" if args.len() == 1 => footers::build(&network),
        "package" if args.len() == 1 => hosting::package(&network),
        "deploy-targets" if args.len() == 1 => {
            for site in network.deploy_targets() {
                println!("{} {}", site.key, site.host);
            }
            Ok(())
        }
        _ => bail!(USAGE),
    }
}
