# Manga-Scantrad (`fr.mangascantrad`)

Extension Aidoku 0.7+ pour **Manga-Scantrad** (`https://manga-scantrad.com`).

## Domaine actif & Architecture

- **Domaine actif** : `https://manga-scantrad.com` (`www.manga-scantrad.com` redirige en 301 vers `https://manga-scantrad.com/`).
- **Moteur** : WordPress + thème **Madara**.

## Endpoints & Sélecteurs CSS

- **Catalogue / Tri / Genres** :
  - `GET https://manga-scantrad.com/manga/[page/{page}/]?m_orderby={latest|views|new-manga|rating|alphabet}`
  - Genre : `GET https://manga-scantrad.com/manga-genre/{genre}/[page/{page}/]?m_orderby={...}`
  - Cartes : `div.page-item-detail` (exclusion de `/manga/feed/`).
- **Recherche** :
  - `GET https://manga-scantrad.com/[page/{page}/]?s={query}&post_type=wp-manga`
  - Cartes : `div.c-tabs-item__content`.
- **Fiche série & Chapitres** :
  - `GET https://manga-scantrad.com/manga/{slug}/` (`div.post-title h1`, `div.summary_image img`, `div.post-content_item`, `div.summary__content`, `div.genres-content a`).
  - Chapitres via AJAX Madara : `POST https://manga-scantrad.com/manga/{slug}/ajax/chapters/` (`li.wp-manga-chapter`, date dans `span.chapter-release-date a[title]` ou `span.chapter-release-date`).
- **Planches** :
  - `GET https://manga-scantrad.com/manga/{slug}/{chapitre}/?style=list`
  - Images : `div.reading-content img.wp-manga-chapter-img` (attribut prioritaire `data-mst-reader-src`, puis `data-src` / `src`).

## En-têtes HTTP requis

- `Referer: https://manga-scantrad.com/` et `Origin: https://manga-scantrad.com`.
- `X-Requested-With: XMLHttpRequest` sur `POST /ajax/chapters/`.
