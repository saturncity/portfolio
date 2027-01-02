```
██████╗   ██████╗  ██████╗  ████████╗ ███████╗  ██████╗  ██╗      ██╗  ██████╗
██╔══██╗ ██╔═══██╗ ██╔══██╗ ╚══██╔══╝ ██╔════╝ ██╔═══██╗ ██║      ██║ ██╔═══██╗
██████╔╝ ██║   ██║ ██████╔╝    ██║    █████╗   ██║   ██║ ██║      ██║ ██║   ██║
██╔═══╝  ██║   ██║ ██╔══██╗    ██║    ██╔══╝   ██║   ██║ ██║      ██║ ██║   ██║
██║      ╚██████╔╝ ██║  ██║    ██║    ██║      ╚██████╔╝ ███████╗ ██║ ╚██████╔╝
╚═╝       ╚═════╝  ╚═╝  ╚═╝    ╚═╝    ╚═╝       ╚═════╝  ╚══════╝ ╚═╝  ╚═════╝
```

These are my personal sites across `lenzj.me`, `lenzj.dev` and `lenzj.art`.
One Rust program builds nine independent static sites. The directory lives on
`lenzj.me`. Seven other sites use a shared placeholder. The new photography
site is a local preview while the original `lenzj.art` stays on Adobe Portfolio.

![The lenzj.me directory](docs/assets/directory.png)

## Run locally

Install [stable Rust with Cargo](https://rustup.rs/) and run these commands
from the repository root.

```sh
cargo run --locked -- dev
```

Open <http://localhost:3001>. The directory links to the other eight local
servers on ports 3002 through 3009. Refresh after editing a template or CSS.
Restart the command after changing Rust code or the site registry.

To start only one site, pass its key. Links to other local sites still use
their usual ports, so those sites need to be running to follow the links.

```sh
cargo run --locked -- dev scuba
```

## Shared footer

Every page that extends [base.html](apps/templates/base.html) gets the
[File paths footer](apps/templates/footers/footer.html) automatically.
Rust renders it once per site and marks the current destination. The file
names are labels. Links open the local ports in development and the public
domains in a build. The layout, SVG icons, fonts and
[social profiles](apps/templates/footers/profiles.html) are shared.

To change a site's colours, edit its `[sites.footer]` table in
[apps/sites.toml](apps/sites.toml). Use `#RGB` or `#RRGGBB` for the background
(`paper`), text (`ink`), secondary text (`muted`), dividers (`line`) and
highlights (`accent`). The comparison designs also use `on_accent` for text
on a solid accent background.

The footer is part of the static HTML and the site's existing stylesheet.
It needs no JavaScript or extra HTML request. Geist and Geist Mono are
served locally as fingerprinted WOFF2 files under the
[SIL Open Font License](apps/footers/fonts/OFL.txt).

## Compare footer designs

Run `cargo run --locked -- footers` and open `target/footers/index.html`.
The preview opens on [02 · Directory](apps/templates/footers/02.html).
Its two columns share a bottom row with GitHub, LinkedIn and X.com.
X links to the platform homepage. Choose a different layout, apply any
of the nine site palettes, or use the phone button to check the design
at 375 pixels. The file works offline.

Open `target/footers/desktop.html` to compare three variations on 02.
**File paths** gives each site a filename that reflects its discipline,
such as `photography.dng` and `software.rs`. **Terminal** updates
the `cd` path when you hover or tab through destinations on wider screens.
**Git graph** places each link on a branch that splits and rejoins.
The paths are labels. Each link opens its actual portfolio domain.

The first menu also includes the earlier Original, Directory and Branches
versions. Choose a site in the second menu to compare all three new
designs with the same palette and current destination.

Choose **Fit** to see the 1920 × 1080 frame with three gallery photos,
**Actual size** to inspect it at 1:1, or **Footer only** to see the
responsive layout. The comparison opens in Footer only.

The comparisons use the same palettes, fonts and icons as the sites.
Only File paths ships with the portfolio. The other designs and the
comparison controls stay in the preview.

## Photography preview

Run `cargo run --locked -- dev photography` and open <http://localhost:3009>.
The private preview has a filmstrip, a thumbnail index, an information page
and a full-size view. The photographs are local copies of a selection from
[the original portfolio](https://lenzj.art/).

![The photography preview](docs/assets/photography.png)

[The selection](apps/photography/selection.toml) defines the order, captions
and alt text. Each ID needs a thumbnail named `<id>.jpg` and a full-size image
named `<id>-large.jpg` under `apps/photography/photos/`. The first photograph
opens the gallery. After a build, you can open `dist/photography/index.html`
directly from disk. Keep `deploy = false` while the current site is live.

## Build

```sh
cargo run --locked -- build
```

Each site gets its own directory under `dist/<key>/`. To rebuild just one,
run `cargo run --locked -- build scuba`. The generator replaces the selected
output directories on each build. Keep source files under `apps/`.

Each output contains HTML, a fingerprinted stylesheet and fonts, the font
licence, a crawler policy and a sitemap for that host. Production links use
HTTPS. The pages run without JavaScript or a server-side Rust process.

## Editing a site

[apps/sites.toml](apps/sites.toml) holds the sites in display order. Each key
identifies a build directory and its Caddy route. Sites with no `parent`
are cluster roots. A child's `parent` points to the key of its root.

[apps/templates/base.html](apps/templates/base.html) provides the shared
layout and the fallback page. [apps/site.css](apps/site.css) styles the
directory and placeholders. The [photography stylesheet](apps/photography/site.css)
styles the gallery. Both receive the shared footer styles at build time.

![The default page for scuba.lenzj.me](docs/assets/site-scaffold.png)

To replace a placeholder, set `template = "scuba.html"` in the corresponding
entry and create `apps/templates/scuba.html` using MiniJinja.

```html
{% extends "base.html" %}
{% block content %}
      <p>{{ site.blurb }}</p>
      <p>My dive log goes here.</p>
{% endblock %}
```

The template receives the current `site`, the full list of `sites` and the
parent `home` for a child site. Use `{{ url(home) }}` for a link that switches
between local and production addresses.
[The directory template](apps/templates/directory.html) shows how that works.

## Checks

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Hosting on Amygdala

[GitHub Actions](.github/workflows/check.yml) runs checks on pull requests
and pushes to `main`. Deployment is explicit. From a trusted checkout with
SSH and rsync access to Amygdala, run

```sh
cargo run --locked -- deploy-targets
./deploy/publish amygdala
```

The publish script runs the Rust checks, generates a clean release at
`target/hosting/` and transfers it over SSH. Only entries with `deploy = true`
enter the package. It never uploads `dist/`, the repository or tunnel credentials.
On Amygdala, Docker Compose starts the release under `~/portfolio/releases/`
and the script checks each site's HTML, CSS, fonts, robots.txt and sitemaps before
updating `~/portfolio/current`.

- **Web** uses [Caddy](deploy/Caddyfile) to route the original Host header to
  the right site. It sets security and asset cache headers and returns 404 for
  unknown hosts. It only joins the internal Docker network.
- **Tunnel** uses a dedicated cloudflared container with outbound access.
  Neither container publishes host ports. The origin URL is `http://web:8080`.
  [Compose](deploy/compose.yaml) starts the connector once the web service
  passes its health check. Docker restarts both services after a reboot.

### First installation

The deployment account needs Docker Engine, Compose and rsync. Amygdala
uses the rootless Docker context with user lingering enabled. Check it with
`ssh amygdala 'docker info && docker compose version'`.

The connector reads a Docker secret from
`~/.config/lenzj-portfolio/tunnel.token` on the server. The parent directory
must be private to the account (mode 0700). The file is read-only, with read
access for the unprivileged container user. Never commit the token. Without
it, the script starts just the web service. For replacements, see
[Cloudflare's tunnel token instructions](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/configure-tunnels/remote-tunnel-permissions/).

The Rust package command generates both `routes.caddy` and `tunnel.yml`.
When adding a domain, also update the remotely managed tunnel's public
hostname rules to match `tunnel.yml` and point its proxied DNS record at the
tunnel. Publishing a release never changes DNS. Leave the HTTP Host header
override empty. The photography hostname is excluded from both routing tables.

### Operations

```sh
ssh amygdala 'cd ~/portfolio/current && docker compose ps'
ssh amygdala 'cd ~/portfolio/current && docker compose exec -T web sh < check-origin'
ssh amygdala 'cd ~/portfolio/current && docker compose exec -T tunnel cloudflared tunnel --metrics 127.0.0.1:2000 ready'
```

To roll back, select a previously verified directory under
`~/portfolio/releases/` on Amygdala, then run these commands from it.

```sh
docker compose up -d --wait
docker compose exec -T web sh < check-origin
ln -sfnT "$PWD" "$HOME/portfolio/current"
```

## Contributing

This is my personal site, so I'm not looking for feature work. If you spot
something broken, open an issue.

The code is readable but it isn't reusable. See the license below before you
copy anything out of it.

## License

Copyright 2026 Jason Aaren Lenz, all rights reserved. See [LICENSE](LICENSE).

You can read the code and clone it to read it. You can't use, copy, modify or
redistribute any of it, and it isn't available as training data for machine
learning models. If you want to do something with it, ask me first.
