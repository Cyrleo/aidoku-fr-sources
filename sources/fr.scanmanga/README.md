# Scan-Manga (`fr.scanmanga`)

Extension Aidoku 0.7+ pour **Scan-Manga** (`https://m.scan-manga.com` / `https://www.scan-manga.com`).

## État réseau & Protections observées

- Lors de la reconnaissance réseau depuis une IP serveur/datacenter, `www.scan-manga.com`, `m.scan-manga.com` et `bqj.scan-manga.com` renvoient `HTTP 404` / Cloudflare (filtrage géographique / ASN et blocages FAI français documentés).
- Le lecteur Web utilise une requête XHR protégée par Cloudflare vers `/lel/{chapter_id}.json` nécessitant l'en-tête `X-Requested-With: XMLHttpRequest` et un contexte navigateur validé (`cf_clearance`), sans cookie sur l'appel API.
- **Contournement recommandé** : utiliser Aidoku depuis une connexion résidentielle / VPN ou déployer un léger microservice proxy sur VPS (avec résolution Playwright/Cloudflare si nécessaire) en pointant `urls` vers votre relais.

## Endpoints & Protocole lecteur

- **TOP (Populaire)** : `GET https://www.scan-manga.com/TOP-Manga-Webtoon-47.html` (`#liste_series div.image_manga a`)
- **Dernières sorties** : `GET https://m.scan-manga.com/` (`#content_news .publi a.l_manga`)
- **Recherche rapide JSON** : `GET https://bqj.scan-manga.com/search/quick.json?term={query}` (retourne `[]` ou `{"title":[{"nom_match","url","image"}]}`; couvertures sous `https://static.scan-manga.com/img/manga/{image}`).
- **Fiche & Chapitres** : `GET https://m.scan-manga.com/{id}/{slug}.html`
  - Métadonnées : `meta[itemprop=name]`, `meta[itemprop=image]`, `div[itemprop=author]`, `div.titres_desc[itemprop=description]`, `span[itemprop=genre]`, `div.titres_souspart`
  - Chapitres : `div.chapt_m` (`td.publimg a[href*=/lecture-en-ligne/]`, `td.publititle`). Les séries licenciées sans chapitre local remontent un message explicite.
- **Décodage du payload lecteur (`/lel/{id}.json`)** :
  `Base64` -> `Inflate (zlib/deflate)` -> suppression du suffixe hexadécimal `"{id:x}"` -> inversion de la chaîne -> `Base64` -> JSON `{ dN, s, v, c, p }` -> URLs `https://{dN}/{s}/{v}/{c}/{f}.{e}` (avec filtrage du placeholder `/lelsec`).

## En-têtes HTTP requis

- Sur les planches (`ImageRequestProvider`) : `Referer` réglé sur l'URL complète de la page du chapitre (`/lecture-en-ligne/...html`), sinon l'hébergeur retourne l'image placeholder `/lelsec`.
- Ne pas envoyer d'en-tête `X-Requested-With` vide sur les requêtes HTML.
