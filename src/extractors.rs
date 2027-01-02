use std::convert::Infallible;

use axum::{
    Form, Json,
    extract::{FromRequest, FromRequestParts, Request},
    http::{StatusCode, header::CONTENT_TYPE, request::Parts},
    response::{IntoResponse, Response},
};
use serde::de::DeserializeOwned;

#[derive(Debug, PartialEq, Eq)]
pub struct FormOrJson<T>(pub T);

impl<S, T> FromRequest<S> for FormOrJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
    Json<T>: FromRequest<S>,
    Form<T>: FromRequest<S>,
    <Json<T> as FromRequest<S>>::Rejection: IntoResponse,
    <Form<T> as FromRequest<S>>::Rejection: IntoResponse,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let content_type = req
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");

        if content_type.starts_with("application/json") {
            let Json(payload) = Json::<T>::from_request(req, state)
                .await
                .map_err(IntoResponse::into_response)?;
            Ok(Self(payload))
        } else if content_type.starts_with("application/x-www-form-urlencoded") {
            let Form(payload) = Form::<T>::from_request(req, state)
                .await
                .map_err(IntoResponse::into_response)?;
            Ok(Self(payload))
        } else {
            Err((
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Expected `application/json` or `application/x-www-form-urlencoded`",
            )
                .into_response())
        }
    }
}

pub struct HxRequest(pub bool);

impl<S> FromRequestParts<S> for HxRequest
where
    S: Send + Sync,
{
    type Rejection = Infallible;
    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let is_htmx = parts.headers.get("HX-Request").is_some_and(|v| v == "true");
        Ok(Self(is_htmx))
    }
}

#[cfg(test)] // these tests are made by chatgpt
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, header::CONTENT_TYPE},
    };
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct TestPayload {
        link: String,
        slug: String,
    }

    async fn extract_form_or_json(
        request: Request<Body>,
    ) -> Result<FormOrJson<TestPayload>, Response> {
        FormOrJson::<TestPayload>::from_request(request, &()).await
    }

    #[tokio::test]
    async fn accepts_json() {
        let request = Request::builder()
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                r#"{"link":"https://example.com","slug":"example"}"#,
            ))
            .unwrap();

        let FormOrJson(payload) = extract_form_or_json(request).await.unwrap();

        assert_eq!(
            payload,
            TestPayload {
                link: "https://example.com".into(),
                slug: "example".into(),
            }
        );
    }

    #[tokio::test]
    async fn accepts_url_encoded_form() {
        let request = Request::builder()
            .method("POST")
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from("link=https%3A%2F%2Fexample.com&slug=example"))
            .unwrap();

        let FormOrJson(payload) = extract_form_or_json(request).await.unwrap();

        assert_eq!(
            payload,
            TestPayload {
                link: "https://example.com".into(),
                slug: "example".into(),
            }
        );
    }

    #[tokio::test]
    async fn accepts_json_with_charset() {
        let request = Request::builder()
            .header(CONTENT_TYPE, "application/json; charset=utf-8")
            .body(Body::from(
                r#"{"link":"https://example.com","slug":"example"}"#,
            ))
            .unwrap();

        assert!(extract_form_or_json(request).await.is_ok());
    }

    #[tokio::test]
    async fn rejects_unsupported_content_type() {
        let request = Request::builder()
            .header(CONTENT_TYPE, "text/plain")
            .body(Body::empty())
            .unwrap();

        let response = extract_form_or_json(request).await.unwrap_err();

        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn rejects_missing_content_type() {
        let request = Request::builder()
            .body(Body::from(
                r#"{"link":"https://example.com","slug":"example"}"#,
            ))
            .unwrap();

        let response = extract_form_or_json(request).await.unwrap_err();

        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn rejects_invalid_json() {
        let request = Request::builder()
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"link":123,"slug":"example"}"#))
            .unwrap();

        assert!(extract_form_or_json(request).await.is_err());
    }

    #[tokio::test]
    async fn rejects_invalid_form() {
        let request = Request::builder()
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from("link=https%3A%2F%2Fexample.com"))
            .unwrap();

        assert!(extract_form_or_json(request).await.is_err());
    }

    async fn extract_hx_request(value: Option<&str>) -> HxRequest {
        let mut request = Request::new(Body::empty());

        if let Some(value) = value {
            request
                .headers_mut()
                .insert("HX-Request", value.parse().unwrap());
        }

        let (mut parts, _) = request.into_parts();

        HxRequest::from_request_parts(&mut parts, &())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn detects_htmx_request() {
        let HxRequest(is_htmx) = extract_hx_request(Some("true")).await;
        assert!(is_htmx);
    }

    #[tokio::test]
    async fn rejects_non_htmx_request() {
        let HxRequest(is_htmx) = extract_hx_request(Some("false")).await;

        assert!(!is_htmx);
    }

    #[tokio::test]
    async fn defaults_to_non_htmx_without_header() {
        let HxRequest(is_htmx) = extract_hx_request(None).await;

        assert!(!is_htmx);
    }

    #[tokio::test]
    async fn rejects_non_exact_htmx_header_value() {
        let HxRequest(is_htmx) = extract_hx_request(Some("True")).await;
        assert!(!is_htmx);
    }
}
