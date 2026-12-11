# Mangas-Origines (`fr.mangasorigines`)

Extension Aidoku 0.7+ pour **Mangas-Origines** (`https://mangas-origines.fr`).

## Domaine actif & Protection Cloudflare

- **Domaine actif** : `https://mangas-origines.fr`.
- **Protection** : Protégé par Cloudflare avec défi JS/Turnstile (`HTTP 403`, `cf-mitigated: challenge`) depuis les plages IP datacenter. Tous les appels HTTP passent par `common::http::ensure_ok` afin de remonter une erreur Cloudflare explicite invitant l'utilisateur à résoudre le défi dans la WebView native d'Aidoku (réutilisation du cookie `cf_clearance`).

## Endpoints & Sélecteurs CSS

Le site utilise le thème WordPress `child-origines` (dérivé de Madara) :

- **Catalogue / Recherche / Listings** :
  `POST https://mangas-origines.fr/wp-admin/admin-ajax.php`
  - Payload URL-encodé : `action=madara_child_catalogue&s=...&genres=...&statut=...&note=0&origine=...&tri=...&chmin=0&chmax=0&page={page}&auteur=&artiste=&annee=`
  - Réponse JSON : `{ "success": true, "data": { "html": "...", "more": true|false } }`
  - Cartes dans `data.html` : `a.ori-card`, titre `span.ori-card-title`, couverture `img` (`data-src`, `abs:src`).
- **Fiche série** : `GET https://mangas-origines.fr/oeuvre/{slug}/` (supporte aussi les anciens liens `/catalogues/{slug}/`)
  - Titre : `h1.ori-sr-title`
  - Couverture : `div.ori-sr-cover img`
  - Métadonnées : `div.ori-sr-infos dt` + `dd` (`Auteur`, `Dessin`, `Statut`, `Type`, `Nom alternatif`)
  - Synopsis : `div.ori-sr-syn-texte p`
  - Genres : `div.ori-sr-genres a.ori-sr-genre`
- **Liste des chapitres** : `POST https://mangas-origines.fr/oeuvre/{slug}/ajax/chapters/`
  - Lignes : `div.ori-chl-row`, lien `a.ori-chl-corps`, nom `span.ori-chl-nom`, date `span.ori-chl-date[title]` (`8 Août 2026` ou `8 Août` sans année).
- **Planches** : `GET https://mangas-origines.fr/oeuvre/{slug}/{chapitre}/?style=list`
  - Images : `div.reading-content img.wp-manga-chapter-img` (`data-src`, `abs:src`).

## En-têtes HTTP requis

- `Referer: https://mangas-origines.fr/`
- `Origin: https://mangas-origines.fr`
- `X-Requested-With: XMLHttpRequest` sur les requêtes `admin-ajax.php` et `ajax/chapters/`.
