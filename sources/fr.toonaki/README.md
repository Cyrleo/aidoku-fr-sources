# Toonaki (`fr.toonaki`)

Extension Aidoku 0.7+ pour **Toonaki** (`https://toonaki.com/fr`).

## Architecture & Authentification lecteur

- **Framework** : Next.js App Router (hébergé sur Vercel) avec données structurées JSON-LD `CreativeWorkSeries`.
- **Gate lecteur (`ReaderLockedShell`)** : les chapitres exigent une session utilisateur (compte gratuit Google ou email) pour déverrouiller les planches. Lorsqu'une page chapitre retourne `ReaderLockedShell` sans image de planche, l'extension lève un message explicite invitant à ouvrir `https://toonaki.com/fr` dans la WebView Aidoku pour se connecter puis réessayer.

## Endpoints & Sélecteurs

- **Listings & Filtres** :
  - Populaires : `GET https://toonaki.com/fr/tops`
  - Dernières sorties : `GET https://toonaki.com/fr/updates`
  - Recherche : `GET https://toonaki.com/fr/search?q={query}`
  - Genre / Origine : `GET https://toonaki.com/fr/genre/{genre}` et `GET https://toonaki.com/fr/origine/{origine}`
  - Cartes : liens `a[href^="/fr/"]` respectant le format `/fr/{slug}-{id}` (exclusion des blogs, genres et chapitres).
- **Fiche série & Chapitres** : `GET https://toonaki.com/fr/{slug}-{id}`
  - Métadonnées extraites du bloc `<script type="application/ld+json">` de type `CreativeWorkSeries` (`name`, `alternateName`, `description`, `image`, `genre`).
  - Chapitres : liens `a[href^="/fr/{slug}-{id}/"]` (numéro numérique + date relative française `il y a 1 jour`).
- **Planches** : `GET https://toonaki.com/fr/{slug}-{id}/{chapitre}`
  - Filtrage des `main img` excluant avatars (`avatar_`), bannières (`banner_`), couvertures (`cover_`) et logos (`Logo-`).

## En-têtes HTTP requis

- `Referer: https://toonaki.com/`
- `Origin: https://toonaki.com`
- `Accept-Language: fr-FR,fr;q=0.9`
