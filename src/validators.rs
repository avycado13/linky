use std::fmt;
use url::Url;

#[derive(Debug)]
pub enum ValidationError {
    Empty,
    TooLong,
    ReservedSlug,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Empty => "Slug cannot be empty",
            Self::TooLong => "Slug cannot exceed 64 characters",
            Self::ReservedSlug => "Slug is reserved",
        };

        write!(f, "{message}")
    }
}

impl std::error::Error for ValidationError {}

pub fn validate_slug(slug: &str) -> Result<(), ValidationError> {
    const BLACKLIST: &[&str] = &["api", "health", "ui"];

    if slug.is_empty() {
        return Err(ValidationError::Empty);
    }

    if slug.len() > 64 {
        return Err(ValidationError::TooLong);
    }

    if BLACKLIST.contains(&slug) {
        return Err(ValidationError::ReservedSlug);
    }

    Ok(())
}

pub fn sanitize_url(input: &str) -> Result<String, &'static str> {
    let parsed = Url::parse(input.trim()).map_err(|_| "Invalid URL format")?;

    match parsed.scheme() {
        "http" | "https" => Ok(parsed.into()),
        _ => Err("Unsupported URL scheme"),
    }
}
