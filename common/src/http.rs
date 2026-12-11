//! Isolated Aidoku HTTP/HTML request adapter.

use crate::cloudflare::{classify_response, failure_to_aidoku_error};
use crate::constants::{
    DEFAULT_ACCEPT_HTML, DEFAULT_ACCEPT_JSON, DESKTOP_USER_AGENT, FRENCH_ACCEPT_LANGUAGE,
    HTTP_FORBIDDEN, HTTP_SERVICE_UNAVAILABLE,
};
use aidoku::{
    Result,
    alloc::{String, string::ToString},
    imports::{
        html::Document,
        net::{Request, Response},
    },
};
use serde::de::DeserializeOwned;

const BODY_PREVIEW_BYTES: usize = 2048;

/// Builds a GET request with standard desktop headers and optional Referer.
pub fn get_request(url: &str, referer: Option<&str>) -> Result<Request> {
    let mut req = Request::get(url)?
        .header("User-Agent", DESKTOP_USER_AGENT)
        .header("Accept", DEFAULT_ACCEPT_HTML)
        .header("Accept-Language", FRENCH_ACCEPT_LANGUAGE);
    if let Some(ref_url) = referer
        && !ref_url.is_empty()
    {
        req.set_header("Referer", ref_url);
    }
    Ok(req)
}

/// Builds an XHR form POST request with optional Referer.
pub fn post_form_request(url: &str, body: &str, referer: Option<&str>) -> Result<Request> {
    let mut req = Request::post(url)?
        .header("User-Agent", DESKTOP_USER_AGENT)
        .header("Accept", DEFAULT_ACCEPT_JSON)
        .header("Accept-Language", FRENCH_ACCEPT_LANGUAGE)
        .header(
            "Content-Type",
            "application/x-www-form-urlencoded; charset=UTF-8",
        )
        .header("X-Requested-With", "XMLHttpRequest")
        .body(body.as_bytes());
    if let Some(ref_url) = referer
        && !ref_url.is_empty()
    {
        req.set_header("Referer", ref_url);
    }
    Ok(req)
}

/// Validates an HTTP [Response], translating 403/503 Cloudflare challenges and HTTP errors.
pub fn ensure_ok(response: &Response, site_name: &str) -> Result<()> {
    let status = response.status_code();
    let cf_mitigated = response.get_header("cf-mitigated");
    let server = response.get_header("server");

    let preview = if status == HTTP_FORBIDDEN || status == HTTP_SERVICE_UNAVAILABLE {
        response.get_data().ok().map(|bytes| {
            let end = bytes.len().min(BODY_PREVIEW_BYTES);
            String::from_utf8_lossy(&bytes[..end]).to_string()
        })
    } else {
        None
    };

    if let Some(failure) = classify_response(
        status,
        cf_mitigated.as_deref(),
        server.as_deref(),
        preview.as_deref(),
    ) {
        return Err(failure_to_aidoku_error(failure, site_name));
    }
    Ok(())
}

/// Sends a request and validates the HTTP status before returning the [Response].
pub fn send_checked(request: Request, site_name: &str) -> Result<Response> {
    let response = request.send()?;
    ensure_ok(&response, site_name)?;
    Ok(response)
}

/// Sends a request, checks status, and parses the body as an HTML [Document].
pub fn send_html(request: Request, site_name: &str) -> Result<Document> {
    let response = send_checked(request, site_name)?;
    Ok(response.get_html()?)
}

/// Sends a request, checks status, and reads the response body as UTF-8 text.
pub fn send_string(request: Request, site_name: &str) -> Result<String> {
    let response = send_checked(request, site_name)?;
    response.get_string()
}

/// Sends a request, checks status, and deserializes the JSON body.
pub fn send_json<T: DeserializeOwned>(request: Request, site_name: &str) -> Result<T> {
    let response = send_checked(request, site_name)?;
    response.get_json_owned()
}

/// Builds an image request with mandatory Referer, User-Agent, and optional Origin headers.
pub fn image_request(url: &str, referer: &str, origin: Option<&str>) -> Result<Request> {
    let mut req = Request::get(url)?
        .header("User-Agent", DESKTOP_USER_AGENT)
        .header("Accept", "image/avif,image/webp,image/apng,image/*,*/*;q=0.8")
        .header("Accept-Language", FRENCH_ACCEPT_LANGUAGE);
    if !referer.is_empty() {
        req.set_header("Referer", referer);
    }
    if let Some(orig) = origin
        && !orig.is_empty()
    {
        req.set_header("Origin", orig);
    }
    Ok(req)
}
