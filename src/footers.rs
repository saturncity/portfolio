//! Render the shared footer and the separate, self-contained design comparisons.
use std::{fs, path::Path};

use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use minijinja::{Value, context, value::Serde};
use serde::Serialize;

use crate::{
    fonts::{FONTS, LICENSE},
    render,
    sites::{Network, Site},
};

const TEMPLATES: &str = "apps/templates/footers";
const FOOTER_CSS: &[&str] = &["common", "directory", "layout", "paths"];

// Version key, comparison label and default site palette for footer 02.
const ITERATIONS: [(&str, &str, &str); 3] = [
    ("paths", "01 · File paths", "engineering"),
    ("shell", "02 · Terminal", "robotics"),
    ("graph", "03 · Git graph", "dev"),
];
const EARLIER: [(&str, &str, &str); 3] = [
    ("branches", "Branches", "dev"),
    ("proposed", "Directory", "dev"),
    ("original", "Original", "dev"),
];

#[derive(Serialize)]
struct Link<'a> {
    key: &'a str,
    host: &'a str,
    parent: Option<&'a str>,
    title: String,
    url: String,
    next: usize,
}

// Three existing gallery thumbnails provide scale above the desktop footer.
fn desktop_photos() -> Result<Vec<(crate::photography::Photo, String)>> {
    let mut photos = Vec::new();
    for photo in crate::photography::selection()? {
        if matches!(photo.id.as_str(), "100-dance-1" | "boracay-8" | "geneve-16") {
            let path = format!("apps/photography/photos/{}.jpg", photo.id);
            photos.push((photo, STANDARD.encode(fs::read(path)?)));
        }
    }
    ensure!(
        photos.len() == 3,
        "expected three desktop preview photographs"
    );
    Ok(photos)
}

fn shared(network: &Network, local: bool) -> Result<Value> {
    let url = |site: &Site| {
        if local {
            format!("http://localhost:{}/", site.port)
        } else {
            format!("https://{}/", site.host)
        }
    };
    let mut links = Vec::new();
    for (index, site) in network.sites.iter().enumerate() {
        // Skip the two directory roots when suggesting another discipline.
        let next = (1..network.sites.len())
            .map(|step| (index + step) % network.sites.len())
            .find(|&n| {
                let candidate = &network.sites[n];
                candidate.parent.is_some() || candidate.key == "photography"
            })
            .context("missing next discipline")?;
        let title = match site.key.as_str() {
            "me" => "Directory".into(),
            "dev" => "Technology".into(),
            "photography" => "Photography".into(),
            _ => {
                let mut title = site.title.to_ascii_lowercase();
                if let Some(first) = title.get_mut(..1) {
                    first.make_ascii_uppercase();
                }
                title
            }
        };
        links.push(Link {
            key: &site.key,
            host: &site.host,
            parent: site.parent.as_deref(),
            title,
            url: url(site),
            next,
        });
    }
    Ok(context! {
        person => &network.get("photography")?.title, year => 2027,
        home_url => url(network.get("me")?),
        links => Serde(&links),
    })
}

// Called once per site, even when the site has many pages.
pub fn html(network: &Network, site: &Site, local: bool) -> Result<Value> {
    let env = render::environment(TEMPLATES)?;
    let html = env.get_template("footer.html")?.render(context! {
        current_site => &site.key, ..shared(network, local)?
    })?;
    Ok(Value::from_safe_string(html))
}

fn colors(site: &Site, selector: &str) -> String {
    let mut rules = format!("{selector} {{");
    for (name, value) in site.footer.variables() {
        rules.push_str(&format!(" --{name}: {value};"));
    }
    rules.push_str(" }\n");
    rules
}

fn stylesheets(names: &[&str], inline_fonts: bool) -> Result<String> {
    let mut styles = String::new();
    for font in FONTS.iter() {
        let src = if inline_fonts {
            format!("data:font/woff2;base64,{}", STANDARD.encode(font.data))
        } else {
            font.filename.clone()
        };
        styles.push_str(&format!(
            "@font-face {{ font-family: '{}'; font-weight: 100 900; font-display: swap; src: url({src}) format('woff2'); }}\n",
            font.family
        ));
    }
    for name in names {
        styles.push_str(&fs::read_to_string(format!("apps/footers/{name}.css"))?);
    }
    Ok(styles)
}

pub fn css(site: &Site) -> Result<String> {
    Ok(colors(site, ".pf") + &stylesheets(FOOTER_CSS, false)?)
}

fn preview(network: &Network, desktop: bool) -> Result<String> {
    let env = render::environment(TEMPLATES)?;
    let sheets = if desktop {
        [FOOTER_CSS, &["preview", "desktop", "iterations"]].concat()
    } else {
        vec!["common", "directory", "astra", "neon", "preview"]
    };
    let mut styles = stylesheets(&sheets, true)?;
    for site in &network.sites {
        styles.push_str(&colors(site, &format!(r#"[data-site="{}"]"#, site.key)));
    }
    let designs = [
        ("01", "Compact bar", "me"),
        ("02", "Directory", "dev"),
        ("03", "Direct line", "scuba"),
        ("04", "Signature", "theatre"),
        ("05", "Colophon", "photography"),
        ("06", "Up next", "robotics"),
    ];
    let html = env.get_template("preview.html")?.render(context! {
        desktop, current_site => None::<&str>,
        iterations => Serde(ITERATIONS), earlier => Serde(EARLIER),
        photos => Serde(if desktop { desktop_photos()? } else { Vec::new() }),
        art_url => format!("https://{}/", network.get("photography")?.host),
        designs => Serde(designs),
        license => LICENSE, styles,
        ..shared(network, false)?
    })?;
    let expected = if desktop {
        ITERATIONS.len() + EARLIER.len()
    } else {
        designs.len()
    };
    ensure!(
        html.matches("<footer ").count() == expected,
        "missing footer"
    );
    Ok(html)
}

pub fn build(network: &Network) -> Result<()> {
    let directory = Path::new("target/footers");
    fs::create_dir_all(directory)?;
    for (name, desktop) in [("index.html", false), ("desktop.html", true)] {
        let output = directory.join(name);
        fs::write(&output, preview(network, desktop)?)?;
        println!("{}", output.canonicalize()?.display());
    }
    Ok(())
}

#[test]
fn desktop_compares_directory_styles_with_shared_destinations() -> Result<()> {
    let network = Network::load()?;
    let html = preview(&network, true)?.replace("&#x2f;", "/");
    assert_eq!(html.matches("data:image/jpeg;base64,").count(), 3);
    for (style, label, palette) in ITERATIONS.into_iter().chain(EARLIER) {
        network.get(palette)?;
        assert!(html.contains(&format!(r#"<option value="{style}">{label}</option>"#)));
        let section = html
            .split_once(&format!(r#"data-version="{style}""#))
            .unwrap()
            .1
            .split_once("</section>")
            .unwrap()
            .0;
        let footer = section.split_once(r#"<footer class="pf pf02">"#).unwrap().1;
        assert_eq!(footer.matches("<li>").count(), network.sites.len() - 1);
        for site in &network.sites {
            let href = format!(r#"href="https://{}/""#, site.host);
            assert_eq!(footer.matches(&href).count(), 1, "{style} {href}");
            if style != "original" {
                let key = format!(r#"data-key="{}""#, site.key);
                assert_eq!(footer.matches(&key).count(), 1, "{style} {key}");
            }
        }
        for icon in ["github", "linkedin", "x"] {
            assert!(footer.contains(&format!(r##"href="#i-{icon}""##)));
        }
        assert!(footer.contains(r#"href="https://x.com/""#));
        assert!(footer.contains(if style == "original" {
            "Overview"
        } else {
            "All sites"
        }));
        match style {
            "paths" => {
                for (key, filename) in [
                    ("scuba", "scuba.xml"),
                    ("safety", "safety.xlsx"),
                    ("theatre", "theatre.esf3d"),
                    ("photography", "photography.dng"),
                    ("dev", "overview.md"),
                    ("software", "software.rs"),
                    ("robotics", "robotics.stl"),
                    ("engineering", "engineering.step"),
                ] {
                    let link = footer
                        .split_once(&format!(r#"data-key="{key}""#))
                        .unwrap()
                        .1
                        .split_once("</a>")
                        .unwrap()
                        .0;
                    let (stem, extension) = filename.split_once('.').unwrap();
                    assert!(link.contains(&format!(r#"aria-label="{filename} · "#)));
                    assert!(link.contains(&format!("{stem}<i>.{extension}</i>")));
                }
            }
            "shell" => assert_eq!(footer.matches("data-tail").count(), 2),
            "graph" => assert_eq!(footer.matches(r#"class="lanes""#).count(), 2),
            "branches" => {
                assert_eq!(footer.matches(r#"class="pf02-fork""#).count(), 2);
                assert_eq!(footer.matches(r#"class="pf02-branch""#).count(), 8);
            }
            _ => {}
        }
    }
    Ok(())
}

#[test]
fn gallery_covers_every_site_and_icon() -> Result<()> {
    let registry = Network::load()?;
    let html = preview(&registry, false)?;
    for link in registry.sites {
        assert!(html.contains(&format!(r#"<option value="{}""#, link.key)));
        assert!(html.contains(&format!(r#"[data-site="{}"]"#, link.key)));
    }
    for reference in html.split("<use href=\"#").skip(1) {
        let name = reference.split('"').next().unwrap();
        assert!(html.contains(&format!(r#"<symbol id="{name}""#)), "{name}");
    }
    let directory = html
        .split_once(r#"<footer class="pf pf02">"#)
        .unwrap()
        .1
        .split_once("</footer>")
        .unwrap()
        .0;
    let (columns, bottom) = directory.split_once(r#"class="pf02-credit""#).unwrap();
    assert_eq!(columns.matches("<h2>").count(), 2);
    assert_eq!(columns.matches("<li>").count(), 8);
    let social = bottom
        .split_once(r#"class="pf02-social""#)
        .unwrap()
        .1
        .split_once("</nav>")
        .unwrap()
        .0;
    let mut entries = social.split("<a ").skip(1);
    for (icon, label) in [
        ("github", "GitHub"),
        ("linkedin", "LinkedIn"),
        ("x", "X.com"),
    ] {
        let entry = entries.next().unwrap();
        assert!(entry.contains(&format!(r##"href="#i-{icon}""##)));
        assert!(entry.contains(label));
        assert_eq!(entry.contains(r#"rel="me""#), icon != "x");
    }
    assert!(entries.next().is_none());
    for footer in html.split("<footer ").skip(1) {
        let html = footer.split("</footer>").next().unwrap();
        assert!(html.contains("Jason Aaren Lenz"));
        assert!(html.contains("lenzj.me"));
        assert!(html.contains("github.com"));
        assert!(html.contains("linkedin.com"));
        assert!(html.contains("x.com"));
        assert!(html.contains("href=\"#top\""));
    }
    Ok(())
}
