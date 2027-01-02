use std::{fs, path::Path};

use anyhow::{Context, Result};
use minijinja::{Environment, UndefinedBehavior, context, path_loader, value::Serde};
use sha2::{Digest, Sha256};

use crate::{
    fonts::{FONTS, LICENSE},
    footers,
    sites::{Network, Site},
};

pub struct File {
    pub path: String,
    pub body: String,
    pub mime: &'static str,
}

pub fn environment(directory: &'static str) -> Result<Environment<'static>> {
    let mut env = Environment::new();
    env.set_loader(path_loader(directory));
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    env.set_syntax(
        env.syntax()
            .to_builder()
            .trim_blocks(true)
            .lstrip_blocks(true)
            .keep_trailing_newline(true)
            .build()?,
    );

    Ok(env)
}

pub fn fingerprint(bytes: &[u8]) -> String {
    Sha256::digest(bytes)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn stylesheet(site: &Site) -> Result<File> {
    let mut css = fs::read_to_string(if site.key == "photography" {
        "apps/photography/site.css"
    } else {
        "apps/site.css"
    })?;
    css.push_str(&footers::css(site)?);
    Ok(File {
        path: format!("assets/site-{}.css", fingerprint(css.as_bytes())),
        body: css,
        mime: "text/css",
    })
}

// Both commands render the same set of public files. Dev renders on request
// so changes to the templates or CSS are visible on refresh.
pub fn files(network: &Network, site: &Site, local: bool) -> Result<Vec<File>> {
    let env = environment("apps/templates")?;
    let gallery = site.key == "photography";
    let stylesheet = stylesheet(site)?;
    let home = site
        .parent
        .as_deref()
        .map(|key| network.get(key))
        .transpose()?;
    let context = context! {
        site => Serde(site),
        sites => Serde(&network.sites),
        home => Serde(home),
        local,
        stylesheet => &stylesheet.path,
        relative_assets => gallery,
        footer => footers::html(network, site, local)?,
    };

    let mut files = vec![stylesheet];
    let page = site.template.as_deref().unwrap_or("base.html");
    for (path, template, mime) in [
        ("robots.txt", "robots.txt", "text/plain"),
        ("sitemap-index.xml", "sitemap-index.xml", "application/xml"),
        ("sitemap-0.xml", "sitemap-0.xml", "application/xml"),
    ] {
        files.push(File {
            path: path.to_owned(),
            body: env.get_template(template)?.render(&context)?,
            mime,
        });
    }
    if gallery {
        files.extend(crate::photography::pages(&env, context)?);
    } else {
        files.push(File {
            path: "index.html".into(),
            body: env.get_template(page)?.render(context)?,
            mime: "text/html",
        });
    }
    Ok(files)
}

pub fn build(network: &Network, site: &Site, output: &Path) -> Result<()> {
    let files = files(network, site, false).with_context(|| format!("rendering {}", site.host))?;
    // Clear old fingerprinted assets only for the site being rebuilt.
    if output.exists() {
        fs::remove_dir_all(output)?;
    }
    fs::create_dir_all(output.join("assets"))?;
    for file in files {
        fs::write(output.join(file.path), file.body)?;
    }
    for font in FONTS.iter() {
        fs::write(output.join("assets").join(&font.filename), font.data)?;
    }
    fs::write(output.join("OFL.txt"), LICENSE)?;
    if site.key == "photography" {
        crate::photography::copy_images(output)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body<'a>(files: &'a [File], path: &str) -> &'a str {
        &files.iter().find(|file| file.path == path).unwrap().body
    }

    #[test]
    fn directory_and_backlinks_use_the_right_origin() -> Result<()> {
        let network = Network::load()?;
        let directory = network.get("me")?;
        for local in [true, false] {
            let href = |site: &Site| {
                if local {
                    format!("href=\"http://localhost:{}\"", site.port)
                } else {
                    format!("href=\"https://{}\"", site.host)
                }
            };
            let root = files(&network, directory, local)?;
            for site in &network.sites {
                assert!(body(&root, "index.html").contains(&href(site)));
                if let Some(parent) = &site.parent {
                    let child = files(&network, site, local)?;
                    assert!(body(&child, "index.html").contains(&href(network.get(parent)?)));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn every_page_shares_the_footer_and_marks_its_own_site() -> Result<()> {
        let network = Network::load()?;
        for local in [true, false] {
            let mut reference = None;
            for site in &network.sites {
                let output = files(&network, site, local)?;
                for page in output.iter().filter(|file| file.mime == "text/html") {
                    let html = &page.body;
                    assert!(html.contains(r#"id="top""#));
                    assert_eq!(html.matches("<footer ").count(), 1);
                    let footer = html
                        .split_once("<footer ")
                        .unwrap()
                        .1
                        .split_once("</footer>")
                        .unwrap()
                        .0
                        .replace("&#x2f;", "/");
                    let current = r#" aria-current="page""#;
                    assert_eq!(footer.matches(current).count(), 1);
                    for target in &network.sites {
                        let url = if local {
                            format!("http://localhost:{}/", target.port)
                        } else {
                            format!("https://{}/", target.host)
                        };
                        let marker = if target.key == site.key { current } else { "" };
                        assert!(
                            footer.contains(&format!(r#"href="{url}"{marker}"#)),
                            "{url}"
                        );
                    }
                    assert!(footer.contains("robotics.stl"));
                    let shared = footer.replace(current, "");
                    assert_eq!(reference.get_or_insert_with(|| shared.clone()), &shared);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn footer_styles_only_vary_by_palette_and_use_cacheable_fonts() -> Result<()> {
        let network = Network::load()?;
        let mut reference = None;
        for site in &network.sites {
            let css = footers::css(site)?;
            let (palette, rules) = css.split_once('\n').unwrap();
            for (name, color) in site.footer.variables() {
                assert!(palette.contains(&format!("--{name}: {color};")));
            }
            assert_eq!(reference.get_or_insert_with(|| rules.to_owned()), rules);
            assert!(!rules.contains("[data-site="));
            assert!(!rules.contains("base64,"));
            for font in FONTS.iter() {
                assert!(rules.contains(&format!("url({})", font.filename)));
            }
        }
        Ok(())
    }

    #[test]
    fn each_site_has_its_own_sitemaps_and_external_css() -> Result<()> {
        let network = Network::load()?;
        for site in &network.sites {
            let output = files(&network, site, false)?;
            let origin = format!("https://{}/", site.host);
            assert!(
                body(&output, "robots.txt")
                    .contains(&format!("Sitemap: {origin}sitemap-index.xml"))
            );
            assert!(
                body(&output, "sitemap-index.xml")
                    .contains(&format!("<loc>{origin}sitemap-0.xml</loc>"))
            );
            assert!(body(&output, "sitemap-0.xml").contains(&format!("<loc>{origin}</loc>")));
            let css = output.iter().find(|f| f.mime == "text/css").unwrap();
            let html = body(&output, "index.html");
            let base = if site.key == "photography" { "" } else { "/" };
            assert!(html.contains(&format!("href=\"{base}{}\"", css.path)));
            assert!(!html.contains("localhost"));
        }
        Ok(())
    }

    #[test]
    fn escapes_text_and_attributes() -> Result<()> {
        let mut network = Network::load()?;
        network.sites[0].blurb = r#"<div title="x"> &"#.into();
        let output = files(&network, &network.sites[0], false)?;
        assert!(body(&output, "index.html").contains("&lt;div title=&quot;x&quot;&gt; &amp;"));
        Ok(())
    }
}
