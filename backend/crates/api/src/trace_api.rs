//! The photo-tracing surface: upload a photo, set the scale (paper corners or a caliper
//! length), trace the mask into outlines, and turn an outline into a stored tool.

use crate::{ApiError, AppState};
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use sporvaerk_core::Point;
use sporvaerk_store::{Reference, Trace};
use sporvaerk_trace::{
    Corrected, ModelChoice, PaperSize, Photo, Quad, correct_from_corners, correct_from_reference,
    corrected_png, detect_corners, order_corners, suggest_sheet,
};

/// The sheet sizes the surface offers.
const PAPERS: [PaperSize; 4] = [
    PaperSize::A4,
    PaperSize::Letter,
    PaperSize::A3,
    PaperSize::Tabloid,
];

/// What `POST /api/traces` answers: the stored session plus what was detected on the photo.
#[derive(Serialize)]
pub struct Uploaded {
    pub trace: Trace,
    /// The sheet the corners' proportions suggest ("a4", "letter", …), when a sheet was found.
    pub paper: Option<&'static str>,
    /// The paper sizes the surface offers.
    pub papers: Vec<&'static str>,
}

/// Upload a photo (the raw jpeg or png bytes): decode, look for a sheet, store the session,
/// and answer the corners found.
pub async fn create_trace(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<(StatusCode, Json<Uploaded>), ApiError> {
    if body.is_empty() {
        return Err(ApiError::Conflict("the request body is empty".into()));
    }
    let photo = Photo::from_bytes(&body)
        .map_err(|e| ApiError::Conflict(format!("the photo cannot be decoded: {e}")))?;
    let (width, height) = (photo.pixels.width(), photo.pixels.height());
    let detected = detect_corners(&photo.pixels).map(order_corners);
    let paper = detected.as_ref().map(suggest_sheet);
    let mut store = state.lock_store()?;
    let mut trace = store.create_trace(&body, width, height)?;
    if detected.is_some() {
        store.set_trace_detection(trace.id, detected, paper.map(PaperSize::name))?;
        trace = store.get_trace(trace.id)?;
    }
    Ok((
        StatusCode::CREATED,
        Json(Uploaded {
            trace,
            paper: paper.map(PaperSize::name),
            papers: PAPERS.iter().map(|p| PaperSize::name(*p)).collect(),
        }),
    ))
}

/// Read a trace session (without its photo bytes).
pub async fn get_trace(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Trace>, ApiError> {
    Ok(Json(state.lock_store()?.get_trace(id)?))
}

/// The uploaded photo, as it came.
pub async fn photo(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let photo = state.lock_store()?.get_trace(id)?.photo;
    let kind = if photo.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else {
        "image/jpeg"
    };
    Ok(([(header::CONTENT_TYPE, kind)], photo).into_response())
}

/// Delete a trace session.
pub async fn delete_trace(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    if state.lock_store()?.delete_trace(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(format!("no trace with id {id}")))
    }
}

#[derive(Deserialize)]
pub struct SheetBody {
    /// The four paper corners in photo pixels (any order; they are re-ordered TL/TR/BR/BL).
    pub corners: Quad,
    /// The sheet's name: "a4", "letter", "a3" or "tabloid".
    pub paper: String,
}

/// Choose the paper scale: four corners and the sheet they bound.
pub async fn set_sheet(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<SheetBody>,
) -> Result<Json<Trace>, ApiError> {
    let paper = PaperSize::from_name(&body.paper)
        .ok_or_else(|| ApiError::Conflict(format!("unknown paper '{}'", body.paper)))?;
    let corners = order_corners(body.corners);
    let corrected = {
        let store = state.lock_store()?;
        let trace = store.get_trace(id)?;
        let photo = Photo::from_bytes(&trace.photo)
            .map_err(|e| ApiError::Internal(format!("the stored photo cannot be decoded: {e}")))?;
        correct_from_corners(&photo, corners, paper)
            .map_err(|e| ApiError::Conflict(e.to_string()))?
    };
    let mut store = state.lock_store()?;
    store.set_trace_sheet(id, corners, PaperSize::name(paper), corrected.mm_per_px)?;
    Ok(Json(store.get_trace(id)?))
}

#[derive(Deserialize)]
pub struct ReferenceBody {
    /// The two points on the tool, in photo pixels.
    pub start: [f64; 2],
    pub end: [f64; 2],
    /// The length they span, in millimetres (read off a caliper).
    pub length_mm: f64,
}

/// Choose the caliper scale: two points and the length they span (no sheet, no warp).
pub async fn set_reference(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<ReferenceBody>,
) -> Result<Json<Trace>, ApiError> {
    let corrected = {
        let store = state.lock_store()?;
        let trace = store.get_trace(id)?;
        let photo = Photo::from_bytes(&trace.photo)
            .map_err(|e| ApiError::Internal(format!("the stored photo cannot be decoded: {e}")))?;
        correct_from_reference(photo, body.start, body.end, body.length_mm)
            .map_err(|e| ApiError::Conflict(e.to_string()))?
    };
    let reference = Reference {
        start: body.start,
        end: body.end,
        length_mm: body.length_mm,
    };
    let mut store = state.lock_store()?;
    store.set_trace_reference(id, reference, corrected.mm_per_px)?;
    Ok(Json(store.get_trace(id)?))
}

/// Rebuild the corrected photo a stored trace's scale implies.
fn corrected_for(trace: &Trace) -> Result<Corrected, ApiError> {
    let photo = Photo::from_bytes(&trace.photo)
        .map_err(|e| ApiError::Internal(format!("the stored photo cannot be decoded: {e}")))?;
    match trace.mode.as_str() {
        "sheet" => {
            let corners = trace
                .corners
                .ok_or_else(|| ApiError::Conflict("the trace has no corners".into()))?;
            let paper = trace
                .sheet
                .as_deref()
                .and_then(PaperSize::from_name)
                .ok_or_else(|| ApiError::Conflict("the trace has no paper".into()))?;
            correct_from_corners(&photo, corners, paper)
                .map_err(|e| ApiError::Conflict(e.to_string()))
        }
        "reference" => {
            let r = trace
                .reference
                .ok_or_else(|| ApiError::Conflict("the trace has no reference".into()))?;
            correct_from_reference(photo, r.start, r.end, r.length_mm)
                .map_err(|e| ApiError::Conflict(e.to_string()))
        }
        _ => Err(ApiError::Conflict(
            "this trace has no scale yet: set a sheet or a reference".into(),
        )),
    }
}

/// The corrected photo as a PNG: the sheet warped top-down, or the photo as-is for a
/// reference calibration.
pub async fn corrected_preview(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let corrected = {
        let store = state.lock_store()?;
        let trace = store.get_trace(id)?;
        corrected_for(&trace)?
    };
    let png = corrected_png(&corrected).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png).into_response())
}

/// The traced mask as a PNG, the same size as the corrected photo: the overlay's source.
pub async fn mask_preview(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let png = {
        let store = state.lock_store()?;
        let trace = store.get_trace(id)?;
        trace.mask_png.ok_or_else(|| {
            ApiError::Conflict(
                "this trace has no mask yet: POST /api/traces/{id}/trace first".into(),
            )
        })?
    };
    Ok(([(header::CONTENT_TYPE, "image/png")], png).into_response())
}

#[derive(Deserialize, Default)]
pub struct TraceBody {
    /// "birefnet-v2" (default) or "birefnet-v2-lite".
    #[serde(default)]
    pub model: Option<String>,
    /// Outline smoothing level in 0..1; 0.5 when absent.
    #[serde(default)]
    pub level: Option<f64>,
    /// Enforce mirror symmetry on the outline before smoothing; off when absent.
    #[serde(default)]
    pub symmetrize: Option<bool>,
}

/// The smoothing level from a request: absent means the shared default, and anything outside
/// 0..1 is a 409 (never silently clamped, so a typo cannot pass for a calibration).
fn level_or_default(level: Option<f64>) -> Result<f64, ApiError> {
    match level {
        None => Ok(sporvaerk_core::smooth::DEFAULT_SMOOTH_LEVEL),
        Some(l) if (0.0..=1.0).contains(&l) => Ok(l),
        Some(l) => Err(ApiError::Conflict(format!(
            "the smoothing level must be between 0 and 1, got {l}"
        ))),
    }
}

/// One traced outline and its bounding box, millimetres in the tool's own frame.
#[derive(Serialize)]
pub struct TracedOutline {
    pub points: Vec<Point>,
    pub holes: Vec<Vec<Point>>,
    /// The bounding-box centre in the corrected photo, mm from its top-left.
    pub origin_mm: [f64; 2],
    pub width_mm: f64,
    pub height_mm: f64,
    /// The mirror axis the outline was enforced about, when symmetry was enforced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symmetry: Option<sporvaerk_core::symmetry::SymmetryInfo>,
    /// The plumb rotation applied to the ring, degrees (0.0 when already plumb or round).
    pub aligned_deg: f64,
}

/// What `POST /api/traces/{id}/trace` answers.
#[derive(Serialize)]
pub struct Traced {
    pub model: String,
    pub mm_per_px: f64,
    /// The corrected photo's size in millimetres: the overlay's viewBox.
    pub photo_mm: [f64; 2],
    pub outlines: Vec<TracedOutline>,
    /// The URL of this trace's mask as a PNG the size of the corrected photo (the overlay).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mask_url: Option<String>,
    /// The outline smoothing level this answer was derived at.
    pub level: f64,
    /// Whether the outlines were enforced mirror-symmetric.
    pub symmetrize: bool,
}

/// The default model: `$SPORVAERK_MODEL`, else `birefnet-v2` (the strongest local model).
fn default_model() -> ModelChoice {
    std::env::var("SPORVAERK_MODEL")
        .ok()
        .and_then(|s| ModelChoice::from_name(&s))
        .unwrap_or(ModelChoice::BirefnetV2)
}

/// Run the saliency model over the scaled photo, trace the mask's outlines, and store the
/// largest outline on the session.
pub async fn trace(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    body: Option<Json<TraceBody>>,
) -> Result<Json<Traced>, ApiError> {
    let body = body.map(|Json(b)| b).unwrap_or_default();
    let level = level_or_default(body.level)?;
    let choice = match body.model.as_deref() {
        Some(name) => ModelChoice::from_name(name)
            .ok_or_else(|| ApiError::Conflict(format!("unknown model '{name}'")))?,
        None => default_model(),
    };
    // The user's own precondition first: an unscaled trace is a 409, not a server fault.
    let (corrected, mm_per_px) = {
        let store = state.lock_store()?;
        let trace = store.get_trace(id)?;
        let corrected = corrected_for(&trace)?;
        let mm = corrected.mm_per_px;
        (corrected, mm)
    };
    let masker = state.masker.clone().ok_or_else(|| {
        ApiError::ServiceUnavailable(
            "no models directory: set SPORVAERK_MODELS to the directory of .onnx files".into(),
        )
    })?;
    // The model is blocking CPU work: keep it off the async workers.
    let image = corrected.photo.clone();
    let mask = tokio::task::spawn_blocking(move || masker.mask(&image, choice))
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let symmetrize = body.symmetrize.unwrap_or(false);
    let (outlines, mask) =
        sporvaerk_trace::trace_corrected_mask(&corrected, &mask, level, symmetrize)
            .map_err(|e| ApiError::Conflict(e.to_string()))?;
    let png = sporvaerk_trace::mask_png(&mask).map_err(|e| ApiError::Internal(e.to_string()))?;
    let mut store = state.lock_store()?;
    store.set_trace_mask(id, &png)?;
    let traced = store_traced(
        &mut store,
        id,
        choice.name(),
        outlines,
        mm_per_px,
        [corrected.photo.width(), corrected.photo.height()],
        level,
        symmetrize,
    )?;
    Ok(Json(traced))
}

/// Store the largest outline with its level and build the answer: shared by the trace and by
/// the re-smooth, which differ only in where the outlines came from.
#[allow(clippy::too_many_arguments)]
fn store_traced(
    store: &mut sporvaerk_store::Store,
    id: i64,
    model: &str,
    outlines: Vec<sporvaerk_trace::Outline>,
    mm_per_px: f64,
    photo_px: [u32; 2],
    level: f64,
    symmetrize: bool,
) -> Result<Traced, ApiError> {
    if let Some(first) = outlines.first() {
        store.set_trace_outline(
            id,
            &first.points,
            level,
            model,
            symmetrize,
            Some(first.aligned_deg),
        )?;
    }
    let traced = outlines
        .into_iter()
        .map(|o| {
            let (width_mm, height_mm) = sporvaerk_trace::outline_box(&o.points);
            TracedOutline {
                points: o.points,
                holes: o.holes,
                origin_mm: o.origin_mm,
                width_mm,
                height_mm,
                symmetry: o.symmetry,
                aligned_deg: o.aligned_deg,
            }
        })
        .collect();
    Ok(Traced {
        model: model.to_string(),
        mm_per_px,
        photo_mm: [
            photo_px[0] as f64 * mm_per_px,
            photo_px[1] as f64 * mm_per_px,
        ],
        outlines: traced,
        mask_url: Some(format!("/api/traces/{id}/mask")),
        level,
        symmetrize,
    })
}

#[derive(Deserialize)]
pub struct OutlineBody {
    /// The ring in millimetres in the trace's own frame: what TracedOutline.points carries.
    pub points: Vec<Point>,
}

/// The most vertices a hand edit may store: a traced ring is a few hundred at most.
const MAX_EDITED_POINTS: usize = 20_000;

/// Replace the session's stored outline with a hand-edited ring: the same frame the trace
/// answered (`TracedOutline.points`), stored so `/to-tool` and a reload see the edit.
pub async fn set_outline(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<OutlineBody>,
) -> Result<Json<Trace>, ApiError> {
    if body.points.len() < 3 {
        return Err(ApiError::Conflict(
            "an outline needs at least three points".into(),
        ));
    }
    if body.points.len() > MAX_EDITED_POINTS {
        return Err(ApiError::Conflict(format!(
            "an outline of {} points is more than the {} a manual edit may store",
            body.points.len(),
            MAX_EDITED_POINTS
        )));
    }
    if let Some(bad) = body
        .points
        .iter()
        .find(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return Err(ApiError::Conflict(format!(
            "the outline has a point that is not a finite number: ({}, {})",
            bad.x, bad.y
        )));
    }
    let mut store = state.lock_store()?;
    store.set_trace_points(id, &body.points)?;
    Ok(Json(store.get_trace(id)?))
}

#[derive(Deserialize)]
pub struct SmoothBody {
    /// The smoothing level in 0..1; when absent the session's stored level is kept.
    #[serde(default)]
    pub level: Option<f64>,
    /// Enforce mirror symmetry; when absent the session's stored flag is used.
    #[serde(default)]
    pub symmetrize: Option<bool>,
}

/// Re-derive the outlines from the session's stored mask at a new smoothing level, without
/// running the model: the mask is the model's output, the level only shapes its contour.
pub async fn smooth(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<SmoothBody>,
) -> Result<Json<Traced>, ApiError> {
    let mut store = state.lock_store()?;
    let trace = store.get_trace(id)?;
    let level = level_or_default(body.level.or(Some(trace.level)))?;
    let symmetrize = body.symmetrize.unwrap_or(trace.symmetrize);
    let png = trace.mask_png.ok_or_else(|| {
        ApiError::Conflict("this trace has no mask yet: POST /api/traces/{id}/trace first".into())
    })?;
    let mm_per_px = trace.mm_per_px.ok_or_else(|| {
        ApiError::Conflict("this trace has no scale yet: set a sheet or a reference".into())
    })?;
    let mask = sporvaerk_trace::mask_from_png(&png)
        .map_err(|e| ApiError::Internal(format!("the stored mask cannot be decoded: {e}")))?;
    // the plumb rotation is fixed at the trace: reuse the stored angle rather than
    // re-measuring it on the re-smoothed ring (a different level moves the moments)
    let outlines = sporvaerk_trace::trace_trimmed_mask_with(
        &mask,
        mm_per_px,
        level,
        symmetrize,
        trace.aligned_deg,
    )
    .map_err(|e| ApiError::Conflict(e.to_string()))?;
    if outlines.is_empty() {
        return Err(ApiError::Conflict(
            "the stored mask traces to no outline at this level".into(),
        ));
    }
    let model = trace.model.unwrap_or_default();
    let traced = store_traced(
        &mut store,
        id,
        &model,
        outlines,
        mm_per_px,
        [mask.width(), mask.height()],
        level,
        symmetrize,
    )?;
    Ok(Json(traced))
}

#[derive(Deserialize)]
pub struct ToToolBody {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub thickness_mm: Option<f64>,
}

/// Turn a trace session's stored outline into a stored tool.
pub async fn to_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<ToToolBody>,
) -> Result<(StatusCode, Json<sporvaerk_store::Tool>), ApiError> {
    let mut store = state.lock_store()?;
    let trace = store.get_trace(id)?;
    if trace.outline.len() < 3 {
        return Err(ApiError::Conflict(
            "this trace has no outline yet: POST /api/traces/{id}/trace first".into(),
        ));
    }
    let name = body
        .name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("traced-{}", trace.id));
    let mut tool = store.create_tool(&name, body.thickness_mm, &trace.outline, &[])?;
    // The traced outline is already the smoothed ring the user saw and calibrated: the pocket
    // must cut that shape, not smooth it a second time.
    store.set_smoothing(tool.id, false, trace.level)?;
    tool.smoothed = false;
    tool.smooth_level = trace.level;
    Ok((StatusCode::CREATED, Json(tool)))
}
