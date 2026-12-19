use axum::{Extension, Json};
use serde_json::{json, Value};
use crate::{errors::{AppError, ApiResult}, models::AuthenticatedUser};

/// Protected resource #1: returns the authenticated user's profile.
/// Any authenticated user (local JWT, Auth0 JWT, or legacy API key mapped role) can access.
pub async fn profile(Extension(user): Extension<AuthenticatedUser>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({
        "resource": "profile",
        "message": "Authenticated access granted.",
        "user": user
    })))
}

/// Protected resource #2: admin-only report.
/// Demonstrates authorization (403 when authenticated but lacking admin role).
pub async fn admin_report(Extension(user): Extension<AuthenticatedUser>) -> ApiResult<Json<Value>> {
    if user.role != "admin" {
        return Err(AppError::forbidden("Authenticated user does not have sufficient permissions. Admin role required."));
    }
    Ok(Json(json!({
        "resource": "admin_report",
        "message": "Admin access granted.",
        "report": {
            "total_protected_resources": 2,
            "auth_modes_supported": ["local_jwt", "google_oidc", "github_oauth", "auth0_jwt", "legacy_api_key"],
            "notes": "This endpoint is restricted to admin users."
        },
        "user": user
    })))
}
