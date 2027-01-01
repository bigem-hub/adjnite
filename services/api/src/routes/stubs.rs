use crate::error::ApiError;

pub async fn not_implemented() -> ApiError {
    ApiError::not_implemented(
        "Phase 0/1 contract endpoint stub; implementation follows contract in openapi.yaml",
    )
}
