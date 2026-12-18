# Aidoku FR Sources

Dépôt complet d'extensions francophones pour **Aidoku 0.7+** (`aidoku-rs` v0.3.0), compilées en `wasm32-unknown-unknown` et empaquetées dans `public/` (`index.json`, `index.min.json`, icônes PNG 128x128 et archives `.aix`).

## Architecture du monorepo

- `Cargo.toml` : workspace Rust (édition 2024) regroupant le crate partagé et les 18 sources (13 FR + 5 EN).
- [common/](common/) : boîte à outils `no_std` factorisée (client HTTP avec gestion Cloudflare 403/503, dates françaises relatives et calendaires, thèmes WordPress MangaThemesia / Origines, Laravel FuzzyDoodle, PizzaReader, MangaDex v5, MANGA Plus Protobuf, normalisation de chapitres et métadonnées).
- `sources/{fr,en}.*` : 18 crates indépendants compilables en `.wasm` autonome avec manifeste `res/source.json`, icône `res/icon.png` (128x128 opaque), filtres/réglages, tests sur échantillons réels et documentation technique.
- [scripts/generate_icons.py](scripts/generate_icons.py) : génération déterministe des icônes PNG 128x128 (stdlib Python).
- [scripts/build_repo.sh](scripts/build_repo.sh) : compilation release de chaque source avec isolation des `.wasm` dans `target/wasm32-unknown-unknown/release/`, vérification via `aidoku verify`, puis génération de `public/` via `aidoku build`.
- [scripts/verify_repo.py](scripts/verify_repo.py) : contrôle d'intégrité complet (JSON minifié, correspondance `index.json`/`Payload/source.json`, unicité SHA-256 des 9 `main.wasm`, dimensions/opacité PNG et présence des ressources).
- `public/` : dépôt prêt à héberger (`index.min.json`, `index.json`, `icons/`, `sources/`).

## État des 10 sources francophones

| ID | Site / Domaine actif | Stack technique | État réseau & Contournements | Doc |
| :--- | :--- | :--- | :--- | :--- |
| `fr.sushiscan` | SushiScan (`https://sushiscan.net`, `.fr` SSL expiré) | WordPress MangaThemesia + `ts_reader.run` | Actif ; `Referer` requis pour les planches sur `c1.sushiscan.net` | [README](sources/fr.sushiscan/README.md) |
| `fr.mangasorigines` | Mangas-Origines (`https://mangas-origines.fr`) | WordPress `child-origines` (`admin-ajax.php`) | Cloudflare Turnstile/JS `403 cf-mitigated: challenge` sur IP datacenter ; WebView Aidoku (`cf_clearance`) requise | [README](sources/fr.mangasorigines/README.md) |
| `fr.lelscan` | Lelscan-VF (`https://www.lelscanfr.com`, `lelscan-vf.cc` NXDOMAIN) | Laravel FuzzyDoodle + grille accueil `ls-card` | Actif ; pagination chapitres et lazyload gérés | [README](sources/fr.lelscan/README.md) |
| `fr.animesama` | Anime-Sama Scans (`https://anime-sama.to`, `.fr` NXDOMAIN, `.org -> .si -> .to`) | HTML Scans + API PHP `/s2/scans/get_nb_chap_et_img.php` | Actif ; filtrage automatique des lecteurs `va` (anglais) | [README](sources/fr.animesama/README.md) |
| `fr.scanmanga` | Scan-Manga (`https://m.scan-manga.com` / `www.scan-manga.com`) | HTML + payload lecteur chiffré `/lel/{id}.json` (Base64 + Inflate) | HTTP 404 / Cloudflare sur IP datacenter ; nécessite IP résidentielle/VPN ou relais proxy VPS | [README](sources/fr.scanmanga/README.md) |
| `fr.toonaki` | Toonaki (`https://toonaki.com/fr`) | Next.js App Router + JSON-LD `CreativeWorkSeries` | Catalogue public ; lecture verrouillée (`ReaderLockedShell`) nécessitant une connexion gratuite dans la WebView Aidoku | [README](sources/fr.toonaki/README.md) |
| `fr.phenixscans` | PhenixScans (`https://phenix-scans.co`, `.com`, `phenixscans.fr`) | API REST JSON (`/api/front/*`) | `.fr`/`.co` NXDOMAIN et `.com` redirigé lors de l'audit ; URLs `baseUrl` et `apiBaseUrl` configurables dans les réglages Aidoku | [README](sources/fr.phenixscans/README.md) |
| `fr.webtoon` | WEBTOON FR (`https://www.webtoons.com/fr/` + `m.webtoons.com/api/v1`) | Catalogue HTML + API mobile épisodes | Actif ; `Referer: https://www.webtoons.com/` injecté pour `webtoon-phinf.pstatic.net` | [README](sources/fr.webtoon/README.md) |
| `fr.mangaplus` | MANGA Plus FR (`https://mangaplus.shueisha.co.jp`) | API Protobuf officielle (`prost`, `jumpg-webapi.tokyo-cdn.com`) | Actif ; filtrage FR par défaut, `Session-Token` UUID v4 et déchiffrement XOR natif (`includeEnglish`, qualité, découpe) | [README](sources/fr.mangaplus/README.md) |
| `fr.mangascantrad` | Manga-Scantrad (`https://manga-scantrad.com`) | WordPress Madara (`POST /ajax/chapters/`, `data-mst-reader-src`) | Actif en HTTP 200 ; pagination catalogue et chapitres AJAX | [README](sources/fr.mangascantrad/README.md) |
| `fr.mangadex` | MangaDex FR (`https://mangadex.org`) | API REST v5 (`api.mangadex.org`, `translatedLanguage[]=fr`) | Actif via User-Agent client (`aidoku-fr-sources/0.1`) | [README](sources/fr.mangadex/README.md) |
| `fr.fmteam` | FMTeam (`https://fmteam.fr`) | PizzaReader JSON API (`/api/comics`, `/api/read/...`) | Actif en HTTP 200 ; `Referer` requis | [README](sources/fr.fmteam/README.md) |
| `fr.astralmanga` | Astral Manga (`https://astral-manga.fr`) | Next.js SSR HTML (`/catalog`, `/manga/<uuid>`) | Actif en HTTP 200 ; CDN `cdn.astral-manga.fr` | [README](sources/fr.astralmanga/README.md) |

## État des 5 sources anglophones (EN)

| ID | Site / Domaine actif | Stack technique | État réseau & Contournements | Doc |
| :--- | :--- | :--- | :--- | :--- |
| `en.mangadex` | MangaDex (`https://mangadex.org`) | API REST v5 (`api.mangadex.org`, `translatedLanguage[]=en`) | Actif via User-Agent client (`aidoku-fr-sources/0.1`) | [README](sources/en.mangadex/README.md) |
| `en.mangaplus` | MANGA Plus (`https://mangaplus.shueisha.co.jp`) | API Protobuf officielle (`common::themes::mangaplus`) | Actif ; filtrage `Language::English` et déchiffrement XOR | [README](sources/en.mangaplus/README.md) |
| `en.weebcentral` | Weeb Central (`https://weebcentral.com`) | HTMX HTML (`/search/data`, `/full-chapter-list`, `/images`) | Actif en HTTP 200 avec `User-Agent` desktop | [README](sources/en.weebcentral/README.md) |
| `en.atsumaru` | Atsumaru (`https://atsu.moe`) | Typesense + JSON API (`/collections/manga/documents/search`, `/api/manga/page`, `/api/read/chapter`) | Actif en HTTP 200 | [README](sources/en.atsumaru/README.md) |
| `en.mangakatana` | MangaKatana (`https://mangakatana.com`) | HTML + tableau JS `thzq` | Actif en HTTP 200 | [README](sources/en.mangakatana/README.md) |

## Audit de faisabilité — Sites non intégrés (AID-007)

- **Fermés / injoignables (3)** : `Comick` (`api.comick.io` / `api.comick.fun` HTTP 000), `Bato.to` (`bato.to` / `xbato.com` redirigés vers `coda-cj.jp/closed.html`), `MangaKawaii` (`mangakawaii.io` HTTP 410 sans nouvelle URL).
- **Bloqués par challenge Cloudflare (6)** : `MangaDot` (`mangadot.net`), `MangaFire` (`mangafire.to`), `Comix` (`comix.to`), `JapScan` (`japscan.foo`), `ToonFR` (`toonfr.com`), `Raijin Scans` (`aniverse.fr/manga`).
- **Plateformes légales payantes / DRM / SPA (3)** : `Mangas.io` (abonnement requis), `ONO` (`ono.live` SPA/freemium), `Manga Nova` (`manga-nova.com` abonnement/freemium).

## Prérequis, tests et compilation

Outils requis : `rustup` (cible `wasm32-unknown-unknown`), `cargo`, linker C natif pour les tests, `aidoku-cli` (compilation `https://github.com/Aidoku/aidoku-rs`) et `python3`.

```bash
# Tests unitaires et d'intégration sur l'ensemble du workspace
cargo test --workspace

# Analyse statique stricte et vérification WASM
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace --target wasm32-unknown-unknown

# Build complet des 9 .aix, validation aidoku verify + génération de public/
./scripts/build_repo.sh

# Vérification d'intégrité indépendante du dossier public/
python3 scripts/verify_repo.py
```

Note technique : dans un workspace Cargo multi-membres, `aidoku package` copie le premier `.wasm` présent dans `target/wasm32-unknown-unknown/release/`. Le script `scripts/build_repo.sh` purge les `.wasm` entre chaque paquet et vérifie l'unicité exacte de chaque binaire généré.

## Test immédiat en local sur iPhone (Wi-Fi)

1. Démarrer un serveur HTTP statique dans le répertoire `public/` sur toutes les interfaces réseau :

```bash
python3 -m http.server 8080 --bind 0.0.0.0 --directory public
```

2. Identifier l'adresse IP locale de la machine (sur le même réseau Wi-Fi que l'iPhone) :

```bash
hostname -I
```

3. Dans l'application **Aidoku** sur iPhone : ouvrir **Réglages > Listes de sources > +** (*Settings > Source Lists > +*) et saisir :

```text
http://<IP_LOCALE>:8080/index.min.json
```

Les 9 sources apparaissent alors sous l'intitulé **Aidoku FR Sources**.

## Déploiement permanent

### Option 1 : GitHub Pages

Créer `.github/workflows/pages.yml` pour publier directement le dossier `public/` à chaque push sur `main` :

```yaml
name: Deploy Aidoku Repository
on:
  push:
    branches: ["main"]
permissions:
  contents: read
  pages: write
  id-token: write
jobs:
  deploy:
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/configure-pages@v5
      - uses: actions/upload-pages-artifact@v3
        with:
          path: public
      - id: deployment
        uses: actions/deploy-pages@v4
```

URL à ajouter dans Aidoku : `https://<utilisateur>.github.io/<depot>/index.min.json`.

### Option 2 : VPS Docker + Nginx (avec HTTPS recommandé)

Exemple minimal de fichier `nginx.conf` (à placer derrière un reverse proxy TLS comme Caddy ou Nginx + Certbot, iOS privilégiant HTTPS) :

```nginx
server {
    listen 80;
    root /usr/share/nginx/html;
    add_header Access-Control-Allow-Origin "*" always;

    types {
        application/json json;
        application/zip aix;
        image/png png;
    }

    location / {
        try_files $uri =404;
    }
}
```

Et le `docker-compose.yml` associé :

```yaml
services:
  aidoku-repo:
    image: nginx:alpine
    restart: unless-stopped
    ports:
      - "127.0.0.1:8080:80"
    volumes:
      - ./public:/usr/share/nginx/html:ro
      - ./nginx.conf:/etc/nginx/conf.d/default.conf:ro
```

## Contournements réseau et proxy VPS (Scan-Manga, PhenixScans, Toonaki)

- **PhenixScans** : lors de changements de domaine (`.fr`, `.co`, `.com`), ouvrez **Réglages de la source** dans Aidoku et mettez à jour `baseUrl` et `apiBaseUrl` sans recompiler l'extension.
- **Mangas-Origines & Toonaki** : en cas d'erreur Cloudflare (403) ou de chapitre verrouillé (`ReaderLockedShell`), ouvrez la source dans la WebView Aidoku pour valider le défi Turnstile ou vous connecter avec votre compte gratuit.
- **Scan-Manga** : si votre FAI ou hébergeur bloque `scan-manga.com` (404 / Cloudflare), utilisez un VPN ou hébergez un reverse proxy léger sur un VPS/résidentiel (avec relais FlareSolverr/Playwright sur `/lel/{id}.json` protégé par jeton) puis renseignez votre domaine miroir dans `sources/fr.scanmanga/res/source.json` avant de relancer `./scripts/build_repo.sh`.
