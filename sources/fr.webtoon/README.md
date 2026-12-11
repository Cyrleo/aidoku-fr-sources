# WEBTOON FR (`fr.webtoon`)

Extension Aidoku 0.7+ pour **WEBTOON FR** (`https://www.webtoons.com/fr/`).

## Architecture & Endpoints

- **Catalogue & Classements** :
  `GET https://www.webtoons.com/fr/genres?sortOrder={MANA|LIKEIT|UPDATE}`
  - Sélecteur cartes : `a.link._genre_title_a` (filtrage client par attribut `data-genre` pour Action, Romance, Fantasy, etc.).
- **Recherche** :
  `GET https://www.webtoons.com/fr/search/originals?keyword={query}&page={page}`
  - Cartes : `ul.card_lst li a` (`p.subj`, `img`), pagination `.paginate a.pg_next`.
- **Fiche série** : `GET https://www.webtoons.com/fr/{genre}/{slug}/list?title_no={title_no}`
  - Titre `h1.subj`, auteurs `.author_area`, synopsis `p.summary`, genres `.genre`, statut `.day_info`.
- **Liste complète des épisodes (API JSON mobile)** :
  `GET https://m.webtoons.com/api/v1/webtoon/{title_no}/episodes?pageSize=99999`
  - Utilise un `User-Agent` mobile iOS et `Referer: https://m.webtoons.com/`.
- **Planches** : `GET https://www.webtoons.com{viewerLink}`
  - Images extraites de `#_imageList img._images` via `data-url`.

## En-têtes HTTP obligatoires

- Les serveurs d'images (`webtoon-phinf.pstatic.net`) renvoient `403 Forbidden` sans `Referer`. `ImageRequestProvider` injecte systématiquement `Referer: https://www.webtoons.com/` et `Origin: https://www.webtoons.com`.
