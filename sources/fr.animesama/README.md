# Anime-Sama Scans (`fr.animesama`)

Extension Aidoku 0.7+ pour la section **Scans** d'**Anime-Sama** (`https://anime-sama.to`).

## Domaine actif & Redirections

- **Domaine actif** : `https://anime-sama.to`.
- **Redirections observées** : `anime-sama.fr` est injoignable (NXDOMAIN) ; `anime-sama.org` -> 302 `anime-sama.si` -> 302 `https://anime-sama.to`.

## Endpoints & Sélecteurs

- **Catalogue / Recherche Scans** :
  `GET https://anime-sama.to/catalogue/?type[]=Scans&search={query}&genre[]={genre}&page={page}`
  - Cartes : `div#list_catalog > div.as-carte` (`.as-carte-titre`, `img`)
  - Page suivante : `#list_pagination .pagi-actuelle + a`
- **Derniers ajouts Scans** : `GET https://anime-sama.to/`
  - Cartes : `div#containerAjoutsScans > div.as-carte` (`data-url`, `data-nom`, `img`)
- **Fiche série** : `GET https://anime-sama.to/catalogue/{slug}/`
  - Titre `h1#titreOeuvre`, couverture `.oe-affiche img`, synopsis `p#synopsisText`, genres `.genre-pill`, infos `dl.oe-infos dt/dd`.
  - Panneaux Scans extraits des appels JS `panneauScan("libellé", "chemin")` (en ignorant les versions anglaises `va`).
- **Chapitres & Planches** :
  - Sous-page scan : `GET https://anime-sama.to/catalogue/{slug}/{rel_path}/` (`#titreOeuvre`, `resetListe()`, `creerListe(debut, fin)`, `newSP(...)`)
  - Compteur d'images JSON : `GET https://anime-sama.to/s2/scans/get_nb_chap_et_img.php?oeuvre={oeuvre}` (`{ "1": 55, "2": 23, ... }`)
  - URLs des planches : `https://anime-sama.to/s2/scans/{oeuvre_encodée}/{chapitre_id}/{1..count}.jpg`

## En-têtes HTTP requis

- `Referer: https://anime-sama.to/`
- `Origin: https://anime-sama.to`
- `Accept-Language: fr-FR,fr;q=0.9`
