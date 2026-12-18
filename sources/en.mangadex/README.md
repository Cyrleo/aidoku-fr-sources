# en.mangadex — MangaDex (EN)

- **Domaine** : `https://mangadex.org`
- **API** : `https://api.mangadex.org` (REST v5 JSON)
- **User-Agent** : `aidoku-fr-sources/0.1` (requis pour éviter la vérification navigateur sur `api.mangadex.org`).
- **Filtrage** : `translatedLanguage[]=en`, exclusion des chapitres externes (`externalUrl != null`) ou indisponibles (`isUnavailable == true` ou `pages == 0`).
