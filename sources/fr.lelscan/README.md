# Lelscan-VF (`fr.lelscan`)

Extension Aidoku 0.7+ pour **Lelscan-VF / LelscanFR** (`https://www.lelscanfr.com`).

## Domaine actif & Architecture

- **Domaine actif** : `https://www.lelscanfr.com` (`https://lelscanfr.com` redirige en 301 vers `www.lelscanfr.com` ; le domaine `lelscan-vf.cc` est injoignable / NXDOMAIN).
- **Moteur** : Laravel / thème **FuzzyDoodle** enrichi d'une grille d'accueil personnalisée (`ls-card` pour les dernières sorties).

## Endpoints & Sélecteurs CSS

- **Catalogue / Recherche / Filtres** :
  `GET https://www.lelscanfr.com/manga?title={query}&type={...}&status={en-cours|termin|en-pause}&genre[]={slug}&page={page}`
  - Cartes : `div#card-real` (`a[href]`, titre `h3.text-sm, h2.text-sm` ou `img[alt]`, couverture `img[data-src]`) — le lien `/manga/random` est ignoré.
  - Page suivante : `ul.pagination a[rel=next]` ou `ul.pagination > li:last-child:not(.pagination-disabled) a`.
- **Dernières sorties (`latest`)** : `GET https://www.lelscanfr.com/?page={page}`
  - Cartes : `section[aria-labelledby=ls-latest-title] div.ls-card` (`a.ls-title`, `a.ls-cover img`), repli sur `div#card-real`.
- **Fiche série & Chapitres** : `GET https://www.lelscanfr.com/manga/{slug}` (pagination chapitres via `?page={n}`)
  - Titre : `main h1` (nettoyage du suffixe `[Manga]` / `[Manhwa]`)
  - Couverture : `main section div.relative img`
  - Métadonnées : `main section p.flex.justify-between` (`Statut`, `Type`, `Auteur`, `Artiste`)
  - Synopsis : `#description`, repli sur `meta[name=description]`
  - Genres : `a[href*="/manga?genre="]`
  - Chapitres : `div#chapters-list > a[href]` (date relative `span.text-gray-500`, ex. `il y a 1 an`)
- **Planches** : `GET https://www.lelscanfr.com/manga/{slug}/{chapitre}`
  - Sélecteur : `img.chapter-image` — la page 1 utilise `src` (`loading="eager"`), les pages suivantes utilisent `data-src` (`lazyload`).

## En-têtes HTTP requis

- `Referer: https://www.lelscanfr.com/`
- `Origin: https://www.lelscanfr.com`
- `User-Agent` navigateur desktop standard.
