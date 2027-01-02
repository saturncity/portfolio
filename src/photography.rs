use std::{collections::HashSet, fs, path::Path};

use anyhow::{Context, Result, ensure};
use minijinja::{Environment, Value, context, value::Serde};
use serde::{Deserialize, Serialize};

use crate::render::File;

#[derive(Deserialize)]
struct Selection {
    photos: Vec<Photo>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Photo {
    pub(super) id: String,
    title: String,
    category: String,
    alt: String,
}

const PHOTOS: &str = "apps/photography/photos";

pub(super) fn selection() -> Result<Vec<Photo>> {
    let selection: Selection =
        toml::from_str(&fs::read_to_string("apps/photography/selection.toml")?)?;
    ensure!(!selection.photos.is_empty(), "empty photography selection");
    Ok(selection.photos)
}

pub fn pages(env: &Environment, common: Value) -> Result<Vec<File>> {
    let photos = selection()?;
    let template = env.get_template("photography.html")?;
    let mut seen = HashSet::new();
    let mut pages = Vec::new();
    for (index, photo) in photos.iter().enumerate() {
        ensure!(
            photo.id != "index" && crate::sites::valid_label(&photo.id) && seen.insert(&photo.id),
            "invalid or repeated photo ID: {}",
            photo.id
        );
        for suffix in [".jpg", "-large.jpg"] {
            let name = format!("{}{suffix}", photo.id);
            fs::metadata(Path::new(PHOTOS).join(&name))
                .with_context(|| format!("missing {name}"))?;
        }
        let path = if index == 0 {
            "index.html".into()
        } else {
            format!("{}.html", photo.id)
        };
        let body = template.render(context! {
            photos => Serde(&photos),
            current => index,
            ..common.clone()
        })?;
        pages.push(File {
            path,
            body,
            mime: "text/html",
        });
    }
    Ok(pages)
}

// Only flat JPEG paths are public. The selection file stays outside the web root.
pub fn image(name: &str) -> Option<fs::File> {
    if !name.ends_with(".jpg") || Path::new(name).file_name()?.to_str()? != name {
        return None;
    }
    let path = Path::new(PHOTOS).join(name);
    if !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    fs::File::open(path).ok()
}

pub fn copy_images(output: &Path) -> Result<()> {
    let dest = output.join("photos");
    fs::create_dir_all(&dest)?;
    for entry in fs::read_dir(PHOTOS)? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.path().extension().is_some_and(|e| e == "jpg") {
            fs::copy(entry.path(), dest.join(entry.file_name()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{render, sites::Network};

    #[test]
    fn each_frame_links_to_the_next_and_previous_photographs() -> Result<()> {
        let network = Network::load()?;
        let files = render::files(&network, network.get("photography")?, true)?;
        let pages: Vec<_> = files.iter().filter(|f| f.mime == "text/html").collect();
        assert!(pages.len() > 1);
        for (i, page) in pages.iter().enumerate() {
            let previous = pages[(i + pages.len() - 1) % pages.len()];
            let next = pages[(i + 1) % pages.len()];
            assert!(
                page.body
                    .contains(&format!("rel=\"prev\" href=\"{}\"", previous.path))
            );
            assert!(
                page.body
                    .contains(&format!("rel=\"next\" href=\"{}\"", next.path))
            );
            assert!(page.body.contains("content=\"noindex\""));
            assert!(!page.body.contains("cdn.myportfolio.com"));
            for img in page.body.split("src=\"photos/").skip(1) {
                let name = img.split('"').next().unwrap();
                assert!(image(name).is_some(), "missing photograph: {name}");
            }
        }
        Ok(())
    }

    #[test]
    fn rejects_non_gallery_files() {
        for name in [
            "../selection.toml",
            "../photos/100-dance-1.jpg",
            "/etc/hosts",
            "missing.jpg",
        ] {
            assert!(image(name).is_none());
        }
    }
}
