//! Photos of a tool from several sides, kept with the tool. The pocket is still cut from the
//! traced outline and the thickness profile; a side photo feeds that profile in the UI.

use crate::{ApiError, AppState};
use axum::Json;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use sporvaerk_trace::Photo;

const VIEWS: [&str; 6] = ["front", "left", "right", "back", "top", "bottom"];

/// The largest photo upload: a phone's, well past axum's 2 MB default.
pub fn photo_limit() -> DefaultBodyLimit {
    DefaultBodyLimit::max(20 * 1024 * 1024)
}

/// The views the tool has a photo for.
pub async fn list(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(state.lock_store()?.tool_photo_views(id)?))
}

pub async fn get_one(
    State(state): State<AppState>,
    Path((id, view)): Path<(i64, String)>,
) -> Result<Response, ApiError> {
    let photo = state
        .lock_store()?
        .tool_photo(id, &view)?
        .ok_or_else(|| ApiError::NotFound(format!("tool {id} has no {view} photo")))?;
    let kind = if photo.starts_with(b"\x89PNG") {
        "image/png"
    } else {
        "image/jpeg"
    };
    Ok(([(header::CONTENT_TYPE, kind)], photo).into_response())
}

pub async fn put_one(
    State(state): State<AppState>,
    Path((id, view)): Path<(i64, String)>,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    if !VIEWS.contains(&view.as_str()) {
        return Err(ApiError::Conflict(format!("unknown photo view '{view}'")));
    }
    Photo::from_bytes(&body)
        .map_err(|e| ApiError::Conflict(format!("the photo cannot be decoded: {e}")))?;
    state.lock_store()?.set_tool_photo(id, &view, &body)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_one(
    State(state): State<AppState>,
    Path((id, view)): Path<(i64, String)>,
) -> Result<StatusCode, ApiError> {
    state.lock_store()?.delete_tool_photo(id, &view)?;
    Ok(StatusCode::NO_CONTENT)
}
