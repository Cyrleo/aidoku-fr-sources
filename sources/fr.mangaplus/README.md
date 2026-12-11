# MANGA Plus FR (`fr.mangaplus`)

Extension Aidoku 0.7+ pour **MANGA Plus by SHUEISHA** (`https://mangaplus.shueisha.co.jp`), configurée en français par défaut.

## Architecture & API Protobuf

- **API Web officielle** : `https://jumpg-webapi.tokyo-cdn.com/api` (réponses binaires `application/x-protobuf` décodées via `prost` en `no_std`).
- **Filtrage langue** : les titres sont filtrés par défaut sur `Language::French` (`2`). Le paramètre `includeEnglish` dans `res/settings.json` permet d'inclure également les séries anglaises si désiré.
- **Endpoints utilisés** :
  - Catalogue complet : `GET /title_list/all_v3?type=serializing&lang=eng&clang=eng`
  - Dernières sorties : `GET /web/web_homeV4?lang=eng&clang=eng`
  - Classement : `GET /title_list/rankingV2?lang=eng&type=hottest&clang=eng`
  - Fiche & chapitres : `GET /title_detailV3?title_id={id}&clang=eng` (les chapitres expirés sans `sub_title` sont filtrés).
  - Lecteur : `GET /manga_viewer_v3?chapter_id={id}&split={yes|no}&img_quality={high|super_high|low}&clang=eng`

## Déchiffrement XOR & En-têtes requis

- Toutes les requêtes API doivent envoyer un en-tête `Session-Token` (UUID v4) ainsi que `Origin: https://mangaplus.shueisha.co.jp` et `Referer: https://mangaplus.shueisha.co.jp/` (sans `Session-Token`, l'API renvoie un `ErrorResult` « Account Banned »).
- `ImageRequestProvider` transmet `Plus-Vw-Token` (issu de `MangaViewer.view_token`) et `Referer`.
- `PageImageProcessor` déchiffre chaque planche chiffrée par XOR cyclique avec la clé hexadécimale `MangaPage.encryption_key`.
