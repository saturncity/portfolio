use std::thread;

use anyhow::{Context, Result};
use tiny_http::{Header, Method, Response, ResponseBox, Server};

use crate::{
    fonts::{FONTS, LICENSE},
    render,
    sites::{Network, Site},
};

pub fn serve(network: &Network, sites: Vec<&Site>) -> Result<()> {
    // Bind all ports first so a conflict doesn't leave a partial network running.
    let mut servers = Vec::new();
    for site in sites {
        let server = Server::http(("127.0.0.1", site.port))
            .map_err(anyhow::Error::from_boxed)
            .with_context(|| format!("binding {} on port {}", site.host, site.port))?;
        servers.push((site, server));
    }

    thread::scope(|scope| {
        for (site, server) in servers {
            println!("{} -> http://localhost:{}", site.host, site.port);
            scope.spawn(move || {
                for request in server.incoming_requests() {
                    let response = match request.method() {
                        Method::Get | Method::Head => respond(network, site, request.url()),
                        _ => Response::empty(405).boxed(),
                    };
                    if let Err(err) = request.respond(response) {
                        eprintln!("{}: {err}", site.host);
                    }
                }
            });
        }
    });
    Ok(())
}

fn respond(network: &Network, site: &Site, url: &str) -> ResponseBox {
    let path = url
        .split('?')
        .next()
        .unwrap_or_default()
        .trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    if path == "OFL.txt" {
        return Response::from_string(LICENSE).boxed();
    }
    if let Some(name) = path.strip_prefix("assets/")
        && let Some(font) = FONTS.iter().find(|font| font.filename == name)
    {
        return Response::from_data(font.data)
            .with_header("Content-Type: font/woff2".parse::<Header>().unwrap())
            .with_header(
                "Cache-Control: public, max-age=31536000, immutable"
                    .parse::<Header>()
                    .unwrap(),
            )
            .boxed();
    }
    if site.key == "photography"
        && let Some(name) = path.strip_prefix("photos/")
    {
        return match crate::photography::image(name) {
            Some(file) => Response::from_file(file)
                .with_header("Content-Type: image/jpeg".parse::<Header>().unwrap())
                .boxed(),
            None => Response::empty(404).boxed(),
        };
    }
    let output = if path.starts_with("assets/") {
        render::stylesheet(site).map(|css| vec![css])
    } else {
        render::files(network, site, true)
    };
    let files = match output {
        Ok(files) => files,
        Err(err) => {
            eprintln!("{}: {err:#}", site.host);
            return Response::from_string(format!("{err:#}"))
                .with_status_code(500)
                .boxed();
        }
    };

    let Some(file) = files.into_iter().find(|file| file.path == path) else {
        return Response::empty(404).boxed();
    };
    let content_type = format!("Content-Type: {}; charset=utf-8", file.mime);
    Response::from_data(file.body)
        .with_header(content_type.parse::<Header>().unwrap())
        .with_header("Cache-Control: no-store".parse::<Header>().unwrap())
        .boxed()
}
