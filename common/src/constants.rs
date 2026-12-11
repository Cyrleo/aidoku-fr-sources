//! Shared HTTP and parsing constants across French Aidoku sources.

/// Desktop Chrome User-Agent used for standard web and API requests.
pub const DESKTOP_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// Mobile Safari User-Agent used for mobile endpoints (e.g. m.webtoons.com).
pub const MOBILE_USER_AGENT: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1";

/// French Accept-Language header.
pub const FRENCH_ACCEPT_LANGUAGE: &str = "fr-FR,fr;q=0.9,en-US;q=0.8,en;q=0.7";

/// Default Accept header for HTML document requests.
pub const DEFAULT_ACCEPT_HTML: &str =
    "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";

/// Default Accept header for JSON/XHR API requests.
pub const DEFAULT_ACCEPT_JSON: &str = "application/json, text/plain, */*";

/// HTTP status code: Forbidden.
pub const HTTP_FORBIDDEN: i32 = 403;

/// HTTP status code: Not Found.
pub const HTTP_NOT_FOUND: i32 = 404;

/// HTTP status code: Too Many Requests.
pub const HTTP_TOO_MANY_REQUESTS: i32 = 429;

/// HTTP status code: Service Unavailable.
pub const HTTP_SERVICE_UNAVAILABLE: i32 = 503;
