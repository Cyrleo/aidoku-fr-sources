# PhenixScans (`fr.phenixscans`)

Extension Aidoku 0.7+ pour **PhenixScans**.

## État du domaine & Configuration dynamique

- **Instabilité réseau observée** : lors de la reconnaissance réseau, `phenixscans.fr` et `phenix-scans.co` ne résolvaient pas en DNS (`NXDOMAIN`) et `phenix-scans.com` renvoyait une page de redirection publicitaire sur OpenResty.
- **Contournement intégré** : l'extension expose `baseUrl` et `apiBaseUrl` dans **Paramètres de la source** (`res/settings.json`), lus via `defaults_get`. Dès qu'un nouveau domaine/miroir PhenixScans est actif, il suffit de mettre à jour ces deux champs dans Aidoku sans recompiler le `.aix`.

## API JSON REST

- **Populaires** : `GET {apiBaseUrl}/front/homepage?section=top`
- **Dernières sorties** : `GET {apiBaseUrl}/front/homepage?page={page}&section=latest&limit=12`
- **Recherche** : `GET {apiBaseUrl}/front/manga/search?query={query}`
- **Catalogue filtré** : `GET {apiBaseUrl}/front/manga?sort={updatedAt|popular|title}&status={...}&type={...}&limit=18&page={page}`
- **Détails & Chapitres** : `GET {apiBaseUrl}/front/manga/{slug}` (exclusion automatique des chapitres payants `price > 0`, parsing ISO-8601 de `createdAt`).
- **Planches** : `GET {apiBaseUrl}/front/manga/{slug}/chapter/{number}`.

## En-têtes HTTP requis

- `Accept: application/json, text/plain, */*`
- `Referer: {baseUrl}/` et `Origin: {baseUrl}`.
