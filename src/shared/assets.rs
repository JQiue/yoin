use axum::{
  body::Body,
  http::{HeaderMap, Response, StatusCode, header},
  response::IntoResponse,
};

pub async fn handle_client_js(headers: HeaderMap) -> impl IntoResponse {
  let js = include_str!("../../ui/dist/client/client.js");

  #[cfg(debug_assertions)]
  let (etag, cache_ctrl): (Option<&str>, &str) = (None, "no-store, must-revalidate");

  #[cfg(not(debug_assertions))]
  let (etag, cache_ctrl) = (
    Some(concat!("\"", env!("CARGO_PKG_VERSION"), "\"")),
    "no-cache",
  );

  if let Some(current_etag) = etag
    && let Some(if_none_match) = headers.get(header::IF_NONE_MATCH)
    && if_none_match == current_etag
  {
    return StatusCode::NOT_MODIFIED.into_response();
  }

  let mut builder = Response::builder()
    .header(header::CONTENT_TYPE, "application/javascript")
    .header(header::CACHE_CONTROL, cache_ctrl);

  if let Some(current_etag) = etag {
    builder = builder.header(header::ETAG, current_etag);
  }

  builder.body(Body::from(js)).unwrap().into_response()
}

const ADMIN_PAGE: &str = r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Yoin Admin</title>
    <script>
      document.documentElement.lang =
        (navigator.language || "").toLowerCase().startsWith("zh") ? "zh-CN" : "en";
    </script>
    <style>
      html,
      body {
        margin: 0;
      }
      html {
        background: #f5f5f4;
      }
      @media (prefers-color-scheme: dark) {
        html {
          background: #18181b;
        }
      }
    </style>
  </head>
  <body>
    <div id="yoin-admin"></div>
    <script src="/static/admin.js"></script>
    <script>
      new YoinAdmin({ containerId: "yoin-admin" });
    </script>
  </body>
</html>
"#;

pub async fn handle_admin_page() -> impl IntoResponse {
  #[cfg(debug_assertions)]
  let cache_ctrl = "no-store, must-revalidate";

  #[cfg(not(debug_assertions))]
  let cache_ctrl = "no-cache";

  Response::builder()
    .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
    .header(header::CACHE_CONTROL, cache_ctrl)
    .body(Body::from(ADMIN_PAGE))
    .unwrap()
    .into_response()
}

pub async fn handle_admin_js(headers: HeaderMap) -> impl IntoResponse {
  let js = include_str!("../../ui/dist/admin/admin.js");

  #[cfg(debug_assertions)]
  let (etag, cache_ctrl): (Option<&str>, &str) = (None, "no-store, must-revalidate");

  #[cfg(not(debug_assertions))]
  let (etag, cache_ctrl) = (
    Some(concat!("\"", env!("CARGO_PKG_VERSION"), "\"")),
    "no-cache",
  );

  if let Some(current_etag) = etag
    && let Some(if_none_match) = headers.get(header::IF_NONE_MATCH)
    && if_none_match == current_etag
  {
    return StatusCode::NOT_MODIFIED.into_response();
  }

  let mut builder = Response::builder()
    .header(header::CONTENT_TYPE, "application/javascript")
    .header(header::CACHE_CONTROL, cache_ctrl);

  if let Some(current_etag) = etag {
    builder = builder.header(header::ETAG, current_etag);
  }

  builder.body(Body::from(js)).unwrap().into_response()
}
