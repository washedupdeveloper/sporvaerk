//! The HTTP surface: axum routes over the store, the rules from the core.
//!
//! The router is a value, so tests drive it without a socket (`oneshot`), and the binary in
//! `main.rs` only parses flags and binds it.

use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sporvaerk_core::{
    DEFAULT_MARGIN_MM, Point, auto_size, effective_depth_override, grid_fits, interior_inset,
    station_depth,
};
use sporvaerk_geom::{
    BinSpec, NestTool, Pocket, ToolPocket, ToolProfile, build_bin, interior_layout_rect,
    nest_placed_tools, placed_pocket, pocket_for_tool, tool_margin_shifts,
};
use sporvaerk_store::{
    Bin, BinDraft, ProfileShape, Station, Store, StoreError, StoredPlacement, Tool,
};
use std::path::{Component, PathBuf};
use std::sync::{Arc, Mutex};

pub mod foam;
pub mod foam_api;
#[cfg(test)]
mod foam_tests;
mod photos;
pub mod trace_api;
pub mod tray;
pub mod tray2foam;
pub mod tray2foam_api;
#[cfg(test)]
mod tray2foam_tests;
pub mod tray_api;
#[cfg(test)]
mod tray_tests;

/// Shared state: the sqlite connection behind a mutex. Queries are short and synchronous, so
/// one connection under a mutex is simpler than a pool and cannot deadlock across awaits.
#[derive(Clone)]
pub struct AppState {
    pub store: Arc<Mutex<Store>>,
    /// The mask model behind the tracing endpoints: production builds a `ModelMasker` from
    /// `$SPORVAERK_MODELS` (or the packaged models directory); tests inject a stub.
    pub masker: Option<Arc<dyn sporvaerk_trace::Masker>>,
}

impl AppState {
    pub fn new(store: Store) -> Self {
        let masker: Option<Arc<dyn sporvaerk_trace::Masker>> =
            sporvaerk_trace::ModelMasker::from_env()
                .map(|m| Arc::new(m) as Arc<dyn sporvaerk_trace::Masker>);
        Self {
            store: Arc::new(Mutex::new(store)),
            masker,
        }
    }

    /// A state with an explicit masker (tests).
    pub fn with_masker(store: Store, masker: Arc<dyn sporvaerk_trace::Masker>) -> Self {
        Self {
            store: Arc::new(Mutex::new(store)),
            masker: Some(masker),
        }
    }

    /// Lock the store, mapping a poisoned lock to an API error.
    pub fn lock_store(&self) -> Result<std::sync::MutexGuard<'_, Store>, ApiError> {
        self.store
            .lock()
            .map_err(|_| ApiError::Internal("store lock poisoned".into()))
    }
}

/// One error type for the surface; every store failure maps to a status here, once.
#[derive(Debug)]
pub enum ApiError {
    NotFound(String),
    Conflict(String),
    ServiceUnavailable(String),
    Internal(String),
}

impl From<StoreError> for ApiError {
    fn from(err: StoreError) -> Self {
        match err {
            StoreError::NotFound(id) => ApiError::NotFound(format!("no tool with id {id}")),
            other => ApiError::Internal(other.to_string()),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            ApiError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            ApiError::Conflict(m) => (StatusCode::CONFLICT, m),
            ApiError::ServiceUnavailable(m) => (StatusCode::SERVICE_UNAVAILABLE, m),
            ApiError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
        };
        (status, Json(serde_json::json!({ "error": msg }))).into_response()
    }
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    tools: usize,
}

async fn health(State(state): State<AppState>) -> Result<Json<Health>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    Ok(Json(Health {
        status: "ok",
        tools: store.list_tools()?.len(),
    }))
}

#[derive(Deserialize)]
pub struct CreateTool {
    name: String,
    thickness_mm: Option<f64>,
    /// The traced outline in millimetres, centred on the tool's own origin.
    #[serde(default)]
    outline: Vec<Point>,
    /// Smooth the outline before the clearance is grown. Defaults to true; false keeps the
    /// traced vertices.
    #[serde(default = "default_smoothed")]
    smoothed: bool,
    /// Smoothing level in 0..1: the Douglas-Peucker tolerance is 0.3 + level * 1.2 mm.
    #[serde(default = "default_smooth_level")]
    smooth_level: f64,
    /// The tool's finger holes (its own frame, mm).
    #[serde(default)]
    finger_holes: Vec<sporvaerk_core::Cut>,
    /// The trace the outline came from.
    #[serde(default)]
    trace_id: Option<i64>,
    /// A tool this is a newer version of.
    #[serde(default)]
    version_of: Option<i64>,
}

fn default_smoothed() -> bool {
    true
}

fn default_smooth_level() -> f64 {
    0.5
}

async fn create_tool(
    State(state): State<AppState>,
    Json(body): Json<CreateTool>,
) -> Result<(StatusCode, Json<sporvaerk_store::Tool>), ApiError> {
    if body.name.trim().is_empty() {
        return Err(ApiError::Conflict("name must not be empty".into()));
    }
    check_cuts(&body.finger_holes)?;
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    let mut tool = store.create_tool(
        body.name.trim(),
        body.thickness_mm,
        &body.outline,
        &body.finger_holes,
    )?;
    if !body.smoothed || body.smooth_level != 0.5 {
        store.set_smoothing(tool.id, body.smoothed, body.smooth_level)?;
        tool.smoothed = body.smoothed;
        tool.smooth_level = body.smooth_level;
    }
    if let Some(trace_id) = body.trace_id {
        store.set_trace_id(tool.id, trace_id)?;
        tool.trace_id = Some(trace_id);
    }
    if let Some(of) = body.version_of {
        store.join_family(tool.id, of)?;
        // one name for every version: the one just given
        tool = store.rename_tool(tool.id, &tool.name)?;
    }
    Ok((StatusCode::CREATED, Json(tool)))
}

/// Copy a tool as its newest version: before a change, or to bring an old one back.
async fn new_version(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<sporvaerk_store::Tool>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(state.lock_store()?.new_version(id)?),
    ))
}

/// The query of `GET /api/tools`: with `?trash=1` the trashed tools, else the library.
#[derive(Deserialize)]
pub struct ToolsQuery {
    #[serde(default)]
    pub trash: Option<u8>,
}

async fn list_tools(
    State(state): State<AppState>,
    Query(q): Query<ToolsQuery>,
) -> Result<Json<Vec<sporvaerk_store::Tool>>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    let tools = if q.trash.unwrap_or(0) != 0 {
        store.list_trashed()?
    } else {
        store.list_tools()?
    };
    Ok(Json(tools))
}

/// Move a tool to the trash (recoverable). A missing tool is 404.
async fn trash_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    if store.trash_tool(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(format!("no tool with id {id}")))
    }
}

/// Bring a trashed tool back to the library. A missing tool is 404.
async fn restore_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    if store.restore_tool(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(format!("no tool with id {id}")))
    }
}

#[derive(Serialize)]
pub struct EmptyTrashOut {
    pub purged: usize,
}

/// Permanently delete every trashed tool (and prune their stored bins). Answers the count.
async fn empty_trash(State(state): State<AppState>) -> Result<Json<EmptyTrashOut>, ApiError> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    let purged = store.empty_trash()?;
    Ok(Json(EmptyTrashOut { purged }))
}

async fn get_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<sporvaerk_store::Tool>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    Ok(Json(store.get_tool(id)?))
}

async fn delete_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    if store.delete_tool(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(format!("no tool with id {id}")))
    }
}

/// The stations a tool's pocket is cut from. Where the underside is known the floor follows
/// it, `height - under`, written as the thickness the depth rule turns back into that.
fn cut_stations(tool: &Tool) -> Vec<sporvaerk_core::ThicknessStation> {
    let station = |s: &Station, thickness_mm| sporvaerk_core::ThicknessStation {
        u: s.u,
        thickness_mm,
    };
    let tuned = |s: &ProfileShape| !s.length.is_empty() || !s.width.is_empty();
    if tool.stations.is_empty() && tool.profile_shape.as_ref().is_some_and(tuned) {
        // nothing says how deep it goes: a station past any cut hangs the sections from the
        // cut depth
        let deep = sporvaerk_core::ThicknessStation {
            u: 0.0,
            thickness_mm: 1000.0,
        };
        return vec![deep];
    }
    let under = tool
        .profile_shape
        .as_ref()
        .map(|shape| &shape.under)
        .filter(|under| under.len() == tool.stations.len());
    let Some(under) = under else {
        return tool
            .stations
            .iter()
            .map(|s| station(s, s.thickness_mm))
            .collect();
    };
    let base = under.iter().copied().fold(f64::INFINITY, f64::min);
    let height = tool
        .stations
        .iter()
        .zip(under)
        .map(|(s, u)| u - base + s.thickness_mm)
        .fold(0.0, f64::max);
    tool.stations
        .iter()
        .zip(under)
        .map(|(s, u)| station(s, height - 2.0 * (u - base)))
        .collect()
}

/// The radius a shaped floor turns up into the pocket's walls with, mm.
const FLOOR_FILLET_MM: f64 = 3.0;

/// Give a placed tool's pocket the cross shape its photos showed.
fn with_cross(mut pocket: Pocket, tool: Option<&Tool>) -> Pocket {
    let shape = tool.and_then(|t| t.profile_shape.as_ref());
    if let (Some(profile), Some(shape)) = (pocket.profile.as_mut(), shape) {
        profile.cross = shape.cross.clone();
        profile.length = shape.length.clone();
        profile.width = shape.width.clone();
        // a floor read from photos has no square corner to sit in
        profile.fillet = FLOOR_FILLET_MM;
    }
    pocket
}

/// A hand-tuned section's points: at most 256, in order from 0 to 1, rising 0 to `most`.
fn knots_fit(knots: &[sporvaerk_core::Knot], most: f64) -> bool {
    knots.len() <= 256
        && knots.windows(2).all(|w| w[0].at <= w[1].at)
        && knots
            .iter()
            .all(|k| (0.0..=1.0).contains(&k.at) && (0.0..=most).contains(&k.rise))
}

#[derive(Deserialize, Serialize)]
pub struct StationIn {
    pub u: f64,
    pub thickness_mm: f64,
}

#[derive(Deserialize)]
pub struct SetProfile {
    pub stations: Vec<StationIn>,
    /// Depth step in millimetres: 0.1 for a printer, 1-2 for foam. Defaults to 0.1.
    #[serde(default = "default_step")]
    pub step_mm: f64,
    /// The profile axis, degrees CCW from +x in the tool frame. Defaults to 0 (along x).
    #[serde(default)]
    pub axis_deg: f64,
    /// The underside's shape, when photos showed it; without it the old one is dropped.
    #[serde(default)]
    pub shape: Option<ProfileShape>,
}

fn default_step() -> f64 {
    0.1
}

/// The response carries the depths the core rule derived, so a caller can show them without
/// re-implementing the rule.
#[derive(Serialize)]
pub struct ProfileResponse {
    pub tool: sporvaerk_store::Tool,
    pub step_mm: f64,
    pub t_max: f64,
    pub depths: Vec<f64>,
}

async fn set_profile(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<SetProfile>,
) -> Result<Json<ProfileResponse>, ApiError> {
    if body.step_mm < 0.0 {
        return Err(ApiError::Conflict("step_mm must not be negative".into()));
    }
    let stations: Vec<Station> = body
        .stations
        .iter()
        .map(|s| Station {
            u: s.u,
            thickness_mm: s.thickness_mm,
        })
        .collect();
    let t_max = stations
        .iter()
        .map(|s| s.thickness_mm)
        .fold(0.0_f64, f64::max);
    let depths: Vec<f64> = stations
        .iter()
        .map(|s| {
            station_depth(
                &sporvaerk_core::ThicknessStation {
                    u: s.u,
                    thickness_mm: s.thickness_mm,
                },
                t_max,
                body.step_mm,
            )
        })
        .collect();
    if let Some(shape) = &body.shape {
        let under = &shape.under;
        if !under.is_empty() && under.len() != stations.len() {
            return Err(ApiError::Conflict(
                "shape.under needs one value for each station".into(),
            ));
        }
        if under.iter().any(|v| !v.is_finite() || *v < 0.0)
            || shape.cross.iter().any(|v| !(0.0..=1.0).contains(v))
            || shape.cross.len() > 32
            || !knots_fit(&shape.length, 500.0)
            || !knots_fit(&shape.width, 1.0)
        {
            return Err(ApiError::Conflict("shape is out of range".into()));
        }
    }
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    store.replace_stations(id, &stations)?;
    store.set_profile_meta(id, Some(body.axis_deg), Some(body.step_mm))?;
    store.set_profile_shape(id, body.shape.as_ref())?;
    let tool = store.get_tool(id)?;
    Ok(Json(ProfileResponse {
        tool,
        step_mm: body.step_mm,
        t_max,
        depths,
    }))
}

/// Attach or replace a tool's traced outline: the points are millimetres in the tool's own
/// frame (centred on its origin). This is what makes the tool bin-able from the UI.
#[derive(Deserialize)]
pub struct SetOutline {
    #[serde(default)]
    pub outline: Vec<sporvaerk_core::Point>,
}

async fn set_outline(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<SetOutline>,
) -> Result<Json<sporvaerk_store::Tool>, ApiError> {
    if !body.outline.is_empty() && body.outline.len() < 3 {
        return Err(ApiError::Conflict(
            "an outline needs at least three points, or none to clear it".into(),
        ));
    }
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    store.set_outline(id, &body.outline)?;
    Ok(Json(store.get_tool(id)?))
}

/// The body of `POST /api/tools/{id}/finger-holes`: the tool's whole hole list.
#[derive(Deserialize)]
pub struct SetFingerHoles {
    #[serde(default)]
    pub finger_holes: Vec<sporvaerk_core::Cut>,
}

/// Replace a tool's finger holes: the same shape the create takes, so a hole added after
/// the trace rides into every bin the tool is placed in. An empty list clears them.
async fn set_finger_holes(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<SetFingerHoles>,
) -> Result<Json<sporvaerk_store::Tool>, ApiError> {
    for (i, c) in body.finger_holes.iter().enumerate() {
        if c.radius <= 0.0 || !c.radius.is_finite() {
            return Err(ApiError::Conflict(format!(
                "finger hole {i}: radius must be a positive number, got {}",
                c.radius
            )));
        }
        if !c.x.is_finite() || !c.y.is_finite() {
            return Err(ApiError::Conflict(format!(
                "finger hole {i}: x and y must be finite numbers"
            )));
        }
        if let Some(w) = c.width
            && (w <= 0.0 || !w.is_finite())
        {
            return Err(ApiError::Conflict(format!(
                "finger hole {i}: width must be positive, got {w}"
            )));
        }
        if let Some(h) = c.height
            && (h <= 0.0 || !h.is_finite())
        {
            return Err(ApiError::Conflict(format!(
                "finger hole {i}: height must be positive, got {h}"
            )));
        }
        if let Some(d) = c.depth_override
            && (d <= 0.0 || !d.is_finite())
        {
            return Err(ApiError::Conflict(format!(
                "finger hole {i}: depth_override must be positive, got {d}"
            )));
        }
    }
    check_cuts(&body.finger_holes)?;
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    store.set_finger_holes(id, &body.finger_holes)?;
    Ok(Json(store.get_tool(id)?))
}

/// The body of `POST /api/tools/{id}/turn`: the angle to turn the tool's outline by, in
/// degrees clockwise on screen (the y-down frame the outline lives in).
#[derive(Deserialize)]
pub struct TurnTool {
    pub deg: f64,
}

/// Turn a tool's stored outline, and its finger holes with it, about the outline's centre.
/// The ring is re-centred on its own bounding box, the frame a stored outline lives in.
async fn turn_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<TurnTool>,
) -> Result<Json<sporvaerk_store::Tool>, ApiError> {
    if !body.deg.is_finite() {
        return Err(ApiError::Conflict(
            "the turn angle must be a finite number of degrees".into(),
        ));
    }
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    let tool = store.get_tool(id)?;
    if tool.outline.len() < 3 {
        return Err(ApiError::Conflict(
            "this tool has no outline to turn".into(),
        ));
    }
    if body.deg.rem_euclid(360.0) == 0.0 {
        return Ok(Json(tool));
    }
    let turn = sporvaerk_core::plumb::frame_turn(&tool.outline, body.deg);
    Ok(Json(apply_turn(&mut store, &tool, &turn)?))
}

/// The answer to a straighten: the tool as stored and the angle it was turned by (0.0 when
/// its long axis was already plumb, or it had none).
#[derive(Serialize)]
pub struct Straightened {
    pub tool: sporvaerk_store::Tool,
    pub turned_deg: f64,
}

/// Straighten a tool's stored outline: the same plumb correction the trace applies at trace
/// time, for a tool stored before it or edited after. A round outline answers 0.0.
async fn straighten_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Straightened>, ApiError> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    let tool = store.get_tool(id)?;
    if tool.outline.len() < 3 {
        return Err(ApiError::Conflict(
            "this tool has no outline to straighten".into(),
        ));
    }
    let Some(turn) = sporvaerk_core::plumb::straighten_turn(&tool.outline, &[]) else {
        return Ok(Json(Straightened {
            tool,
            turned_deg: 0.0,
        }));
    };
    Ok(Json(Straightened {
        tool: apply_turn(&mut store, &tool, &turn)?,
        turned_deg: turn.deg,
    }))
}

/// Turn a tool's outline and finger holes together, as a new version: bins on the old one
/// keep their shape until they switch.
fn apply_turn(
    store: &mut sporvaerk_store::Store,
    tool: &sporvaerk_store::Tool,
    turn: &sporvaerk_core::plumb::FrameTurn,
) -> Result<sporvaerk_store::Tool, ApiError> {
    let ring: Vec<sporvaerk_core::Point> = tool.outline.iter().map(|p| turn.apply(*p)).collect();
    let cuts: Vec<sporvaerk_core::Cut> = tool
        .finger_holes
        .iter()
        .map(|c| sporvaerk_core::plumb::turn_cut(c, turn))
        .collect();
    let id = store.new_version(tool.id)?.id;
    store.set_outline(id, &ring)?;
    store.set_finger_holes(id, &cuts)?;
    store.set_frame(id, (tool.frame_deg + turn.deg).rem_euclid(360.0))?;
    Ok(store.get_tool(id)?)
}

/// The body of `POST /api/tools/{id}/name`: the new name, trimmed before storing.
#[derive(Deserialize)]
pub struct SetName {
    pub name: String,
}

/// Rename a tool. A blank name is refused like a create with one; a missing tool is 404.
async fn rename_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<SetName>,
) -> Result<Json<sporvaerk_store::Tool>, ApiError> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err(ApiError::Conflict("name must not be empty".into()));
    }
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    let tool = store.rename_tool(id, name)?;
    Ok(Json(tool))
}

/// Build a bin for one stored tool: auto-size the grid from the tool's outline and fit
/// clearance, centre the tool in it, grow the pocket by the clearance, carry the tool's
/// depth and thickness profile, and return the binary STL with what was proven about it.
async fn bin_for_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(opts): Query<BinForToolQuery>,
) -> Result<Response, ApiError> {
    let tool = {
        let store = state
            .store
            .lock()
            .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
        store.get_tool(id)?
    };
    if tool.outline.len() < 3 {
        return Err(ApiError::Conflict(format!(
            "tool {id} has no outline to build a bin from"
        )));
    }
    let margin_mm = opts.margin_mm.unwrap_or(DEFAULT_MARGIN_MM);
    check_margin(margin_mm)?;
    let mut spec = BinSpec {
        grid_x: opts.grid_x.unwrap_or(1.0).max(1.0),
        grid_y: opts.grid_y.unwrap_or(1.0).max(1.0),
        height_units: opts.height_units.unwrap_or(4.0),
        magnets: opts.magnets.unwrap_or(true),
        stacking_lip: opts.stacking_lip.unwrap_or(true),
        cutout_depth: opts.cutout_depth.unwrap_or(20.0),
        cutout_chamfer: opts.cutout_chamfer.unwrap_or(0.0),
        margin_mm,
        ..BinSpec::default()
    };
    check_height(spec.height_units)?;

    // auto-size from the outline's bounding box
    let clearance = opts.clearance.unwrap_or(1.0);
    check_clearance(clearance)?;
    let inset = interior_inset(spec.wall_thickness, spec.stacking_lip, spec.margin_mm);
    let auto = opts.grid_x.is_none() || opts.grid_y.is_none();
    if auto {
        let (min_x, max_x, min_y, max_y) = outline_bounds(&tool.outline);
        let (gx, gy) = auto_size(
            max_x - min_x,
            max_y - min_y,
            inset,
            // the pocket is the outline grown by the clearance, so the fit counts it too
            opts.padding.unwrap_or(0.0) + clearance,
        );
        if !grid_fits(gx, gy) {
            return Err(ApiError::Conflict(format!(
                "the tool needs a {gx}x{gy} grid, larger than the generator supports"
            )));
        }
        if opts.grid_x.is_none() {
            spec.grid_x = gx;
        }
        if opts.grid_y.is_none() {
            spec.grid_y = gy;
        }
    }

    refuse_whole_grid(spec.grid_x, spec.grid_y)?;
    let depth_override = effective_depth_override(None, tool.thickness_mm);
    let stations = cut_stations(&tool);
    let profile = if stations.is_empty() {
        None
    } else {
        Some(ToolProfile {
            axis_deg: tool.profile_axis_deg.unwrap_or(0.0),
            step_mm: tool.profile_step_mm.unwrap_or(0.1),
            stations: &stations,
            rotation_deg: 0.0,
        })
    };
    let holes = tool.finger_holes.clone();
    let tp = ToolPocket {
        outline: &tool.outline,
        holes: &[],
        clearance,
        depth_override,
        profile,
        finger_holes: &holes,
        smoothed: tool.smoothed,
        smooth_level: tool.smooth_level,
    };
    let pocket = pocket_for_tool(&tp, spec.grid_x, spec.grid_y)
        .ok_or_else(|| ApiError::Conflict("the tool outline produced no pocket".into()))?;
    let pocket = with_cross(pocket, Some(&tool));
    let bin = build_bin(&spec, &[pocket]).map_err(|e| ApiError::Internal(e.to_string()))?;
    let (stl, watertight) = bin
        .export()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let mut res = stl.into_response();
    let headers = [
        ("content-type", "model/stl".to_string()),
        ("x-sporvaerk-volume-mm3", format!("{:.4}", bin.volume())),
        ("x-sporvaerk-triangles", bin.num_tri().to_string()),
        ("x-sporvaerk-watertight", watertight.to_string()),
        (
            "x-sporvaerk-grid",
            format!("{}x{}", spec.grid_x, spec.grid_y),
        ),
        ("x-sporvaerk-inset-mm", format!("{:.4}", inset)),
        ("x-sporvaerk-interior-mm", interior_header(&spec)),
        (
            "x-sporvaerk-max-depth-mm",
            format!("{:.4}", sporvaerk_geom::max_pocket_depth(spec.height_units)),
        ),
    ];
    for (k, v) in headers {
        if let Ok(name) = axum::http::HeaderName::from_bytes(k.as_bytes())
            && let Ok(value) = axum::http::HeaderValue::from_str(&v)
        {
            res.headers_mut().insert(name, value);
        }
    }
    Ok(res)
}

/// Refuse a grid that is not a whole number of cells, or is over the size limit: a bin is
/// sized in whole 42 mm cells only, so a fractional `grid_x` or `grid_y` is a 409.
fn refuse_whole_grid(grid_x: f64, grid_y: f64) -> Result<(), ApiError> {
    if grid_x.fract() != 0.0 || grid_y.fract() != 0.0 {
        return Err(ApiError::Conflict(format!(
            "a {grid_x}x{grid_y} grid is not a whole number of cells: grid_x and grid_y must be whole"
        )));
    }
    require(
        grid_fits(grid_x, grid_y),
        &format!("a {grid_x}x{grid_y} grid is larger than the generator supports"),
    )
}

fn outline_bounds(points: &[Point]) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for p in points {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    (min_x, max_x, min_y, max_y)
}

/// Query a bin for one tool: any field omitted is chosen by the auto-size rule.
#[derive(Deserialize)]
pub struct BinForToolQuery {
    pub grid_x: Option<f64>,
    pub grid_y: Option<f64>,
    pub height_units: Option<f64>,
    pub magnets: Option<bool>,
    pub stacking_lip: Option<bool>,
    pub cutout_depth: Option<f64>,
    pub clearance: Option<f64>,
    /// Material kept between pockets and to the wall, mm. Defaults to 0.
    pub padding: Option<f64>,
    /// The bin's outer margin, mm: nothing is cut closer to the edge than this. Defaults to
    /// `DEFAULT_MARGIN_MM`.
    pub margin_mm: Option<f64>,
    /// The top-edge chamfer width in millimetres (0 = no bevel). Defaults to 0.
    pub cutout_chamfer: Option<f64>,
}

/// The tools to nest into one bin, plus the bin's options.
#[derive(Deserialize)]
pub struct NestRequest {
    /// The stored tool ids, in the order they should be packed.
    pub tool_ids: Vec<i64>,
    #[serde(default = "default_height_units")]
    pub height_units: f64,
    #[serde(default = "default_true")]
    pub magnets: bool,
    #[serde(default = "default_true")]
    pub stacking_lip: bool,
    #[serde(default)]
    pub cutout_depth: Option<f64>,
    /// Fit clearance around every pocket, mm. Defaults to 1.
    #[serde(default)]
    pub clearance: Option<f64>,
    /// Material kept between pockets and to the wall, mm. Defaults to 0.
    #[serde(default)]
    pub padding: f64,
    /// The top-edge chamfer width in millimetres (0 = no bevel). Defaults to 0.
    #[serde(default)]
    pub cutout_chamfer: f64,
    /// The bin's outer margin, mm: nothing is cut closer to the edge than this. Defaults to
    /// `DEFAULT_MARGIN_MM`.
    #[serde(default = "default_margin")]
    pub margin_mm: f64,
    /// Bin-level finger channels, in bin-layout millimetres. Each centre is clamped into
    /// the wall keep-out (inset + clearance + padding) before it is cut.
    #[serde(default)]
    pub channels: Vec<sporvaerk_core::Cut>,
}

/// One tool placed by hand: its pocket's bounding-box centre in the bin's layout frame
/// (millimetres from the bin's top-left, y down) and the quarter turn it sits at.
#[derive(Deserialize)]
pub struct Placement {
    pub tool_id: i64,
    pub x_mm: f64,
    pub y_mm: f64,
    #[serde(default)]
    pub rotation_deg: f64,
    /// Resized on the plane: the tool's outline, stations and finger holes grow by this.
    #[serde(default)]
    pub scale: Option<f64>,
    #[serde(default)]
    pub group: Option<u32>,
}

/// Refuse a placement turned by no finite angle, or resized beyond a tenth to ten times.
fn check_placements(placements: &[Placement]) -> Result<(), ApiError> {
    require(!placements.is_empty(), "placements must not be empty")?;
    for p in placements {
        if !p.rotation_deg.is_finite() {
            return Err(ApiError::Conflict(format!(
                "placement of tool {}: rotation_deg {} is not a finite angle",
                p.tool_id, p.rotation_deg
            )));
        }
        require(
            p.scale.is_none_or(|s| (0.1..=10.0).contains(&s)),
            "a placement's scale must be 0.1 to 10",
        )?;
    }
    Ok(())
}

/// A tool resized about its own origin. Thicknesses, so pocket depths, stay as measured.
fn scale_tool(tool: &mut sporvaerk_store::Tool, s: f64) {
    for p in &mut tool.outline {
        p.x *= s;
        p.y *= s;
    }
    for station in &mut tool.stations {
        station.u *= s;
    }
    for c in &mut tool.finger_holes {
        c.x *= s;
        c.y *= s;
        c.radius *= s;
        for size in [&mut c.width, &mut c.height, &mut c.corner_radius] {
            *size = size.map(|v| v * s);
        }
    }
}

/// The query of `POST /api/bins/layout`: `rings=1` answers the rings the cut makes as JSON
/// (what the 2D plane draws) instead of the STL.
#[derive(Deserialize)]
pub struct LayoutQuery {
    #[serde(default)]
    pub rings: Option<String>,
}

impl LayoutQuery {
    /// `rings=1` or `rings=true` (or a bare `rings`): answer the rings, not the STL.
    pub fn wants_rings(&self) -> bool {
        matches!(
            self.rings.as_deref(),
            Some("1") | Some("true") | Some("") | Some("yes")
        )
    }
}

/// A bin the caller lays out: the grid and options, plus one placement per pocket.
#[derive(Deserialize)]
pub struct LayoutRequest {
    /// Omitted (both) = fit the grid to the placed pockets with `auto_size` and centre the
    /// group in it; both present = the caller's grid, honoured as given.
    #[serde(default)]
    pub grid_x: Option<f64>,
    #[serde(default)]
    pub grid_y: Option<f64>,
    #[serde(default = "default_height_units")]
    pub height_units: f64,
    #[serde(default = "default_true")]
    pub magnets: bool,
    #[serde(default = "default_true")]
    pub stacking_lip: bool,
    #[serde(default)]
    pub cutout_depth: Option<f64>,
    #[serde(default)]
    pub clearance: Option<f64>,
    /// Material kept between pockets and to the wall, mm. Defaults to 0.
    #[serde(default)]
    pub padding: f64,
    /// Keep pockets apart. Off leaves them where they were put, overlapping or not.
    #[serde(default = "default_true")]
    pub collide: bool,
    #[serde(default)]
    pub cutout_chamfer: f64,
    /// The bin's outer margin, mm: nothing is cut closer to the edge than this. Defaults to
    /// `DEFAULT_MARGIN_MM`.
    #[serde(default = "default_margin")]
    pub margin_mm: f64,
    /// Bin-level finger channels, in bin-layout millimetres; each centre is clamped into
    /// the wall keep-out before it is cut.
    #[serde(default)]
    pub channels: Vec<sporvaerk_core::Cut>,
    /// Text labels on the bin's top face, raised or engraved.
    #[serde(default)]
    pub labels: Vec<sporvaerk_geom::spec::Label>,
    #[serde(default)]
    pub placements: Vec<Placement>,
}

fn default_height_units() -> f64 {
    4.0
}

fn default_true() -> bool {
    true
}

fn default_margin() -> f64 {
    DEFAULT_MARGIN_MM
}

/// The interior the answer's cut was clipped to, in the layout frame, as
/// `min_x:min_y:max_x:max_y` — the rectangle the UI draws as the keep-out and clips to.
/// Three decimals: the plane draws in millimetres and a ring of 150 points stays small.
fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// The rings the layout cut, as the 2D plane draws them: each pocket's cross-section grown
/// by the fit clearance and clipped to the interior, in the layout frame (mm from the bin's
/// top-left, y down), with the clamped channels, the interior rect and the resolved
/// placements.
fn rings_answer(
    spec: &BinSpec,
    resolved: &[(i64, f64, f64, f64)],
    pockets: &[Pocket],
    padding: f64,
) -> serde_json::Value {
    let (min_x, min_y, max_x, max_y) = interior_layout_rect(spec);
    let pockets_json: Vec<serde_json::Value> = resolved
        .iter()
        .zip(pockets.iter())
        .map(
            |((id, _, _, _), p)| match sporvaerk_geom::pocket_rings(p, spec) {
                Some((outer, holes)) => serde_json::json!({
                    "tool_id": id,
                    "outer": outer.iter().map(|q| [round3(q.x), round3(q.y)]).collect::<Vec<_>>(),
                    "holes": holes
                        .iter()
                        .map(|r| r.iter().map(|q| [round3(q.x), round3(q.y)]).collect::<Vec<_>>())
                        .collect::<Vec<_>>(),
                    "margin": sporvaerk_geom::margin_ring(&p.points, padding.max(0.0) / 2.0)
                        .map(|r| r.iter().map(|q| [round3(q.x), round3(q.y)]).collect::<Vec<_>>())
                        .unwrap_or_default(),
                }),
                None => {
                    serde_json::json!({ "tool_id": id, "outer": [], "holes": [], "margin": [] })
                }
            },
        )
        .collect();
    serde_json::json!({
        "grid": format!("{}x{}", spec.grid_x, spec.grid_y),
        "interior": [round3(min_x), round3(min_y), round3(max_x), round3(max_y)],
        "placements": resolved
            .iter()
            .map(|(id, x, y, rot)| serde_json::json!({
                "tool_id": id, "x_mm": round3(*x), "y_mm": round3(*y), "rotation_deg": rot,
            }))
            .collect::<Vec<_>>(),
        "pockets": pockets_json,
        "channels": spec.channels,
    })
}

fn interior_header(spec: &BinSpec) -> String {
    let (min_x, min_y, max_x, max_y) = interior_layout_rect(spec);
    format!("{min_x:.4}:{min_y:.4}:{max_x:.4}:{max_y:.4}")
}

/// The widest size a caller may name, mm: the span of the largest bin.
const MAX_SIZE_MM: f64 = sporvaerk_core::MAX_BIN_GRID_UNITS * sporvaerk_core::GRID_MM;
/// The widest magnet hole that keeps a 1 mm wall inside the bottom face of a cell's foot, mm.
const MAX_MAGNET_DIAMETER: f64 = 7.6;

fn require(ok: bool, message: &str) -> Result<(), ApiError> {
    ok.then_some(())
        .ok_or_else(|| ApiError::Conflict(message.into()))
}

fn check_clearance(clearance: f64) -> Result<(), ApiError> {
    require(
        (0.0..=MAX_SIZE_MM).contains(&clearance),
        "clearance is negative or larger than a bin",
    )
}

/// Refuse a cut with no size, or one wider than the largest bin, measured as it is cut.
fn check_cuts<'a>(cuts: impl IntoIterator<Item = &'a sporvaerk_core::Cut>) -> Result<(), ApiError> {
    let fits = |half: f64| half > 0.0 && half <= MAX_SIZE_MM / 2.0;
    let ok = cuts.into_iter().all(|c| {
        let (w, h) = c.half_extents();
        fits(w) && fits(h)
    });
    require(ok, "a notch or channel size is out of range")
}

/// Refuse a bin too low to take the shallowest pocket the depth rule cuts.
fn check_height(height_units: f64) -> Result<(), ApiError> {
    let min = sporvaerk_core::MIN_POCKET_DEPTH_MM;
    if sporvaerk_geom::max_pocket_depth(height_units) >= min {
        return Ok(());
    }
    Err(ApiError::Conflict(format!(
        "height_units {height_units} leaves no room for a {min} mm pocket"
    )))
}

/// Refuse an outer margin that is negative or not finite: the margin is space kept clear at
/// the wall, so it cannot be a debt.
fn check_margin(margin_mm: f64) -> Result<(), ApiError> {
    if !margin_mm.is_finite() || margin_mm < 0.0 {
        return Err(ApiError::Conflict(format!(
            "margin_mm must be zero or more, got {margin_mm}"
        )));
    }
    Ok(())
}

/// Shift a placement's centre so its pocket's bounding box stays inside the bin interior:
/// `[inset, extent - inset]` on each axis. A pocket larger than the interior is centred on it.
fn clamp_into_interior(pocket: &Pocket, interior: (f64, f64, f64, f64)) -> (f64, f64) {
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for pt in &pocket.points {
        min_x = min_x.min(pt.x);
        min_y = min_y.min(pt.y);
        max_x = max_x.max(pt.x);
        max_y = max_y.max(pt.y);
    }
    let axis = |lo: f64, hi: f64, min: f64, max: f64| -> f64 {
        if lo - min <= hi - max {
            0.0_f64.max(lo - min).min(hi - max)
        } else {
            ((lo + hi) - (min + max)) / 2.0
        }
    };
    let (lo_x, lo_y, hi_x, hi_y) = interior;
    (
        axis(lo_x, hi_x, min_x, max_x),
        axis(lo_y, hi_y, min_y, max_y),
    )
}

/// Nest several stored tools into one bin as small as the auto-size rule allows and return
/// the binary STL. The grid and each tool's quarter turn are reported in the headers.
async fn nest_bin(
    State(state): State<AppState>,
    Json(body): Json<NestRequest>,
) -> Result<Response, ApiError> {
    if body.tool_ids.is_empty() {
        return Err(ApiError::Conflict("tool_ids must not be empty".into()));
    }
    let tools: Vec<sporvaerk_store::Tool> = {
        let store = state
            .store
            .lock()
            .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
        let mut out = Vec::with_capacity(body.tool_ids.len());
        for id in &body.tool_ids {
            let t = store.get_tool(*id)?;
            if t.outline.len() < 3 {
                return Err(ApiError::Conflict(format!(
                    "tool {id} has no outline to nest"
                )));
            }
            out.push(t);
        }
        out
    };

    let clearance = body.clearance.unwrap_or(1.0);
    check_clearance(clearance)?;
    let cutout_depth = body.cutout_depth.unwrap_or(20.0);
    check_height(body.height_units)?;
    check_padding(body.padding)?;
    check_margin(body.margin_mm)?;
    // the inset rule: the wall/lip rule, or the outer margin when that is larger
    let inset = interior_inset(1.6, body.stacking_lip, body.margin_mm);

    // per-tool profile stations, kept alive for the borrow into NestTool
    let profiles: Vec<_> = tools.iter().map(cut_stations).collect();

    let nest_inputs: Vec<NestTool> = tools
        .iter()
        .zip(profiles.iter())
        .map(|(t, stations)| NestTool {
            id: t.id,
            outline: &t.outline,
            holes: &[],
            clearance,
            smoothed: t.smoothed,
            smooth_level: t.smooth_level,
            depth_override: sporvaerk_core::effective_depth_override(None, t.thickness_mm),
            profile: if stations.is_empty() {
                None
            } else {
                Some((
                    stations.as_slice(),
                    t.profile_axis_deg.unwrap_or(0.0),
                    t.profile_step_mm.unwrap_or(0.1),
                ))
            },
        })
        .collect();

    let layout = nest_placed_tools(&nest_inputs, body.padding, inset)
        .ok_or_else(|| ApiError::Conflict("the tools could not be nested".into()))?;
    if !sporvaerk_core::grid_fits(layout.grid_x, layout.grid_y) {
        return Err(ApiError::Conflict(format!(
            "nesting these tools needs a {}x{} grid, larger than the generator supports",
            layout.grid_x, layout.grid_y
        )));
    }
    // each pocket keeps its own depth: the tool's thickness when it has one
    let pockets: Vec<Pocket> = layout
        .results
        .iter()
        .map(|r| {
            let t = tools.iter().find(|t| t.id == r.id);
            let mut p = with_cross(r.pocket.clone(), t);
            p.depth_override = p.depth_override.or_else(|| {
                sporvaerk_core::effective_depth_override(None, t.and_then(|t| t.thickness_mm))
            });
            p
        })
        .collect();

    // a channel belongs to the bin: nest and optimise move the tools but not the channel,
    // so each centre is clamped into the wall keep-out before it is cut
    check_channel_depths(&body.channels)?;
    let margin = inset + clearance + body.padding;
    let channels: Vec<sporvaerk_core::Cut> = body
        .channels
        .iter()
        .map(|c| {
            let extent = c.half_extents();
            let (lo_x, hi_x, lo_y, hi_y) = sporvaerk_core::channel_centre_bounds(
                extent.0,
                extent.1,
                layout.grid_x,
                layout.grid_y,
                margin,
            );
            let mut shifted = c.clone();
            shifted.x = sporvaerk_core::clamp_channel_centre(c.x, lo_x, hi_x);
            shifted.y = sporvaerk_core::clamp_channel_centre(c.y, lo_y, hi_y);
            shifted
        })
        .collect();

    let spec = BinSpec {
        grid_x: layout.grid_x,
        grid_y: layout.grid_y,
        height_units: body.height_units,
        magnets: body.magnets,
        stacking_lip: body.stacking_lip,
        cutout_depth,
        cutout_chamfer: body.cutout_chamfer,
        margin_mm: body.margin_mm,
        channels,
        ..BinSpec::default()
    };
    let bin = build_bin(&spec, &pockets).map_err(|e| ApiError::Internal(e.to_string()))?;
    let (stl, watertight) = bin
        .export()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let mut res = stl.into_response();
    let rotations: Vec<String> = layout
        .results
        .iter()
        .map(|r| format!("{}:{}", r.id, r.rotation))
        .collect();
    let headers = [
        ("content-type", "model/stl".to_string()),
        ("x-sporvaerk-volume-mm3", format!("{:.4}", bin.volume())),
        ("x-sporvaerk-triangles", bin.num_tri().to_string()),
        ("x-sporvaerk-watertight", watertight.to_string()),
        (
            "x-sporvaerk-grid",
            format!("{}x{}", layout.grid_x, layout.grid_y),
        ),
        ("x-sporvaerk-rotations", rotations.join(",")),
        ("x-sporvaerk-interior-mm", interior_header(&spec)),
        (
            "x-sporvaerk-max-depth-mm",
            format!("{:.4}", sporvaerk_geom::max_pocket_depth(body.height_units)),
        ),
    ];
    for (k, v) in headers {
        if let Ok(name) = axum::http::HeaderName::from_bytes(k.as_bytes())
            && let Ok(value) = axum::http::HeaderValue::from_str(&v)
        {
            res.headers_mut().insert(name, value);
        }
    }
    Ok(res)
}

/// A bin to generate: the spec plus the pockets to cut.
#[derive(Deserialize)]
pub struct GenerateBin {
    #[serde(flatten)]
    pub spec: BinSpec,
    #[serde(default)]
    pub pockets: Vec<Pocket>,
}

/// Build a bin from placements the caller names: every pocket at its own centre and quarter
/// turn. The rule (clearance, inset, grid) stays in core/geom; this route only carries the
/// named positions into the generator and returns the STL with what was proven in the headers.
/// Refuse a padding that is negative or not finite: padding is material kept around the
/// pockets, so it cannot be a debt.
fn check_padding(padding: f64) -> Result<(), ApiError> {
    if !padding.is_finite() || padding < 0.0 {
        return Err(ApiError::Conflict(format!(
            "padding must be zero or more, got {padding}"
        )));
    }
    Ok(())
}

/// Refuse a channel whose depth override is not a positive finite number. The geometry would
/// otherwise floor it silently at 5 mm (clamp_pocket_depth), which is a wrong depth, not a
/// refusal — the same rule `set_finger_holes` applies to a finger hole's override.
fn check_channel_depths(channels: &[sporvaerk_core::Cut]) -> Result<(), ApiError> {
    check_cuts(channels)?;
    for (i, c) in channels.iter().enumerate() {
        if let Some(d) = c.depth_override
            && (d <= 0.0 || !d.is_finite())
        {
            return Err(ApiError::Conflict(format!(
                "channel {i}: depth_override must be positive, got {d}"
            )));
        }
    }
    Ok(())
}

async fn layout_bin(
    State(state): State<AppState>,
    Query(q): Query<LayoutQuery>,
    Json(body): Json<LayoutRequest>,
) -> Result<Response, ApiError> {
    check_height(body.height_units)?;
    check_padding(body.padding)?;
    check_placements(&body.placements)?;
    let named_grid = match (body.grid_x, body.grid_y) {
        (Some(x), Some(y)) => {
            if x <= 0.0 || y <= 0.0 {
                return Err(ApiError::Conflict(
                    "grid_x, grid_y and height_units must be positive".into(),
                ));
            }
            refuse_whole_grid(x, y)?;
            Some((x, y))
        }
        (None, None) => None,
        _ => {
            return Err(ApiError::Conflict(
                "grid_x and grid_y go together: give both or neither".into(),
            ));
        }
    };

    let tools: Vec<sporvaerk_store::Tool> = {
        let store = state.lock_store()?;
        let mut out = Vec::with_capacity(body.placements.len());
        for p in &body.placements {
            let mut t = store.get_tool(p.tool_id)?;
            if t.outline.len() < 3 {
                return Err(ApiError::Conflict(format!(
                    "tool {} has no outline to place",
                    p.tool_id
                )));
            }
            scale_tool(&mut t, p.scale.unwrap_or(1.0));
            out.push(t);
        }
        out
    };

    let clearance = body.clearance.unwrap_or(1.0);
    check_clearance(clearance)?;
    let cutout_depth = body.cutout_depth.unwrap_or(20.0);

    // The resolved placements: the caller's centres, after a fit has centred the group.
    let mut resolved: Vec<(i64, f64, f64, f64)> = body
        .placements
        .iter()
        .map(|p| (p.tool_id, p.x_mm, p.y_mm, p.rotation_deg.rem_euclid(360.0)))
        .collect();

    let build = |resolved: &[(i64, f64, f64, f64)]| -> Result<Vec<Pocket>, ApiError> {
        let mut pockets: Vec<Pocket> = Vec::with_capacity(tools.len());
        for (tool, (_, x, y, rot)) in tools.iter().zip(resolved.iter()) {
            let stations = cut_stations(tool);
            let profile = if stations.is_empty() {
                None
            } else {
                Some(ToolProfile {
                    axis_deg: tool.profile_axis_deg.unwrap_or(0.0),
                    step_mm: tool.profile_step_mm.unwrap_or(0.1),
                    stations: &stations,
                    rotation_deg: *rot,
                })
            };
            let tp = ToolPocket {
                outline: &tool.outline,
                holes: &[],
                clearance,
                depth_override: sporvaerk_core::effective_depth_override(None, tool.thickness_mm),
                profile,
                finger_holes: &tool.finger_holes,
                smoothed: tool.smoothed,
                smooth_level: tool.smooth_level,
            };
            let pocket = placed_pocket(&tp, (*x, *y), *rot).ok_or_else(|| {
                ApiError::Conflict(format!(
                    "tool {} produced no pocket at that placement",
                    tool.id
                ))
            })?;
            pockets.push(with_cross(pocket, Some(tool)));
        }
        Ok(pockets)
    };

    check_margin(body.margin_mm)?;
    let inset = interior_inset(1.6, body.stacking_lip, body.margin_mm);
    let (grid_x, grid_y, pockets) = match named_grid {
        Some((gx, gy)) => {
            // the margin is a limit: pull every pocket's bounding box inside the interior of
            // the named grid (a pocket larger than the interior is centred on it)
            let interior = interior_layout_rect(&BinSpec {
                grid_x: gx,
                grid_y: gy,
                stacking_lip: body.stacking_lip,
                margin_mm: body.margin_mm,
                ..BinSpec::default()
            });
            let first = build(&resolved)?;
            for (r, pocket) in resolved.iter_mut().zip(first.iter()) {
                let (dx, dy) = clamp_into_interior(pocket, interior);
                r.1 += dx;
                r.2 += dy;
            }
            // the tool margin: each pocket's footprint (grown by half the padding) stays
            // inside the interior and no two footprints overlap — two tools share the band
            let clamped = build(&resolved)?;
            let shifts = if body.collide {
                tool_margin_shifts(&clamped, body.padding, Some(interior)).ok_or_else(|| {
                    ApiError::Conflict(format!(
                        "the tools cannot keep a {} mm margin in this bin",
                        body.padding
                    ))
                })?
            } else {
                Vec::new()
            };
            for (r, (dx, dy)) in resolved.iter_mut().zip(shifts.iter()) {
                r.1 += dx;
                r.2 += dy;
            }
            let pockets = build(&resolved)?;
            (gx, gy, pockets)
        }
        None => {
            // Fit the grid to the placed pockets with the same rule the nest route uses
            // (auto_size over the pocket bounds, with the interior inset and the padding).
            let first = build(&resolved)?;
            // separate the pockets by the tool margin before the grid is fitted to them
            let shifts = if body.collide {
                tool_margin_shifts(&first, body.padding, None).ok_or_else(|| {
                    ApiError::Conflict(format!(
                        "the tools cannot keep a {} mm margin",
                        body.padding
                    ))
                })?
            } else {
                Vec::new()
            };
            for (r, (dx, dy)) in resolved.iter_mut().zip(shifts.iter()) {
                r.1 += dx;
                r.2 += dy;
            }
            let first = build(&resolved)?;
            let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
            let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
            for pocket in &first {
                for pt in &pocket.points {
                    min_x = min_x.min(pt.x);
                    min_y = min_y.min(pt.y);
                    max_x = max_x.max(pt.x);
                    max_y = max_y.max(pt.y);
                }
            }
            let (gx, gy) = auto_size(max_x - min_x, max_y - min_y, inset, body.padding);
            if !sporvaerk_core::grid_fits(gx, gy) {
                return Err(ApiError::Conflict(format!(
                    "the placed tools need a {}x{} grid, larger than the generator supports",
                    gx, gy
                )));
            }
            // centre the group in the fitted grid and rebuild the pockets there
            let dx = gx * sporvaerk_core::GRID_MM / 2.0 - (min_x + max_x) / 2.0;
            let dy = gy * sporvaerk_core::GRID_MM / 2.0 - (min_y + max_y) / 2.0;
            for r in resolved.iter_mut() {
                r.1 += dx;
                r.2 += dy;
            }
            let pockets = build(&resolved)?;
            (gx, gy, pockets)
        }
    };

    check_channel_depths(&body.channels)?;
    // a channel pinned to a placed tool is carried by that tool's move: the rigid motion
    // from the requested placement to the resolved one, applied to the channel and its turn
    let carried: Vec<sporvaerk_core::Cut> = body
        .channels
        .iter()
        .map(|c| match c.pinned_to {
            Some(pin) => {
                let req = body.placements.iter().find(|p| p.tool_id == pin);
                let res = resolved.iter().find(|r| r.0 == pin);
                match (req, res) {
                    (Some(req), Some(res)) => {
                        let drot = res.3 - req.rotation_deg;
                        let (dx, dy) = (res.1 - req.x_mm, res.2 - req.y_mm);
                        if dx.abs() < 1e-12 && dy.abs() < 1e-12 && drot.abs() < 1e-12 {
                            c.clone()
                        } else {
                            let rad = drot.to_radians();
                            let (s, co) = (rad.sin(), rad.cos());
                            let ox = c.x - req.x_mm;
                            let oy = c.y - req.y_mm;
                            let mut moved = c.clone();
                            moved.x = res.1 + ox * co - oy * s;
                            moved.y = res.2 + ox * s + oy * co;
                            moved.rotation = c.rotation + drot;
                            moved
                        }
                    }
                    // pinned to a tool that is not on the board: the pin is dropped
                    _ => {
                        let mut free = c.clone();
                        free.pinned_to = None;
                        free
                    }
                }
            }
            None => c.clone(),
        })
        .collect();

    // a channel belongs to the bin, not a tool: clamp each centre into the wall keep-out
    // with the same rule the nest route applies, so a channel cannot breach the wall
    let margin = inset + clearance + body.padding;
    let channels: Vec<sporvaerk_core::Cut> = carried
        .iter()
        .map(|c| {
            let extent = c.half_extents();
            let (lo_x, hi_x, lo_y, hi_y) =
                sporvaerk_core::channel_centre_bounds(extent.0, extent.1, grid_x, grid_y, margin);
            let mut shifted = c.clone();
            shifted.x = sporvaerk_core::clamp_channel_centre(c.x, lo_x, hi_x);
            shifted.y = sporvaerk_core::clamp_channel_centre(c.y, lo_y, hi_y);
            shifted
        })
        .collect();
    let spec = BinSpec {
        grid_x,
        grid_y,
        height_units: body.height_units,
        magnets: body.magnets,
        stacking_lip: body.stacking_lip,
        cutout_depth,
        cutout_chamfer: body.cutout_chamfer,
        margin_mm: body.margin_mm,
        channels,
        labels: body.labels.clone(),
        ..BinSpec::default()
    };
    if q.wants_rings() {
        return Ok(Json(rings_answer(&spec, &resolved, &pockets, body.padding)).into_response());
    }
    let bin = build_bin(&spec, &pockets).map_err(|e| ApiError::Internal(e.to_string()))?;
    let (stl, watertight) = bin
        .export()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let rotations: Vec<String> = resolved
        .iter()
        .map(|(id, _, _, rot)| format!("{id}:{rot}"))
        .collect();
    // what the API actually built: the placements after a fit has centred the group
    let placed: Vec<String> = resolved
        .iter()
        .map(|(id, x, y, rot)| format!("{id}:{x:.4}:{y:.4}:{rot}"))
        .collect();
    let mut res = stl.into_response();
    let headers = [
        ("content-type", "model/stl".to_string()),
        ("x-sporvaerk-volume-mm3", format!("{:.4}", bin.volume())),
        ("x-sporvaerk-triangles", bin.num_tri().to_string()),
        ("x-sporvaerk-watertight", watertight.to_string()),
        ("x-sporvaerk-grid", format!("{}x{}", grid_x, grid_y)),
        ("x-sporvaerk-rotations", rotations.join(",")),
        ("x-sporvaerk-placements", placed.join(",")),
        ("x-sporvaerk-inset-mm", format!("{:.4}", inset)),
        ("x-sporvaerk-interior-mm", interior_header(&spec)),
        (
            "x-sporvaerk-max-depth-mm",
            format!("{:.4}", sporvaerk_geom::max_pocket_depth(spec.height_units)),
        ),
    ];
    for (k, v) in headers {
        if let Ok(name) = axum::http::HeaderName::from_bytes(k.as_bytes())
            && let Ok(value) = axum::http::HeaderValue::from_str(&v)
        {
            res.headers_mut().insert(name, value);
        }
    }
    Ok(res)
}

/// The query of `GET /api/bins`: all stored bins, or the ones whose board holds a tool.
#[derive(Deserialize)]
pub struct BinListQuery {
    pub tool_id: Option<i64>,
}

/// A bin to store: its grid, its options and its placements. The grid is required here — a
/// stored bin keeps the numbered grid the answer reported, never the "fit" intent (a fit
/// re-centres the group, so storing it would move a dragged tool on reload).
#[derive(Deserialize)]
pub struct BinBody {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub grid_x: Option<f64>,
    #[serde(default)]
    pub grid_y: Option<f64>,
    #[serde(default = "default_height_units")]
    pub height_units: f64,
    #[serde(default = "default_true")]
    pub magnets: bool,
    #[serde(default = "default_true")]
    pub stacking_lip: bool,
    #[serde(default)]
    pub cutout_depth: Option<f64>,
    #[serde(default)]
    pub clearance: Option<f64>,
    /// Material kept between pockets and to the wall, mm. Defaults to 0.
    #[serde(default)]
    pub padding: f64,
    /// Keep pockets apart. Off leaves them where they were put, overlapping or not.
    #[serde(default = "default_true")]
    pub collide: bool,
    #[serde(default)]
    pub cutout_chamfer: f64,
    /// The bin's outer margin, mm: nothing is cut closer to the edge than this. Defaults to
    /// `DEFAULT_MARGIN_MM`.
    #[serde(default = "default_margin")]
    pub margin_mm: f64,
    /// Kept with the bin for the UI: the grid stays instead of resizing to its contents.
    #[serde(default)]
    pub fixed_size: bool,
    /// Bin-level finger channels, in bin-layout millimetres; each centre is clamped into
    /// the wall keep-out before it is cut.
    #[serde(default)]
    pub channels: Vec<sporvaerk_core::Cut>,
    /// Text labels on the bin's top face, raised or engraved.
    #[serde(default)]
    pub labels: Vec<sporvaerk_geom::spec::Label>,
    #[serde(default)]
    pub placements: Vec<Placement>,
}

/// Check a bin body with the same rules `POST /api/bins/layout` applies, then read it as a
/// `BinDraft` for the store.
fn bin_draft(body: &BinBody) -> Result<BinDraft, ApiError> {
    let (Some(grid_x), Some(grid_y)) = (body.grid_x, body.grid_y) else {
        return Err(ApiError::Conflict(
            "a stored bin needs grid_x and grid_y".into(),
        ));
    };
    if grid_x <= 0.0 || grid_y <= 0.0 || body.height_units <= 0.0 {
        return Err(ApiError::Conflict(
            "grid_x, grid_y and height_units must be positive".into(),
        ));
    }
    check_height(body.height_units)?;
    check_clearance(body.clearance.unwrap_or(1.0))?;
    refuse_whole_grid(grid_x, grid_y)?;
    check_padding(body.padding)?;
    check_margin(body.margin_mm)?;
    check_placements(&body.placements)?;
    let placements = body
        .placements
        .iter()
        .map(|p| StoredPlacement {
            tool_id: p.tool_id,
            x_mm: p.x_mm,
            y_mm: p.y_mm,
            rotation_deg: p.rotation_deg.rem_euclid(360.0),
            scale: p.scale,
            group: p.group,
        })
        .collect();
    Ok(BinDraft {
        name: body.name.trim().to_string(),
        grid_x,
        grid_y,
        height_units: body.height_units,
        magnets: body.magnets,
        stacking_lip: body.stacking_lip,
        cutout_depth: body.cutout_depth.unwrap_or(20.0),
        clearance: body.clearance.unwrap_or(1.0),
        cutout_chamfer: body.cutout_chamfer,
        padding: body.padding,
        margin_mm: body.margin_mm,
        fixed_size: body.fixed_size,
        collide: body.collide,
        placements,
        channels: body.channels.clone(),
        labels: body
            .labels
            .iter()
            .map(|l| serde_json::to_value(l).unwrap_or_default())
            .collect(),
    })
}

/// A store `NotFound` names a bin here, not a tool.
fn bin_store_err(err: StoreError) -> ApiError {
    match err {
        StoreError::NotFound(id) => ApiError::NotFound(format!("no bin with id {id}")),
        other => ApiError::Internal(other.to_string()),
    }
}

/// Store a bin: its grid, options and placements; answers 201 with the stored row.
async fn create_bin(
    State(state): State<AppState>,
    Json(body): Json<BinBody>,
) -> Result<(StatusCode, Json<Bin>), ApiError> {
    let draft = bin_draft(&body)?;
    let mut store = state.lock_store()?;
    let bin = store.create_bin(&draft).map_err(bin_store_err)?;
    Ok((StatusCode::CREATED, Json(bin)))
}

/// Every stored bin, oldest first; `?tool_id=` keeps the ones whose board holds that tool.
async fn list_bins(
    State(state): State<AppState>,
    Query(q): Query<BinListQuery>,
) -> Result<Json<Vec<Bin>>, ApiError> {
    let mut store = state.lock_store()?;
    let bins = store.list_bins(q.tool_id).map_err(bin_store_err)?;
    Ok(Json(bins))
}

/// One stored bin by id; a missing id is 404.
async fn get_bin(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Bin>, ApiError> {
    let mut store = state.lock_store()?;
    let bin = store.get_bin(id).map_err(bin_store_err)?;
    Ok(Json(bin))
}

/// Replace a stored bin's grid, options and placements; the id and created_at stay.
async fn replace_bin(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<BinBody>,
) -> Result<Json<Bin>, ApiError> {
    let draft = bin_draft(&body)?;
    let mut store = state.lock_store()?;
    let bin = store.replace_bin(id, &draft).map_err(bin_store_err)?;
    Ok(Json(bin))
}

/// Delete a stored bin; a missing id is 404.
async fn delete_bin(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let mut store = state.lock_store()?;
    if store.delete_bin(id).map_err(bin_store_err)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(format!("no bin with id {id}")))
    }
}

/// Generate a Gridfinity bin and return it as a binary STL. The headers carry what was
/// proven about the solid: its volume, its triangle count and whether the mesh is closed.
async fn generate_bin(Json(body): Json<GenerateBin>) -> Result<Response, ApiError> {
    if body.spec.grid_x <= 0.0 || body.spec.grid_y <= 0.0 || body.spec.height_units <= 0.0 {
        return Err(ApiError::Conflict(
            "grid_x, grid_y and height_units must be positive".into(),
        ));
    }
    check_height(body.spec.height_units)?;
    refuse_whole_grid(body.spec.grid_x, body.spec.grid_y)?;
    let spec = &body.spec;
    // a magnet hole stays inside the foot's bottom face and inside the base
    let size_ok = |v: f64, max: f64| v > 0.0 && v <= max;
    require(
        !spec.magnets
            || (size_ok(spec.magnet_diameter, MAX_MAGNET_DIAMETER)
                && size_ok(spec.magnet_depth, sporvaerk_geom::shell::GF_BASE_HEIGHT)),
        "the magnet size is out of range",
    )?;
    let holes = body.pockets.iter().flat_map(|p| &p.finger_holes);
    check_cuts(holes.chain(&spec.channels))?;
    let bin =
        build_bin(&body.spec, &body.pockets).map_err(|e| ApiError::Internal(e.to_string()))?;
    let (stl, watertight) = bin
        .export()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let headers = [
        ("content-type", "model/stl".to_string()),
        ("x-sporvaerk-volume-mm3", format!("{:.4}", bin.volume())),
        ("x-sporvaerk-triangles", bin.num_tri().to_string()),
        ("x-sporvaerk-watertight", watertight.to_string()),
        (
            "x-sporvaerk-max-depth-mm",
            format!(
                "{:.4}",
                sporvaerk_geom::max_pocket_depth(body.spec.height_units)
            ),
        ),
    ];
    let mut res = stl.into_response();
    for (k, v) in headers {
        if let Ok(name) = axum::http::HeaderName::from_bytes(k.as_bytes())
            && let Ok(value) = axum::http::HeaderValue::from_str(&v)
        {
            res.headers_mut().insert(name, value);
        }
    }
    Ok(res)
}

/// The API routes. Split out so the server can add a UI on top of them.
pub fn api_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/tools", get(list_tools).post(create_tool))
        .route("/api/tools/trash/empty", post(empty_trash))
        .route("/api/tools/{id}", get(get_tool).delete(delete_tool))
        .route("/api/tools/{id}/trash", post(trash_tool))
        .route("/api/tools/{id}/versions", post(new_version))
        .route("/api/tools/{id}/restore", post(restore_tool))
        .route("/api/tools/{id}/name", post(rename_tool))
        .route("/api/tools/{id}/thickness-profile", post(set_profile))
        .route("/api/tools/{id}/outline", post(set_outline))
        .route("/api/tools/{id}/finger-holes", post(set_finger_holes))
        .route("/api/tools/{id}/turn", post(turn_tool))
        .route("/api/tools/{id}/straighten", post(straighten_tool))
        .route("/api/tools/{id}/photos", get(photos::list))
        .route(
            "/api/tools/{id}/photos/{view}",
            get(photos::get_one)
                .put(photos::put_one)
                .delete(photos::delete_one)
                .layer(photos::photo_limit()),
        )
        .route("/api/bins/generate", post(generate_bin))
        .route("/api/tools/{id}/bin", post(bin_for_tool))
        .route("/api/bins/nest", post(nest_bin))
        .route("/api/bins/layout", post(layout_bin))
        .route("/api/foam/sheet", post(foam_api::sheet_manifest))
        .route("/api/foam/sheet.dxf", post(foam_api::sheet_dxf))
        .route("/api/foam/sheet.svg", post(foam_api::sheet_svg))
        .route("/api/tray/manifest", post(tray_api::tray_manifest))
        .route("/api/tray/stl", post(tray_api::tray_stl))
        .route("/api/tray2foam/sheet", post(tray2foam_api::sheet_manifest))
        .route("/api/tray2foam/sheet.dxf", post(tray2foam_api::sheet_dxf))
        .route("/api/tray2foam/sheet.svg", post(tray2foam_api::sheet_svg))
        .route("/api/tray/pocket/{i}", post(tray_api::tray_pocket_svg))
        .route("/api/bins", get(list_bins).post(create_bin))
        .route(
            "/api/bins/{id}",
            get(get_bin).put(replace_bin).delete(delete_bin),
        )
        .route(
            "/api/traces",
            post(trace_api::create_trace).layer(photos::photo_limit()),
        )
        .route(
            "/api/traces/{id}",
            get(trace_api::get_trace).delete(trace_api::delete_trace),
        )
        .route("/api/traces/{id}/sheet", post(trace_api::set_sheet))
        .route("/api/traces/{id}/reference", post(trace_api::set_reference))
        .route(
            "/api/traces/{id}/corrected",
            get(trace_api::corrected_preview),
        )
        .route("/api/traces/{id}/trace", post(trace_api::trace))
        .route("/api/traces/{id}/mask", get(trace_api::mask_preview))
        .route("/api/traces/{id}/photo", get(trace_api::photo))
        .route("/api/traces/{id}/outline", post(trace_api::set_outline))
        .route("/api/traces/{id}/smooth", post(trace_api::smooth))
        .route("/api/traces/{id}/to-tool", post(trace_api::to_tool))
        .with_state(state)
}

/// The router without a UI: `/health` plus the tools resource.
pub fn router(state: AppState) -> Router {
    api_router(state)
}

/// The router with the built UI served at `/`: a file from `ui_dir` when the path names one,
/// else `index.html` (SPA fallback) for a navigation, but never for `/api` or `/health` —
/// an unknown API path stays a 404 JSON error rather than silently answering with HTML.
pub fn router_with_ui(state: AppState, ui_dir: PathBuf) -> Router {
    let api = api_router(state);
    Router::new()
        .fallback(move |method: axum::http::Method, uri: Uri| {
            let dir = ui_dir.clone();
            async move { serve_ui(&dir, &method, &uri).await }
        })
        .with_state(())
        .merge(api)
}

/// Resolve a request path to a file inside `dir`, refusing `..` and absolute components.
fn safe_join(dir: &PathBuf, path: &str) -> Option<PathBuf> {
    let rel = path.trim_start_matches('/');
    if rel.is_empty() {
        return Some(dir.join("index.html"));
    }
    let mut out = PathBuf::from(dir);
    for part in std::path::Path::new(rel).components() {
        match part {
            Component::Normal(seg) => out.push(seg),
            _ => return None,
        }
    }
    Some(out)
}

async fn serve_ui(dir: &PathBuf, method: &axum::http::Method, uri: &Uri) -> Response {
    if *method != axum::http::Method::GET && *method != axum::http::Method::HEAD {
        return (StatusCode::METHOD_NOT_ALLOWED, "method not allowed").into_response();
    }
    let path = uri.path();
    if path.starts_with("/api/") || path == "/api" {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "not found" })),
        )
            .into_response();
    }
    let candidate = match safe_join(dir, path) {
        Some(p) => p,
        None => return (StatusCode::BAD_REQUEST, "bad path").into_response(),
    };
    // A file that exists: serve it. A navigation (no extension): index.html.
    let file = if candidate.is_file() {
        candidate
    } else if !path.rsplit('/').next().unwrap_or("").contains('.') {
        dir.join("index.html")
    } else {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    };
    match tokio::fs::read(&file).await {
        Ok(bytes) => {
            let ct = match file.extension().and_then(|e| e.to_str()) {
                Some("html") => "text/html; charset=utf-8",
                Some("js") => "text/javascript; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                Some("json") => "application/json",
                Some("svg") => "image/svg+xml",
                Some("png") => "image/png",
                Some("ico") => "image/x-icon",
                Some("woff2") => "font/woff2",
                Some("stl") => "model/stl",
                _ => "application/octet-stream",
            };
            ([("content-type", ct)], bytes).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_known_underside_sets_where_the_floor_sits() {
        let station = |u, thickness_mm| Station { u, thickness_mm };
        let tool = |under: Vec<f64>| Tool {
            id: 1,
            name: "hammer".into(),
            thickness_mm: None,
            stations: vec![station(0.0, 10.0), station(1.0, 30.0)],
            outline: Vec::new(),
            profile_axis_deg: None,
            profile_step_mm: None,
            profile_shape: Some(ProfileShape {
                under,
                ..Default::default()
            }),
            smoothed: true,
            smooth_level: 0.5,
            finger_holes: Vec::new(),
            purged: false,
            trace_id: None,
            family: 1,
            version: 1,
            frame_deg: 0.0,
        };
        let depths = |under| {
            let stations = cut_stations(&tool(under));
            let top = stations.iter().map(|s| s.thickness_mm).fold(0.0, f64::max);
            stations
                .iter()
                .map(|s| sporvaerk_core::depth_at(s.thickness_mm, top))
                .collect::<Vec<_>>()
        };
        // lying flat on its back: one level floor, the thin end does not hang in the air
        assert_eq!(depths(vec![5.0, 5.0]), vec![30.0, 30.0]);
        // a thin end held off the ground by the shape keeps its floor that much higher
        assert_eq!(depths(vec![10.0, 0.0]), vec![20.0, 30.0]);
        // nothing known: symmetric about the middle, as before
        assert_eq!(depths(Vec::new()), vec![20.0, 30.0]);
    }

    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn app() -> Router {
        let store = Store::open_in_memory().unwrap();
        router(AppState::new(store))
    }

    /// A stub masker: a solid white rectangle in the middle of the photo (a tool on the
    /// sheet), so the trace endpoints are exercised without the ONNX weights.
    struct StubMasker {
        rect: (u32, u32, u32, u32),
        jagged: bool,
        fail: bool,
        bump: bool,
    }

    impl StubMasker {
        fn new(rect: (u32, u32, u32, u32)) -> Self {
            Self {
                rect,
                jagged: false,
                fail: false,
                bump: false,
            }
        }

        /// A rectangle whose left and right edges carry 6 px sawtooth (0.6 mm at 0.1 mm/px):
        /// above the level-0 tolerance (0.3 mm) and below the level-1 one (1.5 mm).
        fn jagged(rect: (u32, u32, u32, u32)) -> Self {
            Self {
                rect,
                jagged: true,
                fail: false,
                bump: false,
            }
        }

        /// A rectangle with a 10 px one-sided bump on its right edge: asymmetric, and its
        /// principal axis is vertical, so symmetry can be enforced on it.
        fn asymmetric(rect: (u32, u32, u32, u32)) -> Self {
            Self {
                rect,
                jagged: true,
                fail: false,
                bump: true,
            }
        }
    }

    impl sporvaerk_trace::Masker for StubMasker {
        fn mask(
            &self,
            img: &image::RgbImage,
            _choice: sporvaerk_trace::ModelChoice,
        ) -> Result<image::GrayImage, String> {
            if self.fail {
                return Err("stub model failure".into());
            }
            let mut out = image::GrayImage::new(img.width(), img.height());
            let (x0, y0, x1, y1) = self.rect;
            for (x, y, p) in out.enumerate_pixels_mut() {
                let inside = if self.bump {
                    let body = (x0..x1).contains(&x) && (y0..y1).contains(&y);
                    let mid = (y0 + y1) / 2;
                    let bump = x >= x1 && x < x1 + 10 && (mid - 100..mid + 100).contains(&y);
                    body || bump
                } else if self.jagged {
                    // a 6 px tooth on the left and right edges every 10 rows
                    let tooth = if (y / 10) % 2 == 0 { 6 } else { 0 };
                    (y0..y1).contains(&y) && x >= x0 + tooth && x < x1 - tooth
                } else {
                    (x0..x1).contains(&x) && (y0..y1).contains(&y)
                };
                *p = image::Luma([if inside { 255 } else { 0 }]);
            }
            Ok(out)
        }
    }

    fn app_with_masker(rect: (u32, u32, u32, u32)) -> Router {
        let store = Store::open_in_memory().unwrap();
        router(AppState::with_masker(
            store,
            std::sync::Arc::new(StubMasker::new(rect)),
        ))
    }

    fn app_with_jagged_masker(rect: (u32, u32, u32, u32)) -> Router {
        let store = Store::open_in_memory().unwrap();
        router(AppState::with_masker(
            store,
            std::sync::Arc::new(StubMasker::jagged(rect)),
        ))
    }

    fn app_with_asymmetric_masker(rect: (u32, u32, u32, u32)) -> Router {
        let store = Store::open_in_memory().unwrap();
        router(AppState::with_masker(
            store,
            std::sync::Arc::new(StubMasker::asymmetric(rect)),
        ))
    }

    /// A small jpeg with a bright neutral sheet on a saturated dark background: a 200x280
    /// sheet inside a 300x400 photo.
    fn sheet_jpeg() -> Vec<u8> {
        let mut img = image::RgbImage::new(300, 400);
        for (x, y, p) in img.enumerate_pixels_mut() {
            let sheet = (50..250).contains(&x) && (60..340).contains(&y);
            *p = if sheet {
                image::Rgb([250, 250, 250])
            } else {
                image::Rgb([40, 40, 90])
            };
        }
        let mut buf = std::io::Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
        buf.into_inner()
    }

    async fn send(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(match body {
                Some(v) => Body::from(v.to_string()),
                None => Body::empty(),
            })
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json = if bytes.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, json)
    }

    #[tokio::test]
    async fn health_reports_ok_and_the_tool_count() {
        let app = app();
        let (status, json) = send(&app, "GET", "/health", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "ok");
        assert_eq!(json["tools"], 0);

        send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "Bahco" })),
        )
        .await;
        let (_, json) = send(&app, "GET", "/health", None).await;
        assert_eq!(json["tools"], 1);
    }

    #[tokio::test]
    async fn a_tool_is_created_listed_read_and_deleted() {
        let app = app();
        let (status, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "Bahco 2101G-160", "thickness_mm": 20.0 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let id = created["id"].as_i64().unwrap();

        let (_, list) = send(&app, "GET", "/api/tools", None).await;
        assert_eq!(list.as_array().unwrap().len(), 1);

        let (status, read) = send(&app, "GET", &format!("/api/tools/{id}"), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(read["name"], "Bahco 2101G-160");
        assert_eq!(read["thickness_mm"], 20.0);

        let (status, _) = send(&app, "DELETE", &format!("/api/tools/{id}"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);

        let (status, _) = send(&app, "GET", &format!("/api/tools/{id}"), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_tool_is_trashed_restored_and_purged() {
        let app = app();
        let (_, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "a" })),
        )
        .await;
        let id = created["id"].as_i64().unwrap();

        // trash -> out of the library, in the trash view
        let (status, _) = send(&app, "POST", &format!("/api/tools/{id}/trash"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, active) = send(&app, "GET", "/api/tools", None).await;
        assert_eq!(active.as_array().unwrap().len(), 0);
        let (_, trash) = send(&app, "GET", "/api/tools?trash=1", None).await;
        assert_eq!(trash.as_array().unwrap().len(), 1);
        assert_eq!(trash[0]["id"], id);

        // restore -> back in the library
        let (status, _) = send(&app, "POST", &format!("/api/tools/{id}/restore"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, active) = send(&app, "GET", "/api/tools", None).await;
        assert_eq!(active.as_array().unwrap().len(), 1);
        let (_, trash) = send(&app, "GET", "/api/tools?trash=1", None).await;
        assert_eq!(trash.as_array().unwrap().len(), 0);

        // trash again, then purge: the row is gone for good
        send(&app, "POST", &format!("/api/tools/{id}/trash"), None).await;
        let (status, _) = send(&app, "DELETE", &format!("/api/tools/{id}"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, trash) = send(&app, "GET", "/api/tools?trash=1", None).await;
        assert_eq!(trash.as_array().unwrap().len(), 0);
        let (status, _) = send(&app, "GET", &format!("/api/tools/{id}"), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn emptying_the_trash_purges_them_all() {
        let app = app();
        for name in ["a", "b", "c"] {
            let (_, created) = send(
                &app,
                "POST",
                "/api/tools",
                Some(serde_json::json!({ "name": name })),
            )
            .await;
            if name != "c" {
                let id = created["id"].as_i64().unwrap();
                send(&app, "POST", &format!("/api/tools/{id}/trash"), None).await;
            }
        }
        let (status, json) = send(&app, "POST", "/api/tools/trash/empty", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["purged"], 2);
        let (_, active) = send(&app, "GET", "/api/tools", None).await;
        assert_eq!(active.as_array().unwrap().len(), 1);
        assert_eq!(active[0]["name"], "c");
    }

    #[tokio::test]
    async fn the_trash_routes_answer_404_for_an_unknown_tool() {
        let app = app();
        for uri in ["/api/tools/999/trash", "/api/tools/999/restore"] {
            let (status, _) = send(&app, "POST", uri, None).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        }
    }

    #[tokio::test]
    async fn a_tool_is_renamed_over_http() {
        let app = app();
        let (_, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "old" })),
        )
        .await;
        let id = created["id"].as_i64().unwrap();

        let (status, json) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/name"),
            Some(serde_json::json!({ "name": "  new name  " })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["name"], "new name");
        assert_eq!(json["id"], id);

        let (_, list) = send(&app, "GET", "/api/tools", None).await;
        assert_eq!(list[0]["name"], "new name");

        // a blank name is refused, a missing tool is 404
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/name"),
            Some(serde_json::json!({ "name": "   " })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let (status, _) = send(
            &app,
            "POST",
            "/api/tools/9999/name",
            Some(serde_json::json!({ "name": "x" })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn an_empty_name_is_refused() {
        let app = app();
        let (status, json) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "   " })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(json["error"].as_str().unwrap().contains("name"));
    }

    #[tokio::test]
    async fn a_profile_is_stored_and_its_depths_follow_the_core_rule() {
        let app = app();
        let (_, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "driver" })),
        )
        .await;
        let id = created["id"].as_i64().unwrap();

        let (status, res) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/thickness-profile"),
            Some(serde_json::json!({
                "stations": [
                    { "u": 0.0, "thickness_mm": 33.0 },
                    { "u": 50.0, "thickness_mm": 13.0 }
                ],
                "step_mm": 2.0
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["t_max"], 33.0);
        // (33+33)/2 = 33 -> 34 at step 2; (33+13)/2 = 23 -> 24 at step 2.
        assert_eq!(res["depths"], serde_json::json!([34.0, 24.0]));
        assert_eq!(res["tool"]["stations"].as_array().unwrap().len(), 2);

        let (_, read) = send(&app, "GET", &format!("/api/tools/{id}"), None).await;
        assert_eq!(read["stations"].as_array().unwrap().len(), 2);
    }

    fn ui_fixture() -> (PathBuf, tempfile::TempDir) {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("index.html"),
            "<!doctype html><title>sporvaerk</title>",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("assets")).unwrap();
        std::fs::write(dir.path().join("assets/app.js"), "console.log('ui')").unwrap();
        (dir.path().to_path_buf(), dir)
    }

    #[tokio::test]
    async fn the_ui_is_served_with_an_spa_fallback_and_the_api_stays_json() {
        let (dir, _keep) = ui_fixture();
        let store = Store::open_in_memory().unwrap();
        let app = router_with_ui(AppState::new(store), dir);

        // a real asset
        let res = app
            .clone()
            .oneshot(Request::get("/assets/app.js").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert!(
            res.headers()
                .get("content-type")
                .unwrap()
                .to_str()
                .unwrap()
                .contains("javascript")
        );

        // a navigation falls back to index.html
        let res = app
            .clone()
            .oneshot(Request::get("/tools/1").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(
            String::from_utf8(body.to_vec())
                .unwrap()
                .contains("<title>sporvaerk</title>")
        );

        // an unknown API path stays a JSON 404, not HTML
        let res = app
            .clone()
            .oneshot(Request::get("/api/nope").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        assert!(
            res.headers()
                .get("content-type")
                .unwrap()
                .to_str()
                .unwrap()
                .contains("json")
        );

        // traversal is refused
        let res = app
            .clone()
            .oneshot(Request::get("/../etc/passwd").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert!(res.status() == StatusCode::BAD_REQUEST || res.status() == StatusCode::NOT_FOUND);

        // health still works beside the UI
        let res = app
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn a_profile_on_a_missing_tool_is_not_found() {
        let app = app();
        let (status, _) = send(
            &app,
            "POST",
            "/api/tools/99/thickness-profile",
            Some(serde_json::json!({ "stations": [] })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_generated_bin_is_an_stl_with_its_volume_and_watertightness_reported() {
        let app = app();
        let body = serde_json::json!({
            "grid_x": 2.0, "grid_y": 1.0, "height_units": 4.0,
            "magnets": false, "stacking_lip": false,
            "pockets": [{
                "points": [
                    {"x": 22.0, "y": 11.0}, {"x": 62.0, "y": 11.0},
                    {"x": 62.0, "y": 31.0}, {"x": 22.0, "y": 31.0}
                ]
            }]
        });
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/generate")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get("content-type").unwrap().to_str().unwrap(),
            "model/stl"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );
        let volume: f64 = res
            .headers()
            .get("x-sporvaerk-volume-mm3")
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        // a pocket removes exactly its own prism: compare the generated bin against the
        // same bin with no pocket, so the test never hard-codes a shell volume
        let bare = serde_json::json!({
            "grid_x": 2.0, "grid_y": 1.0, "height_units": 4.0,
            "magnets": false, "stacking_lip": false,
            "pockets": []
        });
        let bare_res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/generate")
                    .header("content-type", "application/json")
                    .body(Body::from(bare.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let bare_volume: f64 = bare_res
            .headers()
            .get("x-sporvaerk-volume-mm3")
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!(
            ((bare_volume - volume) - 40.0 * 20.0 * 20.0).abs() < 1e-3,
            "pocket cut {} != 16000",
            bare_volume - volume
        );
        let tri_header = res
            .headers()
            .get("x-sporvaerk-triangles")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.len() > 84);
        let tri_count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]);
        assert_eq!(tri_count.to_string(), tri_header);
        assert_eq!(bytes.len(), 84 + tri_count as usize * 50);
    }

    #[tokio::test]
    async fn a_bin_with_a_non_positive_grid_is_refused() {
        let app = app();
        let body = serde_json::json!({"grid_x": 0.0, "grid_y": 1.0, "height_units": 4.0});
        let res = app
            .oneshot(
                Request::post("/api/bins/generate")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_fractional_grid_is_refused() {
        let app = app();
        let body = serde_json::json!({"grid_x": 2.5, "grid_y": 1.0, "height_units": 4.0});
        let res = app
            .oneshot(
                Request::post("/api/bins/generate")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_stored_tool_becomes_an_auto_sized_bin() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -10.0}, {"x": 20.0, "y": -10.0},
            {"x": 20.0, "y": 10.0}, {"x": -20.0, "y": 10.0}
        ]);
        let (status, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "driver", "thickness_mm": 20.0, "outline": outline })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(created["outline"].as_array().unwrap().len(), 4);
        let id = created["id"].as_i64().unwrap();

        let res = app
            .clone()
            .oneshot(
                Request::post(format!("/api/tools/{id}/bin"))
                    .header("content-type", "application/json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get("content-type").unwrap().to_str().unwrap(),
            "model/stl"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );
        // 40 x 20 outline + 1 mm clearance each side = 42 x 22 pocket; with a 1.6 mm inset
        // and 0.5 mm margin that is 2 cells wide (42 + 3.2 + 0.5 = 45.7 > 42) and 1 tall
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-grid")
                .unwrap()
                .to_str()
                .unwrap(),
            "2x1"
        );
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.len() > 84);
    }

    #[tokio::test]
    async fn a_tool_without_an_outline_cannot_become_a_bin() {
        let app = app();
        let (_, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "no outline" })),
        )
        .await;
        let id = created["id"].as_i64().unwrap();
        let res = app
            .oneshot(
                Request::post(format!("/api/tools/{id}/bin"))
                    .header("content-type", "application/json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn the_smoothing_flag_changes_the_generated_bin() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -10.0}, {"x": 20.0, "y": -10.0},
            {"x": 20.0, "y": 10.0}, {"x": -20.0, "y": 10.0}
        ]);
        let (_, smoothed) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "s", "thickness_mm": 20.0, "outline": outline })),
        )
        .await;
        assert_eq!(smoothed["smoothed"], true, "smoothing defaults on");
        assert_eq!(smoothed["smooth_level"], 0.5);
        let (_, sharp) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "k", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        assert_eq!(sharp["smoothed"], false);

        let volume = |app: axum::Router, id: i64| async move {
            let res = app
                .oneshot(
                    Request::post(format!("/api/tools/{id}/bin"))
                        .header("content-type", "application/json")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            let v: f64 = res
                .headers()
                .get("x-sporvaerk-volume-mm3")
                .unwrap()
                .to_str()
                .unwrap()
                .parse()
                .unwrap();
            v
        };
        let vs = volume(app.clone(), smoothed["id"].as_i64().unwrap()).await;
        let vk = volume(app.clone(), sharp["id"].as_i64().unwrap()).await;
        // the smoothed pocket rounds the corners, so it cuts slightly less material
        assert!(vs > vk, "smoothed {vs} should be larger than sharp {vk}");
        // the sharp pocket is the 42 x 22 prism at 20 mm: the plain tool bin minus the
        // smoothed one is a rounding of the corners, never the reverse
        assert!(vs > vk, "smoothed {vs} must cut less than sharp {vk}");
        // both are valid closed solids
        assert!(vs > 0.0 && vk > 0.0);
    }

    async fn create_outlined(app: &axum::Router, name: &str, w: f64, h: f64) -> i64 {
        let outline = serde_json::json!([
            {"x": -w / 2.0, "y": -h / 2.0}, {"x": w / 2.0, "y": -h / 2.0},
            {"x": w / 2.0, "y": h / 2.0}, {"x": -w / 2.0, "y": h / 2.0}
        ]);
        let (status, created) = send(
            app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": name, "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        created["id"].as_i64().unwrap()
    }

    #[tokio::test]
    async fn the_one_tool_fit_leaves_room_for_the_clearance() {
        // 31 mm fits one cell bare; its 33 mm pocket does not fit the 31.5 mm interior
        let app = app();
        let id = create_outlined(&app, "a", 31.0, 20.0).await;
        let res = app
            .oneshot(
                Request::post(format!("/api/tools/{id}/bin"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.headers().get("x-sporvaerk-grid").unwrap(), "2x1");
    }

    #[tokio::test]
    async fn a_bin_too_low_for_the_shallowest_pocket_is_refused() {
        let body = serde_json::json!({ "grid_x": 1.0, "grid_y": 1.0, "height_units": 1.0 });
        let (status, _) = send(&app(), "POST", "/api/bins/generate", Some(body)).await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn an_oversized_grid_or_a_bad_size_is_refused() {
        let app = app();
        for (key, value) in [
            ("grid_x", serde_json::json!(30)),
            ("magnet_diameter", serde_json::json!(8)),
            (
                "channels",
                serde_json::json!([{ "x": 21, "y": 21, "radius": 0 }]),
            ),
        ] {
            let mut body = serde_json::json!({ "grid_x": 1, "grid_y": 1, "height_units": 4 });
            body[key] = value;
            let (status, _) = send(&app, "POST", "/api/bins/generate", Some(body)).await;
            assert_eq!(status, StatusCode::CONFLICT, "{key}");
        }
        let id = create_outlined(&app, "a", 40.0, 20.0).await;
        for query in ["clearance=-1", "grid_x=30"] {
            let uri = format!("/api/tools/{id}/bin?{query}");
            let (status, _) = send(&app, "POST", &uri, None).await;
            assert_eq!(status, StatusCode::CONFLICT, "{query}");
        }
    }

    #[tokio::test]
    async fn two_stored_tools_nest_into_one_three_by_one_bin() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let b = create_outlined(&app, "b", 40.0, 20.0).await;
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/nest")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({"tool_ids": [a, b]}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get("content-type").unwrap().to_str().unwrap(),
            "model/stl"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-grid")
                .unwrap()
                .to_str()
                .unwrap(),
            "3x1"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );
        let rot = res
            .headers()
            .get("x-sporvaerk-rotations")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert_eq!(rot, format!("{a}:0,{b}:0"));
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.len() > 84);
    }

    #[tokio::test]
    async fn a_placed_layout_builds_a_bin_at_the_named_centres() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0,
                            "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get("content-type").unwrap().to_str().unwrap(),
            "model/stl"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-grid")
                .unwrap()
                .to_str()
                .unwrap(),
            "2x1"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-rotations")
                .unwrap()
                .to_str()
                .unwrap(),
            format!("{a}:0")
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.len() > 84);
    }

    fn placement_header(res: &axum::http::Response<Body>) -> Vec<Vec<String>> {
        res.headers()
            .get("x-sporvaerk-placements")
            .expect("x-sporvaerk-placements header")
            .to_str()
            .unwrap()
            .split(',')
            .map(|p| p.split(':').map(|s| s.to_string()).collect())
            .collect()
    }

    #[tokio::test]
    async fn a_fitted_grid_holds_two_placed_tools() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let b = create_outlined(&app, "b", 40.0, 20.0).await;
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "placements": [
                                {"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0},
                                {"tool_id": b, "x_mm": 86.0, "y_mm": 21.0, "rotation_deg": 0.0}
                            ]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get("content-type").unwrap().to_str().unwrap(),
            "model/stl"
        );
        // two 42 x 22 pockets spanning x 21..107 (86 mm): 86 + 2*2.6 + 0.5 = 91.7 -> 3 units,
        // and 22 + 5.7 = 27.7 -> 1 unit
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-grid")
                .unwrap()
                .to_str()
                .unwrap(),
            "3x1"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-rotations")
                .unwrap()
                .to_str()
                .unwrap(),
            format!("{a}:0,{b}:0")
        );
        // the group (centre x 64) is centred in the 126 mm grid (centre 63): shifted by -1
        let placed = placement_header(&res);
        assert_eq!(placed.len(), 2);
        assert_eq!(placed[0][0], a.to_string());
        assert_eq!(placed[1][0], b.to_string());
        assert!(
            (placed[0][1].parse::<f64>().unwrap() - 41.0).abs() < 0.01,
            "a x {}",
            placed[0][1]
        );
        assert!(
            (placed[1][1].parse::<f64>().unwrap() - 85.0).abs() < 0.01,
            "b x {}",
            placed[1][1]
        );
        for row in &placed {
            assert!(
                (row[2].parse::<f64>().unwrap() - 21.0).abs() < 0.01,
                "y {}",
                row[2]
            );
            assert_eq!(row[3], "0");
        }
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.len() > 84);
    }

    #[tokio::test]
    async fn an_explicit_grid_overrides_the_fit() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let b = create_outlined(&app, "b", 40.0, 20.0).await;
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 4.0, "grid_y": 1.0,
                            "placements": [
                                {"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0},
                                {"tool_id": b, "x_mm": 86.0, "y_mm": 21.0, "rotation_deg": 0.0}
                            ]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-grid")
                .unwrap()
                .to_str()
                .unwrap(),
            "4x1"
        );
        // a named grid is not fitted: the placements stay exactly where the caller put them
        let placed = placement_header(&res);
        assert!((placed[0][1].parse::<f64>().unwrap() - 42.0).abs() < 0.01);
        assert!((placed[1][1].parse::<f64>().unwrap() - 86.0).abs() < 0.01);
    }

    #[tokio::test]
    async fn a_fit_beyond_the_generator_is_refused() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let b = create_outlined(&app, "b", 40.0, 20.0).await;
        // pockets span 1132 mm: 1132 + 5.7 = 1137.7 -> 28 units, past the 25-unit cap
        let (status, _) = send(
            &app,
            "POST",
            "/api/bins/layout",
            Some(serde_json::json!({
                "placements": [
                    {"tool_id": a, "x_mm": 10.0, "y_mm": 10.0, "rotation_deg": 0.0},
                    {"tool_id": b, "x_mm": 1100.0, "y_mm": 10.0, "rotation_deg": 0.0}
                ]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn one_grid_number_without_the_other_is_refused() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let (status, _) = send(
            &app,
            "POST",
            "/api/bins/layout",
            Some(serde_json::json!({
                "grid_x": 2.0,
                "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_layout_fit_takes_the_padding() {
        let app = app();
        // a 70 x 20 tool fits a 2x1 grid at padding 0; 5 mm of padding on each side needs 3x1
        // (margin_mm 0 keeps the outer margin out of the measurement: the wall/lip rule only)
        let a = create_outlined(&app, "a", 70.0, 20.0).await;
        for (padding, want) in [(0.0, "2x1"), (5.0, "3x1")] {
            let res = app
                .clone()
                .oneshot(
                    Request::post("/api/bins/layout")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            serde_json::json!({
                                "padding": padding,
                                "margin_mm": 0.0,
                                "placements": [{"tool_id": a, "x_mm": 0.0, "y_mm": 0.0, "rotation_deg": 0.0}]
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(
                res.headers()
                    .get("x-sporvaerk-grid")
                    .unwrap()
                    .to_str()
                    .unwrap(),
                want,
                "padding {padding}"
            );
        }
    }

    #[tokio::test]
    async fn a_channel_keeps_the_padding_from_the_wall() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let volume = |padding: f64| {
            let app = app.clone();
            async move {
                let res = app
                    .oneshot(
                        Request::post("/api/bins/layout")
                            .header("content-type", "application/json")
                            .body(Body::from(
                                serde_json::json!({
                                    "grid_x": 2.0, "grid_y": 2.0, "height_units": 4.0,
                                    "magnets": false, "stacking_lip": false, "padding": padding,
                                    "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}],
                                    // same row as the pocket: the padding pushes the scoop further
                                    // into the pocket, so the two cuts remove different material
                                    "channels": [{"x": 0.0, "y": 21.0, "radius": 6.0, "shape": "stadium",
                                                  "width": 40.0, "height": 12.0, "rotation": 0.0}]
                                })
                                .to_string(),
                            ))
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(res.status(), StatusCode::OK);
                res.headers()
                    .get("x-sporvaerk-volume-mm3")
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .parse::<f64>()
                    .unwrap()
            }
        };
        let none = volume(0.0).await;
        let padded = volume(5.0).await;
        assert!(
            (none - padded).abs() > 100.0,
            "padding must move the channel keep-out: {none} vs {padded}"
        );
    }

    #[tokio::test]
    async fn a_negative_padding_is_refused() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let (status, body) = send(
            &app,
            "POST",
            "/api/bins/layout",
            Some(serde_json::json!({
                "padding": -1.0,
                "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "layout: {body}");
        let (status, body) = send(
            &app,
            "POST",
            "/api/bins/nest",
            Some(serde_json::json!({"tool_ids": [a], "padding": -1.0})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "nest: {body}");
    }

    #[tokio::test]
    async fn a_bin_answer_reports_the_pocket_depth_ceiling() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // the deepest pocket the bin's height allows: height_units * 7 - 4.75 - 2
        for (height, want) in [(4.0, "21.2500"), (2.0, "7.2500")] {
            let res = app
                .clone()
                .oneshot(
                    Request::post("/api/bins/layout")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            serde_json::json!({
                                "grid_x": 2.0, "grid_y": 1.0, "height_units": height,
                                "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(
                res.headers()
                    .get("x-sporvaerk-max-depth-mm")
                    .expect("x-sporvaerk-max-depth-mm")
                    .to_str()
                    .unwrap(),
                want,
                "layout height_units {height}"
            );
        }
        // and the single-tool route reports the same ceiling
        let res = app
            .clone()
            .oneshot(
                Request::post(format!("/api/tools/{a}/bin?height_units=2"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-max-depth-mm")
                .expect("x-sporvaerk-max-depth-mm")
                .to_str()
                .unwrap(),
            "7.2500",
            "bin_for_tool height_units=2"
        );
    }

    #[tokio::test]
    async fn a_bin_answer_reports_the_inset_its_cut_kept() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // the layout route reports the inset it actually used: the default outer margin (5 mm)
        // when no margin is named, the wall/lip rule when the margin is 0, the margin itself
        // when it is larger than the rule
        for (lip, margin, want) in [
            (true, None, "5.0000"),
            (false, None, "5.0000"),
            (true, Some(0.0), "2.6000"),
            (false, Some(0.0), "1.6000"),
            (false, Some(8.0), "8.0000"),
        ] {
            let mut body = serde_json::json!({
                "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": lip,
                "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
            });
            if let Some(m) = margin {
                body["margin_mm"] = serde_json::json!(m);
            }
            let res = app
                .clone()
                .oneshot(
                    Request::post("/api/bins/layout")
                        .header("content-type", "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(
                res.headers()
                    .get("x-sporvaerk-inset-mm")
                    .expect("x-sporvaerk-inset-mm")
                    .to_str()
                    .unwrap(),
                want,
                "stacking_lip {lip} margin {margin:?}"
            );
        }
        // and the single-tool route reports the same number
        for (query, want) in [
            ("", "5.0000"),
            ("?margin_mm=0", "2.6000"),
            ("?stacking_lip=false&margin_mm=0", "1.6000"),
            ("?margin_mm=7.5", "7.5000"),
        ] {
            let res = app
                .clone()
                .oneshot(
                    Request::post(format!("/api/tools/{a}/bin{query}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(
                res.headers()
                    .get("x-sporvaerk-inset-mm")
                    .expect("x-sporvaerk-inset-mm")
                    .to_str()
                    .unwrap(),
                want,
                "bin_for_tool {query}"
            );
        }
    }

    #[tokio::test]
    async fn a_placement_outside_the_margin_is_pulled_in() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // a 42 x 22 pocket (outline 40 x 20, clearance 1) sent at x = 2 in a 2 x 1 bin: the
        // default 5 mm margin pulls its centre to 5 + 21 = 26, and the bin is watertight
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false,
                            "placements": [{"tool_id": a, "x_mm": 2.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-placements")
                .expect("x-sporvaerk-placements")
                .to_str()
                .unwrap(),
            format!("{a}:26.2500:21.0000:0"),
            "the pocket is pulled 5 mm off the wall"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .expect("x-sporvaerk-watertight")
                .to_str()
                .unwrap(),
            "true"
        );
        // with margin_mm 0 the wall rule (1.6 mm) is the limit: the centre moves to 1.6 + 21
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false, "margin_mm": 0.0,
                            "placements": [{"tool_id": a, "x_mm": 2.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-placements")
                .expect("x-sporvaerk-placements")
                .to_str()
                .unwrap(),
            format!("{a}:22.8500:21.0000:0"),
            "margin 0 keeps the wall rule"
        );
    }

    #[tokio::test]
    async fn a_bin_answer_reports_the_interior_its_cut_kept() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // a 2 x 1 bin, lip off, margin 5: the interior is the layout frame inset by 5 + 0.25
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false, "margin_mm": 5.0,
                            "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-interior-mm")
                .expect("x-sporvaerk-interior-mm")
                .to_str()
                .unwrap(),
            "5.2500:5.2500:78.7500:36.7500",
            "the layout route reports its clip rect"
        );
        // the single-tool route reports the rect of the grid it fitted (2 x 1 at margin 5)
        let res = app
            .clone()
            .oneshot(
                Request::post(format!("/api/tools/{a}/bin"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-interior-mm")
                .expect("x-sporvaerk-interior-mm")
                .to_str()
                .unwrap(),
            "5.2500:5.2500:78.7500:36.7500",
            "the single-tool route reports its clip rect"
        );
    }

    #[tokio::test]
    async fn the_rings_answer_is_the_pocket_the_cut_makes() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // a 5 mm clearance grows the 40 x 20 outline to 50 x 30: the plane draws that ring,
        // not the 40 x 20 outline
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout?rings=1")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false, "margin_mm": 5.0,
                            "clearance": 5.0,
                            "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let outer = v["pockets"][0]["outer"].as_array().unwrap();
        let xs: Vec<f64> = outer.iter().map(|q| q[0].as_f64().unwrap()).collect();
        let ys: Vec<f64> = outer.iter().map(|q| q[1].as_f64().unwrap()).collect();
        let (min_x, max_x) = (
            xs.iter().cloned().fold(f64::INFINITY, f64::min),
            xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        let (min_y, max_y) = (
            ys.iter().cloned().fold(f64::INFINITY, f64::min),
            ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        assert!(
            (max_x - min_x - 50.0).abs() < 1e-3,
            "grown width {}",
            max_x - min_x
        );
        assert!(
            (max_y - min_y - 30.0).abs() < 1e-3,
            "grown height {}",
            max_y - min_y
        );
        assert!(
            ((min_x + max_x) / 2.0 - 42.0).abs() < 1e-3,
            "centred x {}",
            (min_x + max_x) / 2.0
        );
        assert!(
            ((min_y + max_y) / 2.0 - 21.0).abs() < 1e-3,
            "centred y {}",
            (min_y + max_y) / 2.0
        );
        assert_eq!(v["pockets"][0]["tool_id"].as_i64(), Some(a));
        assert_eq!(v["interior"].as_array().unwrap().len(), 4);
        assert_eq!(v["grid"].as_str(), Some("2x1"));
    }

    #[tokio::test]
    async fn two_tools_closer_than_the_margin_are_pushed_to_the_margin() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let b = create_outlined(&app, "b", 40.0, 20.0).await;
        // 2 x 2 grid, padding 5: the pockets (clearance 1 -> 42 x 22) touch at y 21 and 43,
        // and the margin pushes the second one down by 5 so the gap is the margin
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 2.0, "stacking_lip": false,
                            "margin_mm": 5.0, "padding": 5.0,
                            "placements": [
                                {"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0},
                                {"tool_id": b, "x_mm": 42.0, "y_mm": 43.0, "rotation_deg": 0.0}
                            ]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let placed = placement_header(&res);
        assert!((placed[0][2].parse::<f64>().unwrap() - 21.0).abs() < 0.05);
        assert!(
            (placed[1][2].parse::<f64>().unwrap() - 48.0).abs() < 0.05,
            "the second tool gives way: {:?}",
            placed
        );
    }

    #[tokio::test]
    async fn the_margin_holds_the_tools_off_the_wall_keep_out() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // at padding 5 the footprint (the pocket grown by 2.5) stays inside the interior: the
        // pocket's left edge is 5.25 + 2.5 = 7.75, so a 42 mm pocket centres at 28.75
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false,
                            "margin_mm": 5.0, "padding": 5.0,
                            "placements": [{"tool_id": a, "x_mm": 2.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let placed = placement_header(&res);
        assert!(
            (placed[0][1].parse::<f64>().unwrap() - 28.75).abs() < 0.05,
            "pulled in by the margin: {:?}",
            placed
        );
    }

    #[tokio::test]
    async fn a_margin_that_cannot_fit_is_refused() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let b = create_outlined(&app, "b", 40.0, 20.0).await;
        // a 1 x 1 bin's interior is 31.5 mm square: two 47 x 27 footprints cannot both keep
        // their margin there
        let (status, _) = send(
            &app,
            "POST",
            "/api/bins/layout",
            Some(serde_json::json!({
                "grid_x": 1.0, "grid_y": 1.0, "stacking_lip": false,
                "margin_mm": 5.0, "padding": 5.0,
                "placements": [
                    {"tool_id": a, "x_mm": 21.0, "y_mm": 21.0, "rotation_deg": 0.0},
                    {"tool_id": b, "x_mm": 21.0, "y_mm": 21.0, "rotation_deg": 0.0}
                ]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_channel_pinned_to_a_tool_rides_its_move() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // the tool is pulled in by the wall keep-out (x 2 -> 28.75 at padding 5); the channel
        // pinned to it, 10 mm to its right, rides the same shift
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout?rings=1")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false,
                            "margin_mm": 5.0, "padding": 5.0,
                            "placements": [{"tool_id": a, "x_mm": 2.0, "y_mm": 21.0, "rotation_deg": 0.0}],
                            "channels": [{
                                "x": 12.0, "y": 21.0, "radius": 6.0, "shape": "stadium",
                                "width": 40.0, "height": 12.0, "rotation": 0.0, "pinned_to": a
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let cx = v["channels"][0]["x"].as_f64().unwrap();
        assert!(
            (cx - 38.75).abs() < 0.05,
            "the pinned channel rides the 26.75 mm shift: {cx}"
        );
    }

    #[tokio::test]
    async fn a_channel_pinned_to_a_tool_not_on_the_board_is_freed() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout?rings=1")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false,
                            "margin_mm": 5.0, "padding": 5.0,
                            "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}],
                            "channels": [{
                                "x": 42.0, "y": 21.0, "radius": 6.0, "shape": "stadium",
                                "width": 40.0, "height": 12.0, "rotation": 0.0, "pinned_to": 999
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(
            v["channels"][0]["pinned_to"].is_null(),
            "{}",
            v["channels"][0]
        );
    }

    #[tokio::test]
    async fn a_layout_label_reaches_the_stl() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        fn vol_of(res: &axum::response::Response) -> f64 {
            res.headers()
                .get("x-sporvaerk-volume-mm3")
                .unwrap()
                .to_str()
                .unwrap()
                .parse()
                .unwrap()
        }
        let body = |labels: serde_json::Value| {
            serde_json::json!({
                "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false,
                "margin_mm": 5.0, "padding": 5.0,
                "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}],
                "labels": labels
            })
            .to_string()
        };
        let label = |mode: &str| {
            serde_json::json!([{
                "text": "AB", "x_mm": 42.0, "y_mm": 1.05, "rotation_deg": 0.0,
                "size_mm": 1.4, "depth_mm": 1.0, "family": "sans", "mode": mode
            }])
        };
        let post = |labels: serde_json::Value| {
            let app = app.clone();
            let body = body(labels);
            async move {
                app.oneshot(
                    Request::post("/api/bins/layout")
                        .header("content-type", "application/json")
                        .body(Body::from(body))
                        .unwrap(),
                )
                .await
                .unwrap()
            }
        };
        let plain = vol_of(&post(serde_json::json!([])).await);
        let raised = vol_of(&post(label("raised")).await);
        let engraved = vol_of(&post(label("engraved")).await);
        assert!(raised > plain + 0.3, "raised {raised} vs plain {plain}");
        assert!(
            engraved < plain - 0.3,
            "engraved {engraved} vs plain {plain}"
        );
    }

    #[tokio::test]
    async fn a_pocket_inside_the_reported_interior_is_cut_whole() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // the answer names the interior; a pocket that sits inside it loses exactly its own
        // area x depth: 42 x 22 x 20 mm3 for a 40 x 20 outline with clearance 1
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false, "margin_mm": 5.0,
                            "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let with: f64 = res
            .headers()
            .get("x-sporvaerk-volume-mm3")
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        // the same spec with no pocket, through the generator route
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/generate")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "stacking_lip": false, "margin_mm": 5.0,
                            "magnets": true, "height_units": 4.0, "cutout_depth": 20.0,
                            "pockets": []
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let without: f64 = res
            .headers()
            .get("x-sporvaerk-volume-mm3")
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        let removed = without - with;
        let whole = 42.0 * 22.0 * 20.0;
        assert!(
            (removed - whole).abs() < 5.0,
            "the whole pocket is cut: {removed} vs {whole}"
        );
    }

    #[tokio::test]
    async fn a_negative_margin_is_refused() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let layout = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "margin_mm": -1.0,
                            "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(layout.status(), StatusCode::CONFLICT, "layout margin -1");
        let nest = app
            .clone()
            .oneshot(
                Request::post("/api/bins/nest")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({"tool_ids": [a], "margin_mm": -1.0}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(nest.status(), StatusCode::CONFLICT, "nest margin -1");
        let single = app
            .clone()
            .oneshot(
                Request::post(format!("/api/tools/{a}/bin?margin_mm=-1"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            single.status(),
            StatusCode::CONFLICT,
            "bin_for_tool margin -1"
        );
        let stored = app
            .clone()
            .oneshot(
                Request::post("/api/bins")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 1.0, "margin_mm": -1.0,
                            "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            stored.status(),
            StatusCode::CONFLICT,
            "stored bin margin -1"
        );
    }

    #[tokio::test]
    async fn a_bin_is_stored_read_replaced_and_deleted() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let b = create_outlined(&app, "b", 40.0, 20.0).await;
        let body = serde_json::json!({
            "name": "board", "grid_x": 4.0, "grid_y": 5.0,
            "placements": [
                {"tool_id": a, "x_mm": 63.0, "y_mm": 84.0, "rotation_deg": 0.0},
                {"tool_id": b, "x_mm": 108.0, "y_mm": 84.0, "rotation_deg": 90.0}
            ]
        });
        let (status, made) = send(&app, "POST", "/api/bins", Some(body)).await;
        assert_eq!(status, StatusCode::CREATED);
        let id = made["id"].as_i64().unwrap();
        assert_eq!(made["placements"].as_array().unwrap().len(), 2);

        let (status, read) = send(&app, "GET", &format!("/api/bins/{id}"), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(read["grid_x"], 4.0);
        assert_eq!(read["placements"][1]["rotation_deg"], 90.0);

        // find by tool
        let (_, list) = send(&app, "GET", &format!("/api/bins?tool_id={a}"), None).await;
        assert_eq!(list.as_array().unwrap().len(), 1);
        assert_eq!(list[0]["id"], id);

        // replace the placements
        let (status, next) = send(
            &app,
            "PUT",
            &format!("/api/bins/{id}"),
            Some(serde_json::json!({
                "name": "board", "grid_x": 3.0, "grid_y": 4.0,
                "placements": [{"tool_id": b, "x_mm": 50.0, "y_mm": 60.0, "rotation_deg": 180.0}]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(next["grid_x"], 3.0);
        assert_eq!(next["placements"].as_array().unwrap().len(), 1);

        let (status, _) = send(&app, "DELETE", &format!("/api/bins/{id}"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (status, _) = send(&app, "GET", &format!("/api/bins/{id}"), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_bin_with_no_placements_or_a_bad_grid_is_refused() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        for body in [
            serde_json::json!({"name": "x", "grid_x": 3.0, "grid_y": 4.0, "placements": []}),
            serde_json::json!({"name": "x", "grid_x": 0.0, "grid_y": 4.0,
                "placements": [{"tool_id": a, "x_mm": 1.0, "y_mm": 1.0, "rotation_deg": 0.0}]}),
        ] {
            let (status, _) = send(&app, "POST", "/api/bins", Some(body)).await;
            assert_eq!(status, StatusCode::CONFLICT);
        }
    }

    #[tokio::test]
    async fn a_stored_bin_rebuilds_the_same_stl() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let body = serde_json::json!({
            "grid_x": 3.0, "grid_y": 4.0, "height_units": 4.0, "magnets": true, "stacking_lip": true,
            "cutout_depth": 20.0, "clearance": 1.0, "cutout_chamfer": 0.0, "padding": 2.0,
            "placements": [{"tool_id": a, "x_mm": 63.0, "y_mm": 84.0, "rotation_deg": 0.0}]
        });
        let direct = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(direct.status(), StatusCode::OK);
        let (_, made) = send(&app, "POST", "/api/bins", Some(body)).await;
        let id = made["id"].as_i64().unwrap();
        let (_, restored) = send(&app, "GET", &format!("/api/bins/{id}"), None).await;
        assert_eq!(
            restored["padding"], 2.0,
            "a stored bin keeps its padding: {restored}"
        );
        let replay = serde_json::json!({
            "grid_x": restored["grid_x"], "grid_y": restored["grid_y"],
            "height_units": restored["height_units"], "magnets": restored["magnets"],
            "stacking_lip": restored["stacking_lip"], "cutout_depth": restored["cutout_depth"],
            "clearance": restored["clearance"], "cutout_chamfer": restored["cutout_chamfer"],
            "padding": restored["padding"],
            "placements": restored["placements"]
        });
        let again = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(replay.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(again.status(), StatusCode::OK);
        for h in [
            "x-sporvaerk-volume-mm3",
            "x-sporvaerk-triangles",
            "x-sporvaerk-grid",
        ] {
            assert_eq!(
                direct.headers().get(h).unwrap(),
                again.headers().get(h).unwrap(),
                "{h} differs after a round trip through the store"
            );
        }
    }

    #[tokio::test]
    async fn a_bad_placement_is_refused() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        for body in [
            serde_json::json!({
                "grid_x": 0.0, "grid_y": 1.0,
                "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
            }),
            serde_json::json!({"grid_x": 2.0, "grid_y": 1.0, "placements": []}),
        ] {
            let (status, _) = send(&app, "POST", "/api/bins/layout", Some(body)).await;
            assert_eq!(status, StatusCode::CONFLICT, "a bad placement is a 409");
        }

        // a tool with no outline cannot be placed
        let (_, bare) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "bare" })),
        )
        .await;
        let bare_id = bare["id"].as_i64().unwrap();
        let (status, _) = send(
            &app,
            "POST",
            "/api/bins/layout",
            Some(serde_json::json!({
                "grid_x": 2.0, "grid_y": 1.0,
                "placements": [{"tool_id": bare_id, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
            })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::CONFLICT,
            "a tool with no outline is a 409"
        );

        // an unknown tool id is a 404 (the store lookup), not a geometry error
        let (status, _) = send(
            &app,
            "POST",
            "/api/bins/layout",
            Some(serde_json::json!({
                "grid_x": 2.0, "grid_y": 1.0,
                "placements": [{"tool_id": 9999, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "an unknown tool is a 404");
    }

    #[tokio::test]
    async fn nesting_nothing_or_an_outline_free_tool_is_refused() {
        let app = app();
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/nest")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::json!({"tool_ids": []}).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
        let (_, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "no outline" })),
        )
        .await;
        let id = created["id"].as_i64().unwrap();
        let res = app
            .oneshot(
                Request::post("/api/bins/nest")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({"tool_ids": [id]}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_stored_finger_hole_is_cut_into_the_bin() {
        let app = app();
        // a 40 x 8 outline: its pocket is 42 x 10 centred at layout (42, 21), i.e. y 16..26,
        // leaving room below for a hole at layout y = 8 that no pocket has removed
        let outline = serde_json::json!([
            {"x": -20.0, "y": -4.0}, {"x": 20.0, "y": -4.0},
            {"x": 20.0, "y": 4.0}, {"x": -20.0, "y": 4.0}
        ]);
        let holes = serde_json::json!([
            {"x": 0.0, "y": -13.0, "radius": 3.0, "shape": "cylinder"}
        ]);
        let (_, plain) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "plain", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let (_, scooped) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "scooped", "thickness_mm": 20.0, "outline": outline,
                "smoothed": false, "finger_holes": holes
            })),
        )
        .await;
        assert_eq!(scooped["finger_holes"].as_array().unwrap().len(), 1);
        assert_eq!(scooped["finger_holes"][0]["shape"], "cylinder");

        let volume = |app: axum::Router, id: i64| async move {
            let res = app
                .oneshot(
                    Request::post(format!("/api/tools/{id}/bin"))
                        .header("content-type", "application/json")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(
                res.headers()
                    .get("x-sporvaerk-watertight")
                    .unwrap()
                    .to_str()
                    .unwrap(),
                "true"
            );
            res.headers()
                .get("x-sporvaerk-volume-mm3")
                .unwrap()
                .to_str()
                .unwrap()
                .parse::<f64>()
                .unwrap()
        };
        let vp = volume(app.clone(), plain["id"].as_i64().unwrap()).await;
        let vs = volume(app.clone(), scooped["id"].as_i64().unwrap()).await;
        // the drilled hole is the inscribed prism of a circle of radius 3, as many segments
        // as the tolerance asks for, cut to exactly the bin's cutout depth (20 mm)
        let n = sporvaerk_core::arc_segments(3.0, sporvaerk_core::CURVE_TOLERANCE_MM);
        let area = 0.5 * n as f64 * 9.0 * (2.0 * std::f64::consts::PI / n as f64).sin();
        let expected = area * 20.0;
        let cut = vp - vs;
        assert!(
            (cut - expected).abs() < 1e-3,
            "the finger hole cut {cut} mm3, expected {expected}"
        );
    }

    #[tokio::test]
    async fn a_chamfer_query_chamfers_the_tool_bin() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -10.0}, {"x": 20.0, "y": -10.0},
            {"x": 20.0, "y": 10.0}, {"x": -20.0, "y": 10.0}
        ]);
        let (_, tool) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "chamfered", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let id = tool["id"].as_i64().unwrap();
        let volume = |chamfer: f64| {
            let app = app.clone();
            async move {
                let res = app
                    .oneshot(
                        Request::post(format!("/api/tools/{id}/bin?cutout_chamfer={chamfer}"))
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(res.status(), StatusCode::OK);
                res.headers()
                    .get("x-sporvaerk-volume-mm3")
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .parse::<f64>()
                    .unwrap()
            }
        };
        let plain = volume(0.0).await;
        let bevel = volume(2.0).await;
        // the bevel removes material and the bin stays watertight
        assert!(
            bevel < plain,
            "the chamfer cut nothing: plain {plain} bevel {bevel}"
        );
        let res = app
            .clone()
            .oneshot(
                Request::post(format!("/api/tools/{id}/bin?cutout_chamfer=2.0"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );
    }

    #[tokio::test]
    async fn a_channel_is_cut_and_clamped_into_the_wall_keep_out() {
        let app = app();
        let volume = |app: axum::Router, channel: serde_json::Value| async move {
            let res = app
                .oneshot(
                    Request::post("/api/bins/generate")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            serde_json::json!({
                                "grid_x": 2.0, "grid_y": 1.0, "height_units": 4.0,
                                "magnets": false, "stacking_lip": false,
                                "cutout_depth": 20.0, "pockets": [], "channels": [channel]
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(
                res.headers()
                    .get("x-sporvaerk-watertight")
                    .unwrap()
                    .to_str()
                    .unwrap(),
                "true"
            );
            res.headers()
                .get("x-sporvaerk-volume-mm3")
                .unwrap()
                .to_str()
                .unwrap()
                .parse::<f64>()
                .unwrap()
        };
        // a radius-5 drill at the bin centre removes the inscribed prism of its radius at
        // the bin's cutout depth, and the bin stays watertight
        let centre = volume(
            app.clone(),
            serde_json::json!({"x": 42.0, "y": 21.0, "radius": 5.0, "shape": "cylinder"}),
        )
        .await;
        // the same drill at x = 2 is inside the wall margin: it is clipped to the interior,
        // so it removes less than the centred one
        let wall = volume(
            app.clone(),
            serde_json::json!({"x": 2.0, "y": 21.0, "radius": 5.0, "shape": "cylinder"}),
        )
        .await;
        assert!(
            wall > centre + 1.0,
            "the wall-margin channel should be clipped: wall {wall}, centre {centre}"
        );
        // the centred channel is the bare bin minus the inscribed prism of a radius-5 circle
        // at the bin's cutout depth
        let bare = serde_json::json!({
            "grid_x": 2.0, "grid_y": 1.0, "height_units": 4.0,
            "magnets": false, "stacking_lip": false,
            "cutout_depth": 20.0, "pockets": [], "channels": []
        });
        let bare_volume: f64 = {
            let res = app
                .clone()
                .oneshot(
                    Request::post("/api/bins/generate")
                        .header("content-type", "application/json")
                        .body(Body::from(bare.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            res.headers()
                .get("x-sporvaerk-volume-mm3")
                .unwrap()
                .to_str()
                .unwrap()
                .parse()
                .unwrap()
        };
        let n = sporvaerk_core::arc_segments(5.0, sporvaerk_core::CURVE_TOLERANCE_MM);
        let prism = 0.5 * n as f64 * 25.0 * (2.0 * std::f64::consts::PI / n as f64).sin() * 20.0;
        assert!(
            ((bare_volume - centre) - prism).abs() < 1e-2,
            "the centre channel cut {}, expected {prism}",
            bare_volume - centre
        );
    }

    #[tokio::test]
    async fn an_outline_attached_to_a_bare_tool_makes_it_bin_able() {
        let app = app();
        let (_, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "bare", "thickness_mm": 20.0 })),
        )
        .await;
        let id = created["id"].as_i64().unwrap();
        // a bare tool cannot become a bin
        let res = app
            .clone()
            .oneshot(
                Request::post(format!("/api/tools/{id}/bin"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);

        // attach a 40 x 20 outline in the tool's own frame
        let outline = serde_json::json!([
            {"x": -20.0, "y": -10.0}, {"x": 20.0, "y": -10.0},
            {"x": 20.0, "y": 10.0}, {"x": -20.0, "y": 10.0}
        ]);
        let (status, updated) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/outline"),
            Some(serde_json::json!({ "outline": outline })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated["outline"].as_array().unwrap().len(), 4);

        // now the bin is buildable, watertight and auto-sized to 2x1
        let res = app
            .clone()
            .oneshot(
                Request::post(format!("/api/tools/{id}/bin"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-grid")
                .unwrap()
                .to_str()
                .unwrap(),
            "2x1"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );

        // and an outline of one or two points is refused
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/outline"),
            Some(serde_json::json!({ "outline": [{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}] })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_photo_upload_finds_the_sheet_and_answers_its_corners() {
        let app = app();
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/jpeg")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["trace"]["width"], 300);
        assert_eq!(json["trace"]["height"], 400);
        assert_eq!(json["trace"]["mode"], "none");
        let corners = json["trace"]["corners"].as_array().expect("corners found");
        assert_eq!(corners.len(), 4);
        let xs: Vec<f64> = corners.iter().map(|c| c[0].as_f64().unwrap()).collect();
        assert!(xs.iter().cloned().fold(f64::INFINITY, f64::min) < 70.0);
        assert!(xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max) > 230.0);
        // 200 x 280 px is 0.714; that is closest to A4 (0.707), not Letter (0.773)
        assert_eq!(json["paper"], "a4");
        assert_eq!(json["papers"].as_array().unwrap().len(), 4);
        // the photo bytes never come back in the JSON
        assert!(json["trace"].get("photo").is_none());
        let id = json["trace"]["id"].as_i64().unwrap();
        let (status, trace) = send(&app, "GET", &format!("/api/traces/{id}"), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(trace["mode"], "none");
        assert!(trace.get("photo").is_none());
    }

    #[tokio::test]
    async fn a_sheet_scale_sets_mm_per_px_from_the_four_corners() {
        let app = app();
        let (id, corners) = {
            let req = Request::builder()
                .method("POST")
                .uri("/api/traces")
                .header("content-type", "image/png")
                .body(Body::from(sheet_jpeg()))
                .unwrap();
            let res = app.clone().oneshot(req).await.unwrap();
            let bytes = res.into_body().collect().await.unwrap().to_bytes();
            let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            (
                json["trace"]["id"].as_i64().unwrap(),
                json["trace"]["corners"].clone(),
            )
        };
        let (status, trace) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/sheet"),
            Some(serde_json::json!({ "corners": corners, "paper": "a4" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "sheet: {trace}");
        assert_eq!(trace["mode"], "sheet");
        assert_eq!(trace["sheet"], "a4");
        // the corrected photo is the sheet at 10 px/mm, so a corrected pixel is 0.1 mm
        let mm = trace["mm_per_px"].as_f64().unwrap();
        assert!((mm - 0.1).abs() < 1e-9, "mm_per_px {mm}");
        // an unknown paper is refused
        let (status, json) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/sheet"),
            Some(serde_json::json!({ "corners": corners, "paper": "b5" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{json}");
    }

    #[tokio::test]
    async fn a_reference_pair_scales_the_photo_without_a_sheet() {
        let app = app();
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/png")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = json["trace"]["id"].as_i64().unwrap();
        let (status, trace) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/reference"),
            Some(serde_json::json!({
                "start": [100.0, 100.0], "end": [300.0, 100.0], "length_mm": 50.0
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "reference: {trace}");
        assert_eq!(trace["mode"], "reference");
        assert_eq!(trace["sheet"], serde_json::Value::Null);
        assert_eq!(trace["corners"], serde_json::Value::Null);
        // 200 px across 50 mm -> 0.25 mm/px
        let mm = trace["mm_per_px"].as_f64().unwrap();
        assert!((mm - 0.25).abs() < 1e-6, "mm_per_px {mm}");
        // two points five pixels apart are refused
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/reference"),
            Some(serde_json::json!({
                "start": [100.0, 100.0], "end": [101.0, 101.0], "length_mm": 50.0
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        // a zero length is refused
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/reference"),
            Some(serde_json::json!({
                "start": [100.0, 100.0], "end": [300.0, 100.0], "length_mm": 0.0
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_scaled_trace_runs_the_stub_model_and_stores_an_outline_that_becomes_a_tool() {
        // the stub paints a 100 x 60 px rectangle in the middle of the corrected photo
        // (the sheet is 200 x 280 px at 1.05 mm/px, so the corrected photo is 2100 x 2970 at
        // the 10 px/mm cap: the stub's 100 x 60 px is 10 x 6 mm)
        let app = app_with_masker((1000, 1400, 1100, 1460));
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/png")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = json["trace"]["id"].as_i64().unwrap();
        let corners = json["trace"]["corners"].clone();
        let (status, trace) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/sheet"),
            Some(serde_json::json!({ "corners": corners, "paper": "a4" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "sheet: {trace}");
        // an unscaled trace cannot be traced: the reference test sets its own scale
        let (status, traced) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/trace"),
            Some(serde_json::json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "trace: {traced}");
        assert_eq!(traced["model"], "birefnet-v2");
        assert_eq!(traced["level"], 0.5, "the default smoothing level");
        let outlines = traced["outlines"].as_array().expect("outlines");
        assert_eq!(outlines.len(), 1, "one outline: {traced}");
        let w = outlines[0]["width_mm"].as_f64().unwrap();
        let h = outlines[0]["height_mm"].as_f64().unwrap();
        assert!((w - 10.0).abs() < 1.0, "width {w}");
        assert!((h - 6.0).abs() < 1.0, "height {h}");
        // the corrected A4 photo is 2100 x 2970 px at 0.1 mm/px: 210 x 297 mm
        let pm = traced["photo_mm"].as_array().unwrap();
        assert!(
            (pm[0].as_f64().unwrap() - 210.0).abs() < 0.01,
            "photo_mm {pm:?}"
        );
        assert!(
            (pm[1].as_f64().unwrap() - 297.0).abs() < 0.01,
            "photo_mm {pm:?}"
        );
        // the stub's rectangle spans (1000,1400)-(1100,1460) px: its centre is (105, 143) mm
        let origin = outlines[0]["origin_mm"].as_array().unwrap();
        let ox = origin[0].as_f64().unwrap();
        let oy = origin[1].as_f64().unwrap();
        assert!((ox - 105.0).abs() < 0.6, "origin x {ox}");
        assert!((oy - 143.0).abs() < 0.6, "origin y {oy}");
        assert!(
            ox > 0.0 && ox < 210.0 && oy > 0.0 && oy < 297.0,
            "origin inside the photo"
        );
        // the mask is stored and served as a PNG the corrected photo's size
        assert_eq!(traced["mask_url"], format!("/api/traces/{id}/mask"));
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/traces/{id}/mask"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers()["content-type"], "image/png");
        let png = res.into_body().collect().await.unwrap().to_bytes();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        let decoded = image::load_from_memory(&png).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (2100, 2970));
        // the largest outline is stored on the session
        let (_, session) = send(&app, "GET", &format!("/api/traces/{id}"), None).await;
        let stored = session["outline"].as_array().unwrap();
        assert!(stored.len() >= 4, "stored outline: {session}");
        // and becomes a tool
        let (status, tool) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/to-tool"),
            Some(serde_json::json!({ "name": "pliers", "thickness_mm": 18.0 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "tool: {tool}");
        assert_eq!(tool["name"], "pliers");
        assert_eq!(tool["outline"].as_array().unwrap().len(), stored.len());
        // the outline is already the smoothed shape the user saw: the pocket must cut it
        // as drawn rather than smooth it a second time
        assert_eq!(
            tool["smoothed"], false,
            "a traced tool keeps its outline exactly"
        );
    }

    /// A scaled session traced at the default level.
    async fn traced_session(app: &Router) -> (i64, serde_json::Value) {
        traced_session_at(app, 0.5).await
    }

    /// A scaled session traced at `level`.
    async fn traced_session_at(app: &Router, level: f64) -> (i64, serde_json::Value) {
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/png")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = json["trace"]["id"].as_i64().unwrap();
        let corners = json["trace"]["corners"].clone();
        let (status, _) = send(
            app,
            "POST",
            &format!("/api/traces/{id}/sheet"),
            Some(serde_json::json!({ "corners": corners, "paper": "a4" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, traced) = send(
            app,
            "POST",
            &format!("/api/traces/{id}/trace"),
            Some(serde_json::json!({ "level": level })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "trace: {traced}");
        (id, traced)
    }

    #[tokio::test]
    async fn a_smooth_rederives_the_outline_from_the_stored_mask_at_a_new_level() {
        // a jagged disc: its rim alternates 2 px in and out, so the smoothing level really
        // changes the ring. The stub masker ignores the model, so a re-smooth that re-ran the
        // model would still pass; what proves the stored mask is read is the point count
        // dropping without a model call.
        let app = app_with_jagged_masker((1000, 1400, 1200, 1600));
        let (id, traced) = traced_session_at(&app, 0.0).await;
        assert_eq!(traced["level"], 0.0);
        let before = traced["outlines"][0]["points"].as_array().unwrap().len();
        let (status, smoothed) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/smooth"),
            Some(serde_json::json!({ "level": 1.0 })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "smooth: {smoothed}");
        assert_eq!(smoothed["level"], 1.0);
        assert_eq!(smoothed["model"], "birefnet-v2", "the model is kept");
        let outlines = smoothed["outlines"].as_array().expect("outlines");
        assert_eq!(outlines.len(), 1);
        let after = outlines[0]["points"].as_array().unwrap().len();
        assert!(
            after < before,
            "level 1.0 keeps {after} points, level 0.5 kept {before}: the ring must smooth"
        );
        assert!(outlines[0]["width_mm"].as_f64().unwrap() > 15.0);
        // the session holds the new outline and level
        let (_, session) = send(&app, "GET", &format!("/api/traces/{id}"), None).await;
        assert_eq!(session["level"], 1.0);
        assert_eq!(
            session["outline"].as_array().unwrap().len(),
            after,
            "the session stores the outline the answer showed"
        );
    }

    #[tokio::test]
    async fn a_level_outside_zero_to_one_is_refused() {
        let app = app_with_masker((1000, 1400, 1100, 1460));
        let (id, _) = traced_session(&app).await;
        for bad in [1.5, -0.1] {
            let (status, json) = send(
                &app,
                "POST",
                &format!("/api/traces/{id}/smooth"),
                Some(serde_json::json!({ "level": bad })),
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "level {bad}: {json}");
            let (status, _) = send(
                &app,
                "POST",
                &format!("/api/traces/{id}/trace"),
                Some(serde_json::json!({ "level": bad })),
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "trace level {bad}");
        }
    }

    #[tokio::test]
    async fn a_smooth_before_any_trace_is_refused() {
        let app = app_with_masker((1000, 1400, 1100, 1460));
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/png")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = json["trace"]["id"].as_i64().unwrap();
        let (status, json) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/smooth"),
            Some(serde_json::json!({ "level": 0.5 })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "no mask yet: {json}");
    }

    #[tokio::test]
    async fn the_trace_accepts_a_smoothing_level_and_echoes_it() {
        let app = app_with_masker((1000, 1400, 1100, 1460));
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/png")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = json["trace"]["id"].as_i64().unwrap();
        let corners = json["trace"]["corners"].clone();
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/sheet"),
            Some(serde_json::json!({ "corners": corners, "paper": "a4" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, traced) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/trace"),
            Some(serde_json::json!({ "level": 0.25 })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "trace: {traced}");
        assert_eq!(traced["level"], 0.25);
        let (_, session) = send(&app, "GET", &format!("/api/traces/{id}"), None).await;
        assert_eq!(session["level"], 0.25);
    }

    #[tokio::test]
    async fn a_mask_is_refused_before_a_trace() {
        let app = app();
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/png")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = json["trace"]["id"].as_i64().unwrap();
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/traces/{id}/mask"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_trace_without_a_scale_or_a_model_is_refused_with_a_reason() {
        let app = app();
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/png")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = json["trace"]["id"].as_i64().unwrap();
        // no scale yet: 409
        let (status, json) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/trace"),
            Some(serde_json::json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{json}");
        // no models directory in the test state: 503 after a scale is set
        let corners = json_patch_corners(&app, id).await;
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/sheet"),
            Some(serde_json::json!({ "corners": corners, "paper": "a4" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, json) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/trace"),
            Some(serde_json::json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{json}");
        // an unknown model name is refused, never silently defaulted
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/trace"),
            Some(serde_json::json!({ "model": "nope" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        // an unknown trace is a 404
        let (status, _) = send(&app, "GET", "/api/traces/999", None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        // an upload that is not an image is refused
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/jpeg")
            .body(Body::from("not an image"))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }

    async fn json_patch_corners(app: &Router, id: i64) -> serde_json::Value {
        let (_, session) = send(app, "GET", &format!("/api/traces/{id}"), None).await;
        session["corners"].clone()
    }

    #[tokio::test]
    async fn a_trace_with_symmetry_on_reports_the_fitted_axis() {
        // a 200 x 400 px bar (20 x 40 mm) with a 10 px one-sided bump on its right edge
        let app = app_with_asymmetric_masker((1000, 1400, 1200, 1800));
        let (id, traced) = traced_session_at(&app, 0.5).await;
        assert_eq!(traced["symmetrize"], false, "symmetry off by default");
        assert!(
            traced["outlines"][0].get("symmetry").is_none(),
            "no symmetry info when off: {traced}"
        );
        let (status, sym) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/smooth"),
            Some(serde_json::json!({ "symmetrize": true })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "symmetrised smooth: {sym}");
        assert_eq!(sym["symmetrize"], true);
        assert_eq!(
            sym["level"], 0.5,
            "the stored level is kept when level is absent"
        );
        let info = sym["outlines"][0]["symmetry"].clone();
        assert!(info.is_object(), "symmetry info present: {sym}");
        let score = info["score"].as_f64().expect("score");
        assert!(score > 0.0 && score < 1.0, "score {score}");
        assert!(info["angle_deg"].as_f64().is_some(), "angle reported");
        // the enforced outline is no wider than the bump: the bump is averaged to 5 px
        let w = sym["outlines"][0]["width_mm"].as_f64().unwrap();
        assert!(w > 19.0 && w < 25.5, "width after symmetry {w}");
        // the session remembers the flag and the level
        let (_, session) = send(&app, "GET", &format!("/api/traces/{id}"), None).await;
        assert_eq!(session["symmetrize"], true);
        assert_eq!(session["level"], 0.5);
    }

    #[tokio::test]
    async fn a_symmetric_trace_stays_symmetric_when_re_smoothed() {
        let app = app_with_asymmetric_masker((1000, 1400, 1200, 1800));
        let (id, _) = traced_session_at(&app, 0.5).await;
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/smooth"),
            Some(serde_json::json!({ "symmetrize": true })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, sym) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/smooth"),
            Some(serde_json::json!({ "level": 1.0 })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "smooth at 1.0: {sym}");
        assert_eq!(
            sym["symmetrize"], true,
            "symmetry kept when symmetrize is absent"
        );
        assert!(
            sym["outlines"][0]["symmetry"].is_object(),
            "still symmetric"
        );
        // turning it off restores the raw outline
        let (status, off) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/smooth"),
            Some(serde_json::json!({ "symmetrize": false })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(off["symmetrize"], false);
        assert!(
            off["outlines"][0].get("symmetry").is_none(),
            "no symmetry info when off"
        );
    }

    #[tokio::test]
    async fn a_trace_with_symmetry_on_answers_the_axis_in_the_trace_result() {
        let app = app_with_asymmetric_masker((1000, 1400, 1200, 1800));
        let req = Request::builder()
            .method("POST")
            .uri("/api/traces")
            .header("content-type", "image/png")
            .body(Body::from(sheet_jpeg()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = json["trace"]["id"].as_i64().unwrap();
        let corners = json["trace"]["corners"].clone();
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/sheet"),
            Some(serde_json::json!({ "corners": corners, "paper": "a4" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, traced) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/trace"),
            Some(serde_json::json!({ "symmetrize": true })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "trace with symmetry: {traced}");
        assert_eq!(traced["symmetrize"], true);
        let info = &traced["outlines"][0]["symmetry"];
        assert!(
            info.is_object(),
            "symmetry info on the trace answer: {traced}"
        );
        let score = info["score"].as_f64().unwrap();
        assert!(score < 1.0 && score > 0.0, "score {score}");
    }

    #[tokio::test]
    async fn a_manual_point_edit_is_stored_and_handed_to_tool() {
        let app = app_with_asymmetric_masker((1000, 1400, 1200, 1800));
        let (id, traced) = traced_session(&app).await;
        let original = traced["outlines"][0]["points"].as_array().unwrap().clone();
        let n = original.len();
        assert!(n >= 4, "a trace answers a ring: {n}");

        // pull the middle vertex of the ring inward: the hand edit a notch needs
        let mut edited = original.clone();
        let mid = n / 2;
        let mut p = edited[mid].clone();
        p["x"] = serde_json::json!(p["x"].as_f64().unwrap() * 0.5);
        edited[mid] = p;

        let (status, sess) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/outline"),
            Some(serde_json::json!({ "points": edited })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "edit: {sess}");
        assert_eq!(
            sess["outline"].as_array().unwrap().len(),
            n,
            "the session stores the edited ring"
        );
        assert_eq!(sess["outline"][mid]["x"], edited[mid]["x"]);
        // the level, model and symmetry choice survive the edit
        assert_eq!(sess["level"], 0.5);
        assert_eq!(sess["model"], "birefnet-v2");

        // the tool the trace becomes carries the edited ring
        let (status, tool) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/to-tool"),
            Some(serde_json::json!({ "name": "edited tool" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "to-tool: {tool}");
        let pts = tool["outline"].as_array().unwrap();
        assert_eq!(pts.len(), n, "the tool cuts the edited ring");
        assert_eq!(pts[mid]["x"], edited[mid]["x"]);
    }

    #[tokio::test]
    async fn an_edit_needs_three_finite_points() {
        let app = app_with_masker((1000, 1400, 1100, 1460));
        let (id, _) = traced_session(&app).await;
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/outline"),
            Some(serde_json::json!({ "points": [{ "x": 0.0, "y": 0.0 }, { "x": 1.0, "y": 0.0 }] })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::CONFLICT,
            "two points cannot be an outline"
        );
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/outline"),
            Some(serde_json::json!({ "points": [
                { "x": 0.0, "y": 0.0 }, { "x": 1.0, "y": 0.0 }, { "x": 0.0, "y": 1.0 }
            ] })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "a triangle is the smallest outline");
        let (status, _) = send(
            &app,
            "POST",
            "/api/traces/999/outline",
            Some(serde_json::json!({ "points": [
                { "x": 0.0, "y": 0.0 }, { "x": 1.0, "y": 0.0 }, { "x": 0.0, "y": 1.0 }
            ] })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "an unknown session is a 404");
    }

    #[tokio::test]
    async fn a_square_trace_reports_no_rotation() {
        // a square: axis ratio 1, no long axis to straighten
        let app = app_with_masker((1000, 1400, 1100, 1500));
        let (_, traced) = traced_session_at(&app, 0.5).await;
        let a = traced["outlines"][0]["aligned_deg"]
            .as_f64()
            .expect("aligned_deg");
        assert_eq!(a, 0.0, "a square has no plumb rotation: {a}");
    }

    #[tokio::test]
    async fn a_plumb_bar_trace_has_no_rotation_and_reports_zero() {
        // the stub's axis-aligned 100 x 60 rectangle is already plumb
        let app = app_with_masker((1000, 1400, 1100, 1460));
        let (_, traced) = traced_session_at(&app, 0.5).await;
        let a = traced["outlines"][0]["aligned_deg"]
            .as_f64()
            .expect("aligned_deg");
        assert!(a.abs() < 0.5, "already plumb: {a}");
        // the rounded rectangle keeps its w x h
        let w = traced["outlines"][0]["width_mm"].as_f64().unwrap();
        let h = traced["outlines"][0]["height_mm"].as_f64().unwrap();
        assert!(w > h, "{w} x {h}: the wide bar stays wide");
    }

    #[tokio::test]
    async fn a_tilted_trace_turns_plumb_and_keeps_its_origin() {
        // the asymmetric stub paints a 200 x 400 px bar with a bump: its principal axis is
        // vertical, and it sits centred at (1100, 1600) px of the 2100 x 2970 corrected photo
        let app = app_with_asymmetric_masker((1000, 1400, 1200, 1800));
        let (id, traced) = traced_session_at(&app, 0.5).await;
        let a = traced["outlines"][0]["aligned_deg"]
            .as_f64()
            .expect("aligned_deg");
        assert!(a.abs() < 5.0, "the bar is already near vertical: {a}");
        let origin = traced["outlines"][0]["origin_mm"].as_array().unwrap();
        let ox = origin[0].as_f64().unwrap();
        let oy = origin[1].as_f64().unwrap();
        assert!((ox - 110.0).abs() < 1.0, "origin x kept: {ox}");
        assert!((oy - 160.0).abs() < 1.0, "origin y kept: {oy}");
        // the session remembers the angle
        let (_, session) = send(&app, "GET", &format!("/api/traces/{id}"), None).await;
        assert!(
            (session["aligned_deg"].as_f64().unwrap() - a).abs() < 1e-12,
            "session stores the traced angle: {session}"
        );
    }

    #[tokio::test]
    async fn a_re_smooth_at_another_level_keeps_the_stored_angle() {
        let app = app_with_asymmetric_masker((1000, 1400, 1200, 1800));
        let (id, traced) = traced_session_at(&app, 0.5).await;
        let first = traced["outlines"][0]["aligned_deg"].as_f64().unwrap();
        let (status, again) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/smooth"),
            Some(serde_json::json!({ "level": 0.9 })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "re-smooth: {again}");
        let second = again["outlines"][0]["aligned_deg"].as_f64().unwrap();
        assert_eq!(second, first, "the stored angle is reused, not re-measured");
    }

    #[tokio::test]
    async fn a_hand_edit_keeps_the_stored_alignment() {
        let app = app_with_asymmetric_masker((1000, 1400, 1200, 1800));
        let (id, traced) = traced_session_at(&app, 0.5).await;
        let a = traced["outlines"][0]["aligned_deg"].as_f64().unwrap();
        let pts = traced["outlines"][0]["points"].clone();
        let (status, session) = send(
            &app,
            "POST",
            &format!("/api/traces/{id}/outline"),
            Some(serde_json::json!({ "points": pts })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "hand edit: {session}");
        assert_eq!(
            session["aligned_deg"].as_f64().unwrap(),
            a,
            "the stored angle survives a hand edit"
        );
    }

    #[tokio::test]
    async fn setting_finger_holes_changes_the_bin_volume() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -4.0}, {"x": 20.0, "y": -4.0},
            {"x": 20.0, "y": 4.0}, {"x": -20.0, "y": 4.0}
        ]);
        let (_, tool) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "later", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let id = tool["id"].as_i64().unwrap();
        assert!(tool["finger_holes"].as_array().unwrap().is_empty());

        let holes = serde_json::json!([
            {"x": 0.0, "y": -13.0, "radius": 3.0, "shape": "cylinder"}
        ]);
        let (status, updated) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/finger-holes"),
            Some(serde_json::json!({ "finger_holes": holes })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "set holes: {updated}");
        assert_eq!(updated["finger_holes"].as_array().unwrap().len(), 1);
        assert_eq!(updated["finger_holes"][0]["shape"], "cylinder");

        // the same tool's bin is smaller by the inscribed radius-3 prism at the cutout depth
        let volume = |app: axum::Router, id: i64| async move {
            let res = app
                .oneshot(
                    Request::post(format!("/api/tools/{id}/bin"))
                        .header("content-type", "application/json")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            res.headers()
                .get("x-sporvaerk-volume-mm3")
                .unwrap()
                .to_str()
                .unwrap()
                .parse::<f64>()
                .unwrap()
        };
        let with = volume(app.clone(), id).await;
        let (status, cleared) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/finger-holes"),
            Some(serde_json::json!({ "finger_holes": [] })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "clear: {cleared}");
        assert!(cleared["finger_holes"].as_array().unwrap().is_empty());
        let without = volume(app.clone(), id).await;
        let n = sporvaerk_core::arc_segments(3.0, sporvaerk_core::CURVE_TOLERANCE_MM);
        let area = 0.5 * n as f64 * 9.0 * (2.0 * std::f64::consts::PI / n as f64).sin();
        let expected = area * 20.0;
        assert!(
            ((without - with) - expected).abs() < 1e-3,
            "the notch cut {} mm3, expected {expected}",
            without - with
        );
    }

    #[tokio::test]
    async fn finger_holes_are_validated() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -4.0}, {"x": 20.0, "y": -4.0},
            {"x": 20.0, "y": 4.0}, {"x": -20.0, "y": 4.0}
        ]);
        let (_, tool) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "v", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let id = tool["id"].as_i64().unwrap();

        // a zero radius is refused
        let (status, _) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/finger-holes"),
            Some(serde_json::json!({
                "finger_holes": [{"x": 0.0, "y": -13.0, "radius": 0.0, "shape": "cylinder"}]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "radius 0 refused");

        // a non-numeric coordinate never reaches the handler: the JSON body is refused
        let bad = app
            .clone()
            .oneshot(
                Request::post(format!("/api/tools/{id}/finger-holes"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"finger_holes":[{"x":"NaN","y":-13.0,"radius":3.0,"shape":"cylinder"}]}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(
            bad.status().is_client_error(),
            "a non-numeric coordinate is refused, got {}",
            bad.status()
        );

        // a missing tool is 404
        let (status, _) = send(
            &app,
            "POST",
            "/api/tools/99999/finger-holes",
            Some(serde_json::json!({ "finger_holes": [] })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "missing tool 404");
    }

    #[tokio::test]
    async fn a_stored_bin_keeps_its_channels() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -10.0}, {"x": 20.0, "y": -10.0},
            {"x": 20.0, "y": 10.0}, {"x": -20.0, "y": 10.0}
        ]);
        let (_, tool) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "ch", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let tid = tool["id"].as_i64().unwrap();
        let channel = serde_json::json!({
            "x": 42.0, "y": 21.0, "radius": 6.0, "shape": "stadium",
            "width": 40.0, "height": 12.0, "rotation": 0.0
        });
        let body = serde_json::json!({
            "grid_x": 2.0, "grid_y": 1.0, "height_units": 4.0,
            "magnets": false, "stacking_lip": false,
            "placements": [{"tool_id": tid, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}],
            "channels": [channel]
        });
        let (status, created) = send(&app, "POST", "/api/bins", Some(body)).await;
        assert_eq!(status, StatusCode::CREATED, "create: {created}");
        assert_eq!(
            created["channels"].as_array().unwrap().len(),
            1,
            "a stored bin keeps its channels: {created}"
        );
        let id = created["id"].as_i64().unwrap();
        let (_, got) = send(&app, "GET", &format!("/api/bins/{id}"), None).await;
        assert_eq!(got["channels"][0]["shape"], "stadium");
        assert_eq!(got["channels"][0]["width"], 40.0);

        // replace with two channels
        let two = serde_json::json!([channel, {
            "x": 84.0, "y": 21.0, "radius": 6.0, "shape": "stadium",
            "width": 30.0, "height": 12.0, "rotation": 0.0
        }]);
        let body2 = serde_json::json!({
            "grid_x": 2.0, "grid_y": 1.0, "height_units": 4.0,
            "magnets": false, "stacking_lip": false,
            "placements": [{"tool_id": tid, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}],
            "channels": two
        });
        let (status, replaced) = send(&app, "PUT", &format!("/api/bins/{id}"), Some(body2)).await;
        assert_eq!(status, StatusCode::OK, "replace: {replaced}");
        assert_eq!(replaced["channels"].as_array().unwrap().len(), 2);
        let (_, got2) = send(&app, "GET", &format!("/api/bins/{id}"), None).await;
        assert_eq!(got2["channels"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn a_channel_centre_is_clamped_into_the_keep_out() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -10.0}, {"x": 20.0, "y": -10.0},
            {"x": 20.0, "y": 10.0}, {"x": -20.0, "y": 10.0}
        ]);
        let (_, tool) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "clamp", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let tid = tool["id"].as_i64().unwrap();
        let base = |channels: serde_json::Value| {
            let app = app.clone();
            async move {
                // 2x2 grid with the tool in the top row: the bottom half is free, so a
                // channel centred there cuts material rather than sitting in a pocket
                let body = serde_json::json!({
                    "grid_x": 2.0, "grid_y": 2.0, "height_units": 4.0,
                    "magnets": false, "stacking_lip": false,
                    "placements": [{"tool_id": tid, "x_mm": 42.0, "y_mm": 21.0, "rotation_deg": 0.0}],
                    "channels": channels
                });
                let res = app
                    .oneshot(
                        Request::post("/api/bins/layout")
                            .header("content-type", "application/json")
                            .body(Body::from(body.to_string()))
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(res.status(), StatusCode::OK);
                assert_eq!(res.headers().get("x-sporvaerk-watertight").unwrap(), "true");
                res.headers()
                    .get("x-sporvaerk-volume-mm3")
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .parse::<f64>()
                    .unwrap()
            }
        };
        let channel = serde_json::json!({
            "x": 42.0, "y": 63.0, "radius": 6.0, "shape": "stadium",
            "width": 40.0, "height": 12.0, "rotation": 0.0
        });
        let plain = base(serde_json::json!([])).await;
        let mid = base(serde_json::json!([channel])).await;
        assert!(mid < plain, "a channel cuts material: {mid} vs {plain}");
        // a channel centred on the wall edge is clamped into the keep-out: it still cuts and
        // the bin stays watertight
        let on_wall = base(serde_json::json!([{
            "x": 0.0, "y": 63.0, "radius": 6.0, "shape": "stadium",
            "width": 40.0, "height": 12.0, "rotation": 0.0
        }]))
        .await;
        assert!(
            on_wall < plain,
            "a channel on the wall still cuts: {on_wall} vs {plain}"
        );
    }

    #[tokio::test]
    async fn a_non_positive_hole_depth_is_refused() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -4.0}, {"x": 20.0, "y": -4.0},
            {"x": 20.0, "y": 4.0}, {"x": -20.0, "y": 4.0}
        ]);
        let (_, tool) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "d", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let id = tool["id"].as_i64().unwrap();

        for bad in [0.0_f64, -2.0_f64] {
            let (status, body) = send(
                &app,
                "POST",
                &format!("/api/tools/{id}/finger-holes"),
                Some(serde_json::json!({
                    "finger_holes": [{
                        "x": 0.0, "y": -13.0, "radius": 3.0, "shape": "cylinder",
                        "depth_override": bad
                    }]
                })),
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "depth {bad} refused: {body}");
        }
        let (_, got) = send(&app, "GET", &format!("/api/tools/{id}"), None).await;
        assert!(got["finger_holes"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_hole_depth_override_round_trips_and_cuts_at_that_depth() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -4.0}, {"x": 20.0, "y": -4.0},
            {"x": 20.0, "y": 4.0}, {"x": -20.0, "y": 4.0}
        ]);
        let (_, tool) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "d2", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let id = tool["id"].as_i64().unwrap();

        let volume = |app: axum::Router, id: i64| async move {
            let res = app
                .oneshot(
                    Request::post(format!("/api/tools/{id}/bin"))
                        .header("content-type", "application/json")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(res.headers().get("x-sporvaerk-watertight").unwrap(), "true");
            res.headers()
                .get("x-sporvaerk-volume-mm3")
                .unwrap()
                .to_str()
                .unwrap()
                .parse::<f64>()
                .unwrap()
        };

        let (_, plain) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/finger-holes"),
            Some(serde_json::json!({
                "finger_holes": [{"x": 0.0, "y": -13.0, "radius": 3.0, "shape": "cylinder"}]
            })),
        )
        .await;
        assert_eq!(
            plain["finger_holes"][0]["depth_override"],
            serde_json::json!(null)
        );
        let v_full = volume(app.clone(), id).await;

        let (_, shallow) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/finger-holes"),
            Some(serde_json::json!({
                "finger_holes": [{
                    "x": 0.0, "y": -13.0, "radius": 3.0, "shape": "cylinder",
                    "depth_override": 10.0
                }]
            })),
        )
        .await;
        assert_eq!(shallow["finger_holes"][0]["depth_override"], 10.0);
        let v_shallow = volume(app.clone(), id).await;
        assert!(
            v_shallow > v_full,
            "a shallower override removes less: {v_shallow} vs {v_full}"
        );
    }

    #[tokio::test]
    async fn a_non_positive_channel_depth_is_refused() {
        let app = app();
        let outline = serde_json::json!([
            {"x": -20.0, "y": -10.0}, {"x": 20.0, "y": -10.0},
            {"x": 20.0, "y": 10.0}, {"x": -20.0, "y": 10.0}
        ]);
        let (_, tool) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({
                "name": "cd", "thickness_mm": 20.0, "outline": outline, "smoothed": false
            })),
        )
        .await;
        let tid = tool["id"].as_i64().unwrap();

        let body = |depth: f64| {
            serde_json::json!({
                "grid_x": 2.0, "grid_y": 2.0, "height_units": 4.0,
                "magnets": false, "stacking_lip": false,
                "placements": [{"tool_id": tid, "x_mm": 42.0, "y_mm": 42.0, "rotation_deg": 0.0}],
                "channels": [{
                    "x": 42.0, "y": 63.0, "radius": 6.0, "shape": "stadium",
                    "width": 40.0, "height": 12.0, "rotation": 0.0, "depth_override": depth
                }]
            })
        };
        for d in [0.0_f64, -2.0_f64] {
            let res = app
                .clone()
                .oneshot(
                    Request::post("/api/bins/layout")
                        .header("content-type", "application/json")
                        .body(Body::from(body(d).to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                res.status(),
                StatusCode::CONFLICT,
                "layout depth {d} refused"
            );
        }
        // the nest route takes tool ids, not placements; check its channel validation too
        for d in [0.0_f64, -2.0_f64] {
            let nest = serde_json::json!({
                "tool_ids": [tid],
                "channels": [{
                    "x": 42.0, "y": 63.0, "radius": 6.0, "shape": "stadium",
                    "width": 40.0, "height": 12.0, "rotation": 0.0, "depth_override": d
                }]
            });
            let res = app
                .clone()
                .oneshot(
                    Request::post("/api/bins/nest")
                        .header("content-type", "application/json")
                        .body(Body::from(nest.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::CONFLICT, "nest depth {d} refused");
        }
        // and a positive depth still builds
        let ok = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(body(10.0).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok.status(), StatusCode::OK, "depth 10 builds");
    }

    fn rect_outline(w: f64, h: f64) -> serde_json::Value {
        let (x0, y0) = (-w / 2.0, -h / 2.0);
        let n = 5.0;
        let pts = [
            (x0, y0),
            (x0 + w, y0),
            (x0 + w, y0 + h),
            (x0 + w / 2.0 + n, y0 + h),
            (x0 + w / 2.0, y0 + h - n),
            (x0 + w / 2.0 - n, y0 + h),
            (x0, y0 + h),
        ];
        serde_json::json!(
            pts.iter()
                .map(|(x, y)| serde_json::json!({ "x": x, "y": y }))
                .collect::<Vec<_>>()
        )
    }

    #[tokio::test]
    async fn a_tilted_tool_outline_straightens_and_turns() {
        let app = app();
        let id = make_tool(&app, "bar", 100.0, 20.0).await;
        // a 100 x 20 bar laid down 20 degrees off the horizontal
        let tilted: Vec<serde_json::Value> = rect_outline(100.0, 20.0)
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                let r = sporvaerk_core::plumb::rotate_point(
                    sporvaerk_core::Point {
                        x: p["x"].as_f64().unwrap(),
                        y: p["y"].as_f64().unwrap(),
                    },
                    20.0,
                );
                serde_json::json!({ "x": r.x, "y": r.y })
            })
            .collect();
        let (status, _) = post_json(
            &app,
            &format!("/api/tools/{id}/outline"),
            serde_json::json!({ "outline": tilted }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        // straighten: the API turns it back by about 20 degrees and the ring is plumb
        let (status, bytes) = post_json(
            &app,
            &format!("/api/tools/{id}/straighten"),
            serde_json::json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let turned = v["turned_deg"].as_f64().unwrap();
        assert!((turned + 20.0).abs() < 0.05, "turned {turned}");
        let ring: Vec<sporvaerk_core::Point> =
            serde_json::from_value(v["tool"]["outline"].clone()).unwrap();
        let again = sporvaerk_core::plumb::plumb_rotation(&ring, &[]);
        assert!(again.abs() < 0.05, "plumb after straightening: {again}");

        // the straightened shape is a new version; the tilted one is kept as it was
        let next = v["tool"]["id"].as_i64().unwrap();
        assert_ne!(next, id as i64);
        assert_eq!(v["tool"]["version"], 2);

        // straightening a plumb outline does nothing and says so
        let (status, bytes) = post_json(
            &app,
            &format!("/api/tools/{next}/straighten"),
            serde_json::json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["turned_deg"].as_f64().unwrap(), 0.0);

        // turn by 90 degrees: the 100 x 20 bar becomes 20 x 100, centred on its box
        let (status, bytes) = post_json(
            &app,
            &format!("/api/tools/{next}/turn"),
            serde_json::json!({ "deg": 90.0 }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let tool: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let ring: Vec<sporvaerk_core::Point> =
            serde_json::from_value(tool["outline"].clone()).unwrap();
        let xs: Vec<f64> = ring.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = ring.iter().map(|p| p.y).collect();
        let w = xs.iter().cloned().fold(f64::MIN, f64::max)
            - xs.iter().cloned().fold(f64::MAX, f64::min);
        let h = ys.iter().cloned().fold(f64::MIN, f64::max)
            - ys.iter().cloned().fold(f64::MAX, f64::min);
        assert!(
            (w - 20.0).abs() < 1e-6 && (h - 100.0).abs() < 1e-6,
            "{w} x {h}"
        );
        let cx = (xs.iter().cloned().fold(f64::MIN, f64::max)
            + xs.iter().cloned().fold(f64::MAX, f64::min))
            / 2.0;
        assert!(
            cx.abs() < 1e-6,
            "the turned ring is centred on its box: {cx}"
        );
    }

    #[tokio::test]
    async fn a_tool_turn_carries_its_finger_holes() {
        let app = app();
        let id = make_tool(&app, "bar", 100.0, 20.0).await;
        let (status, _) = post_json(
            &app,
            &format!("/api/tools/{id}/finger-holes"),
            serde_json::json!({ "finger_holes": [{ "x": 10.0, "y": 0.0, "radius": 4.0 }] }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, bytes) = post_json(
            &app,
            &format!("/api/tools/{id}/turn"),
            serde_json::json!({ "deg": 90.0 }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let tool: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let hole = &tool["finger_holes"][0];
        assert!(hole["x"].as_f64().unwrap().abs() < 1e-9, "x {}", hole["x"]);
        assert!(
            (hole["y"].as_f64().unwrap() - 10.0).abs() < 1e-9,
            "y {}",
            hole["y"]
        );
    }

    #[tokio::test]
    async fn turning_a_bare_tool_is_a_conflict() {
        let app = app();
        let (_, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "bare" })),
        )
        .await;
        let id = created["id"].as_i64().unwrap();
        let (status, _) = post_json(
            &app,
            &format!("/api/tools/{id}/turn"),
            serde_json::json!({ "deg": 5.0 }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let (status, _) = post_json(
            &app,
            &format!("/api/tools/{id}/straighten"),
            serde_json::json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_free_angle_placement_builds_a_watertight_bin() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        // 30 degrees: off the quarter turns, the angle is kept as sent
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/layout")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "grid_x": 2.0, "grid_y": 2.0, "height_units": 4.0,
                            "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 42.0, "rotation_deg": 30.0}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );
        let rotations = res
            .headers()
            .get("x-sporvaerk-rotations")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(
            rotations.contains(":30"),
            "the angle is kept as sent: {rotations}"
        );
        let placed = res
            .headers()
            .get("x-sporvaerk-placements")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(placed.contains(":30"), "placements header: {placed}");
    }

    #[tokio::test]
    async fn a_stored_bin_keeps_a_free_angle() {
        let app = app();
        let a = create_outlined(&app, "a", 40.0, 20.0).await;
        let (status, created) = send(
            &app,
            "POST",
            "/api/bins",
            Some(serde_json::json!({
                "name": "turned", "grid_x": 2.0, "grid_y": 2.0, "height_units": 4.0,
                "placements": [{"tool_id": a, "x_mm": 42.0, "y_mm": 42.0, "rotation_deg": 30.0}]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let id = created["id"].as_i64().unwrap();
        let (status, read) = send(&app, "GET", &format!("/api/bins/{id}"), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            read["placements"][0]["rotation_deg"].as_f64().unwrap(),
            30.0
        );
    }

    async fn post_json(
        app: &axum::Router,
        uri: &str,
        body: serde_json::Value,
    ) -> (StatusCode, Vec<u8>) {
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, bytes.to_vec())
    }

    async fn make_tool(app: &axum::Router, name: &str, w: f64, h: f64) -> i64 {
        let body = serde_json::json!({
            "name": name,
            "thickness_mm": 20.0,
            "outline": rect_outline(w, h),
            "smoothed": false,
        });
        let (status, bytes) = post_json(app, "/api/tools", body).await;
        assert_eq!(
            status,
            StatusCode::CREATED,
            "{}",
            String::from_utf8_lossy(&bytes)
        );
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        v["id"].as_i64().unwrap()
    }

    #[tokio::test]
    async fn a_foam_sheet_manifest_has_three_pockets() {
        let app = app();
        for (n, w, h) in [
            ("wrench", 100.0, 40.0),
            ("screwdriver", 180.0, 30.0),
            ("socket", 60.0, 60.0),
        ] {
            make_tool(&app, n, w, h).await;
        }
        let (status, bytes) = post_json(
        &app,
        "/api/foam/sheet",
        serde_json::json!({ "drawer_w": 500.0, "drawer_h": 400.0, "foam_mm": 30.0, "clearance_mm": 0.4, "web_mm": 5.0 }),
    )
    .await;
        assert_eq!(
            status,
            StatusCode::OK,
            "{}",
            String::from_utf8_lossy(&bytes)
        );
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["pockets"].as_array().unwrap().len(), 3);
        assert_eq!(v["page"]["height"], 422.0);
        assert_eq!(v["rulers"][0]["length_mm"], 100.0);
    }

    #[tokio::test]
    async fn the_foam_dxf_is_returned_as_a_file() {
        let app = app();
        make_tool(&app, "wrench", 100.0, 40.0).await;
        let (status, bytes) = post_json(
            &app,
            "/api/foam/sheet.dxf",
            serde_json::json!({ "drawer_w": 500.0, "drawer_h": 400.0 }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let s = String::from_utf8_lossy(&bytes);
        assert!(s.contains("LWPOLYLINE\n8\npanel"), "{s}");
        assert!(s.contains("EOF"));
    }

    #[tokio::test]
    async fn the_foam_svg_has_the_check_strip() {
        let app = app();
        make_tool(&app, "wrench", 100.0, 40.0).await;
        let (status, bytes) = post_json(
            &app,
            "/api/foam/sheet.svg",
            serde_json::json!({ "drawer_w": 500.0, "drawer_h": 400.0 }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let s = String::from_utf8_lossy(&bytes);
        assert!(s.contains("PRINT AT 100%"));
        assert!(s.contains("ruler-100mm"));
    }

    #[tokio::test]
    async fn an_oversized_tool_is_a_409_naming_it() {
        let app = app();
        make_tool(&app, "hammer", 600.0, 50.0).await;
        let (status, bytes) = post_json(
            &app,
            "/api/foam/sheet",
            serde_json::json!({ "drawer_w": 500.0, "drawer_h": 400.0 }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let s = String::from_utf8_lossy(&bytes);
        assert!(s.contains("hammer"), "{s}");
    }

    #[tokio::test]
    async fn a_foam_sheet_with_no_tools_is_a_409() {
        let app = app();
        let (status, bytes) = post_json(
            &app,
            "/api/foam/sheet",
            serde_json::json!({ "drawer_w": 500.0, "drawer_h": 400.0 }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(String::from_utf8_lossy(&bytes).contains("no traced tools"));
    }
}
