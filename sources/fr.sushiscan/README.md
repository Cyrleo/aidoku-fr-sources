# SushiScan (`fr.sushiscan`)

Extension Aidoku 0.7+ pour **SushiScan** (`https://sushiscan.net`).

## Domaine actif & Architecture

- **Domaine actif** : `https://sushiscan.net` (le domaine historique `https://sushiscan.fr` présente un certificat SSL expiré).
- **Moteur** : WordPress + thème **MangaThemesia**.
- **Protection** : Derrière Cloudflare, généralement accessible sans challenge interactif depuis HTTP standard ; toute erreur 403/503 Cloudflare remonte une erreur explicite déclenchant la WebView Aidoku.

## Endpoints & Sélecteurs CSS

- **Catalogue / Recherche / Listings** :
  `GET https://sushiscan.net/catalogue/?page={page}&title={query}&order={popular|update|latest|title|titlereverse}&status={...}&type={...}&genre[]={id}`
  - Cartes : `div.listupd div.bs div.bsx, div.listo div.bs div.bsx`
  - Page suivante : `div.pagination a.next, div.hpage a.r`
- **Fiche série** : `GET https://sushiscan.net/catalogue/{slug}/`
  - Titre : `h1.entry-title`
  - Couverture : `div.thumb img` (`data-src`, `data-lazy-src`, `abs:src`)
  - Métadonnées : `table.infotable tr`, repli `div.imptdt, div.fmed`
  - Synopsis : `div.entry-content[itemprop=description]`
  - Genres : `div.seriestugenre a, span.mgen a`
  - Chapitres / Volumes : `div#chapterlist ul li` (`span.chapternum`, `span.chapterdate` au format `d MMMM yyyy`)
- **Lecteur (Planches)** : `GET https://sushiscan.net/{chapter-slug}/`
  - Extraction prioritaire de l'objet JSON passé à `ts_reader.run(...)` (`sources[*].images`), avec repli sur `div#readerarea img`.

## En-têtes HTTP requis

- `Referer: https://sushiscan.net/`
- `Origin: https://sushiscan.net`
- `User-Agent` navigateur desktop standard (les planches hébergées sur `c1.sushiscan.net` valident le `Referer`).
