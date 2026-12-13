use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

// Error codes sent to the frontend. The frontend translates them through i18n.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("file I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("PDF processing failed: {0}")]
    Pdf(lopdf::Error),
    #[error("image processing failed: {0}")]
    Image(#[from] image::ImageError),
    #[error("password is required or incorrect")]
    InvalidPassword,
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("rendering failed: {0}")]
    Render(String),
    #[error("background task failed: {0}")]
    Task(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Io(_) => "io",
            AppError::Pdf(_) => "pdf",
            AppError::Image(_) => "image",
            AppError::InvalidPassword => "invalidPassword",
            AppError::InvalidArgument(_) => "invalidArgument",
            AppError::Render(_) => "render",
            AppError::Task(_) => "task",
        }
    }
}

impl From<lopdf::Error> for AppError {
    fn from(error: lopdf::Error) -> Self {
        match error {
            lopdf::Error::InvalidPassword | lopdf::Error::Decryption(_) => AppError::InvalidPassword,
            other => AppError::Pdf(other),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_code_and_message() {
        let error = AppError::InvalidArgument("bad range".into());
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(json["code"], "invalidArgument");
        assert_eq!(json["message"], "invalid argument: bad range");
    }

    #[test]
    fn maps_lopdf_password_error() {
        let error: AppError = lopdf::Error::InvalidPassword.into();
        assert!(matches!(error, AppError::InvalidPassword));
    }
}
