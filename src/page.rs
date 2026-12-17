use worker::{Response, Result};

use crate::{element::Element, tag, BASE_URL, DESCRIPTION, PHOTO_FAVICON, PHOTO_FAVICON_APPLE};

pub const HTTP_STATUS_MESSAGES: &[(u16, &str)] = &[
    // 1xx Informational
    (100, "Continue"),
    (101, "Switching Protocols"),
    (102, "Processing"),
    (103, "Early Hints"),
    // 2xx Success
    (200, "OK"),
    (201, "Created"),
    (202, "Accepted"),
    (203, "Non-Authoritative Information"),
    (204, "No Content"),
    (205, "Reset Content"),
    (206, "Partial Content"),
    (207, "Multi-Status"),
    (208, "Already Reported"),
    (226, "IM Used"),
    // 3xx Redirection
    (300, "Multiple Choices"),
    (301, "Moved Permanently"),
    (302, "Found"),
    (303, "See Other"),
    (304, "Not Modified"),
    (305, "Use Proxy"),
    (307, "Temporary Redirect"),
    (308, "Permanent Redirect"),
    // 4xx Client Errors
    (400, "Bad Request"),
    (401, "Unauthorized"),
    (402, "Payment Required"),
    (403, "Forbidden"),
    (404, "Not Found"),
    (405, "Method Not Allowed"),
    (406, "Not Acceptable"),
    (407, "Proxy Authentication Required"),
    (408, "Request Timeout"),
    (409, "Conflict"),
    (410, "Gone"),
    (411, "Length Required"),
    (412, "Precondition Failed"),
    (413, "Content Too Large"),
    (414, "URI Too Long"),
    (415, "Unsupported Media Type"),
    (416, "Range Not Satisfiable"),
    (417, "Expectation Failed"),
    (418, "I'm a Teapot"),
    (421, "Misdirected Request"),
    (422, "Unprocessable Content"),
    (423, "Locked"),
    (424, "Failed Dependency"),
    (425, "Too Early"),
    (426, "Upgrade Required"),
    (428, "Precondition Required"),
    (429, "Too Many Requests"),
    (431, "Request Header Fields Too Large"),
    (451, "Unavailable For Legal Reasons"),
    // 5xx Server Errors
    (500, "Internal Server Error"),
    (501, "Not Implemented"),
    (502, "Bad Gateway"),
    (503, "Service Unavailable"),
    (504, "Gateway Timeout"),
    (505, "HTTP Version Not Supported"),
    (506, "Variant Also Negotiates"),
    (507, "Insufficient Storage"),
    (508, "Loop Detected"),
    (510, "Not Extended"),
    (511, "Network Authentication Required"),
];

pub fn status_message(code: u16) -> &'static str {
    HTTP_STATUS_MESSAGES
        .iter()
        .find(|(status, _)| *status == code)
        .map(|(_, message)| *message)
        .unwrap_or("Unknown Status")
}

pub fn page_error(
    url: impl Into<String>,
    status: u16,
    message: impl Into<String>,
) -> Result<Response> {
    let url = url.into();
    let title = format!("Error {} {}", status, status_message(status));
    page(
        // convert to error message
        Some(title.clone()),
        // escape this
        Some(url.clone()),
        vec![
            tag!("h2", [title]),
            tag!("p", [message.into()]),
            tag!("p", [url]),
        ],
    )
}

pub fn page(
    title: Option<impl Into<String>>,
    url: Option<impl Into<String>>,
    children: Vec<Element>,
) -> Result<Response> {
    let title = title
        .map(|f| format!("{} - ", f.into()))
        .unwrap_or_default()
        + "Seth Cooper";
    let url = BASE_URL.to_string() + &url.map(|f| format!("{} - ", f.into())).unwrap_or_default();
    let mut html = String::with_capacity(256);
    tag!("html", { "lang": "en" }, [
        tag!("head", [
            // page config
            tag!("meta", { "charset": "utf-8" }),
            tag!("meta", { "name": "viewport", "content": "width=device-width, initial-scale=1" }),
            tag!("link", { "rel": "canonical", "href": &url }),
            tag!("link", {
                "rel": "icon",
                "type": "image/png",
                "sizes": "32x32",
                "href": PHOTO_FAVICON,
            }),
            tag!("link", {
                "rel": "apple-touch-icon",
                "sizes": "180x180",
                "href": PHOTO_FAVICON_APPLE,
            }),
            // social sharing
            tag!("title", [ title.clone() ]),
            tag!("meta", { "name": "description", "content": DESCRIPTION }),
            tag!("meta", { "property": "og:title", "content": &title }),
            tag!("meta", { "property": "og:description", "content": DESCRIPTION }),
            tag!("meta", { "property": "og:url", "content": &url }),
            tag!("meta", { "property": "og:type", "content": "website" }),
            // stylesheets
            tag!("link", { "rel": "stylesheet", "href": "/css/normalize.css" }),
            tag!("link", { "rel": "stylesheet", "href": "/css/skeleton.css" }),
            tag!("link", { "rel": "stylesheet", "href": "/css/style.css" }),
        ]),
        tag!("body", [
            tag!("div", { "id": "entry" }, [
                tag!("h1", [ "Seth Cooper" ]),
                tag!("div", { "class": "row" }, [
                    tag!("div", { "id": "links", "class": "two-thirds offset-by-two column" }, [
                        tag!("a", { "href": "/" }, [ "Home" ]),
                        tag!("a", { "href": "/resume" }, [ "Resume" ]),
                        tag!("a", { "href": "/projects" }, [ "Projects" ]),
                        tag!("a", { "href": "/apps" }, [ "Apps" ]),
                    ]),
                ]),
                tag!("hr"),
                children,
                tag!("hr"),
                tag!("div", { "id": "footer" }, [
                    tag!("a", { "onclick": "Theme.setTheme(Theme.nextTheme(Theme.getTheme()))" }, ["Change Theme"]),
                    tag!("p", [ "Site built by Seth Cooper" ]),
                ]),
            ]),
            tag!("script", { "src": "/js/theme.js" }),
        ]),
    ])
    .to_html(&mut html);
    Response::from_html(html)
}
