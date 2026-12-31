//! Persistence: sqlite, one file, schema owned by versioned migrations.
//!
//! The store knows storage, not rules: it writes the rows it is handed and reads them back.
//! Domain rules live in `sporvaerk-core`.

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sporvaerk_core::{Cut, Knot, Point};

use std::path::Path;

/// A stored tool: its name, its measured thickness, its stations and its traced outline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tool {
    pub id: i64,
    pub name: String,
    pub thickness_mm: Option<f64>,
    pub stations: Vec<Station>,
    /// The traced outline in millimetres, centred on the tool's own origin.
    #[serde(default)]
    pub outline: Vec<Point>,
    /// The stored profile's axis (degrees CCW from +x) and depth step, when a profile exists.
    #[serde(default)]
    pub profile_axis_deg: Option<f64>,
    #[serde(default)]
    pub profile_step_mm: Option<f64>,
    /// What the side and end photos say about the underside, beyond the thickness.
    #[serde(default)]
    pub profile_shape: Option<ProfileShape>,
    /// Whether the traced outline is smoothed before the clearance is grown. Legacy default:
    /// true.
    #[serde(default = "default_smoothed")]
    pub smoothed: bool,
    /// The smoothing level in 0..1: the Douglas-Peucker tolerance is 0.3 + level * 1.2 mm.
    #[serde(default = "default_smooth_level")]
    pub smooth_level: f64,
    /// The tool's finger holes (its own frame, mm): the scoops that lift it out of a pocket.
    #[serde(default)]
    pub finger_holes: Vec<Cut>,
    /// The trace it was made from, when it was made from one.
    #[serde(default)]
    pub trace_id: Option<i64>,
    /// The first version's id, shared by all of a tool's versions.
    #[serde(default)]
    pub family: i64,
    #[serde(default)]
    pub version: i64,
    /// Degrees the outline has been turned from the trace: a bin that changes version turns
    /// its copy back by the difference, so the shape stays where it lies.
    #[serde(default)]
    pub frame_deg: f64,
    /// Deleted for good, and only still here for the saved bins that hold it.
    #[serde(default)]
    pub purged: bool,
}

fn default_smoothed() -> bool {
    true
}

fn default_smooth_level() -> f64 {
    0.5
}

/// The shape of a tool's underside, for a pocket floor that follows it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProfileShape {
    /// The underside's height above the tool's resting level at each station, mm, in the
    /// stations' order. Empty: the tool is taken to be symmetric about its middle.
    #[serde(default)]
    pub under: Vec<f64>,
    /// How far the underside rises in equal strips across the tool, as a part of its width,
    /// from the low end of the axis turned 90°. Empty: flat across.
    #[serde(default)]
    pub cross: Vec<f64>,
    /// Hand-tuned sections, in place of `under` and `cross`: the floor's rise in mm along the
    /// profile axis, and across it as a part of the tool's width.
    #[serde(default)]
    pub length: Vec<Knot>,
    #[serde(default)]
    pub width: Vec<Knot>,
    /// The photos' own traced points as sections, kept so they can be chosen later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traced: Option<Sections>,
}

/// Cross sections as the client draws them: along the line at `deg`, and across it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sections {
    pub deg: f64,
    pub length: Vec<Knot>,
    pub width: Vec<Knot>,
}

/// One stored thickness station, in millimetres along the profile axis.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Station {
    pub u: f64,
    pub thickness_mm: f64,
}

/// A tracing session: the uploaded photo, the corners found on it, the sheet (or the
/// reference pair) that scaled it. The photo is kept out of the JSON answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    pub id: i64,
    pub width: u32,
    pub height: u32,
    /// The four paper corners in photo pixels, once a sheet is set.
    #[serde(default)]
    pub corners: Option<[[f64; 2]; 4]>,
    /// The sheet's name ("a4", "letter", "a3", "tabloid"), once a sheet is set.
    #[serde(default)]
    pub sheet: Option<String>,
    /// "none" until a scale is chosen, then "sheet" or "reference".
    pub mode: String,
    /// The two-reference calibration, in photo pixels and millimetres, when `mode` is
    /// "reference".
    #[serde(default)]
    pub reference: Option<Reference>,
    /// Millimetres per pixel in the scaled photo.
    pub mm_per_px: Option<f64>,
    /// The traced outline (millimetres, the tool's frame) once the sheet or reference is set.
    #[serde(default)]
    pub outline: Vec<Point>,
    /// The smoothing level in 0..1 the stored outline was derived at.
    #[serde(default = "default_trace_level")]
    pub level: f64,
    /// Whether the stored outline was enforced mirror-symmetric.
    #[serde(default)]
    pub symmetrize: bool,
    /// The plumb rotation applied to the stored outline, degrees (NULL before a trace).
    #[serde(default)]
    pub aligned_deg: Option<f64>,
    /// The model that produced the stored mask, once a trace ran.
    #[serde(default)]
    pub model: Option<String>,
    /// The uploaded photo's bytes. Not serialized into an answer.
    #[serde(skip)]
    pub photo: Vec<u8>,
    /// The traced mask as a PNG the size of the corrected photo, for the overlay. Not serialized.
    #[serde(skip)]
    pub mask_png: Option<Vec<u8>>,
}

/// A caliper calibration: two points on the tool and the length they span.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reference {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub length_mm: f64,
}

fn default_trace_level() -> f64 {
    0.5
}

/// One placed tool on a stored bin's board: the pocket's bounding-box centre in the bin's
/// layout frame (mm from the top-left), the turn it sits at, and its resize and plane group.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredPlacement {
    pub tool_id: i64,
    pub x_mm: f64,
    pub y_mm: f64,
    #[serde(default)]
    pub rotation_deg: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u32>,
}

/// Everything a bin is stored from: its grid, its options and its placements in order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BinDraft {
    #[serde(default)]
    pub name: String,
    pub grid_x: f64,
    pub grid_y: f64,
    pub height_units: f64,
    pub magnets: bool,
    pub stacking_lip: bool,
    pub cutout_depth: f64,
    pub clearance: f64,
    pub cutout_chamfer: f64,
    /// Material kept between pockets and to the wall, mm (0 for a row stored before it).
    #[serde(default)]
    pub padding: f64,
    /// The bin's outer margin, mm (5 for a row stored before it).
    #[serde(default = "default_margin")]
    pub margin_mm: f64,
    /// The grid stays as it is instead of resizing to its contents.
    #[serde(default)]
    pub fixed_size: bool,
    /// Pockets keep apart; off lets them overlap.
    #[serde(default = "default_collide")]
    pub collide: bool,
    pub placements: Vec<StoredPlacement>,
    /// Bin-level finger channels (a scoop that spans several pockets), a JSON Cut array.
    #[serde(default)]
    pub channels: Vec<Cut>,
    /// Text labels on the bin's top face, a JSON Label array.
    #[serde(default)]
    pub labels: Vec<serde_json::Value>,
}

/// A stored bin: the draft's fields flat, plus the row's id and creation time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bin {
    pub id: i64,
    pub name: String,
    pub grid_x: f64,
    pub grid_y: f64,
    pub height_units: f64,
    pub magnets: bool,
    pub stacking_lip: bool,
    pub cutout_depth: f64,
    pub clearance: f64,
    pub cutout_chamfer: f64,
    /// Material kept between pockets and to the wall, mm (0 for a row stored before it).
    #[serde(default)]
    pub padding: f64,
    /// The bin's outer margin, mm (5 for a row stored before it).
    #[serde(default = "default_margin")]
    pub margin_mm: f64,
    /// The grid stays as it is instead of resizing to its contents.
    #[serde(default)]
    pub fixed_size: bool,
    /// Pockets keep apart; off lets them overlap.
    #[serde(default = "default_collide")]
    pub collide: bool,
    pub placements: Vec<StoredPlacement>,
    /// Bin-level finger channels, a JSON Cut array.
    #[serde(default)]
    pub channels: Vec<Cut>,
    /// Text labels on the bin's top face, a JSON Label array.
    #[serde(default)]
    pub labels: Vec<serde_json::Value>,
    pub created_at: String,
}

/// A store created from a file path. `:memory:` works for tests.
pub struct Store {
    conn: Connection,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("no tool with id {0}")]
    NotFound(i64),
}

/// Ordered schema migrations. Each entry is applied once, tracked by `PRAGMA user_version`.
const MIGRATIONS: &[&str] = &[
    // 0 -> 1: the tools table and their stations.
    "
    CREATE TABLE tools (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        thickness_mm REAL
    );
    CREATE TABLE thickness_stations (
        tool_id INTEGER NOT NULL REFERENCES tools(id) ON DELETE CASCADE,
        ordinal INTEGER NOT NULL,
        u REAL NOT NULL,
        thickness_mm REAL NOT NULL,
        PRIMARY KEY (tool_id, ordinal)
    );
    ",
    // 1 -> 2: the traced outline and the profile's axis/step.
    "
    ALTER TABLE tools ADD COLUMN outline TEXT;
    ALTER TABLE tools ADD COLUMN profile_axis_deg REAL;
    ALTER TABLE tools ADD COLUMN profile_step_mm REAL;
    ",
    // 2 -> 3: whether the outline is smoothed and at what level. The legacy default is
    // smoothed, so the column default is 1.
    "
    ALTER TABLE tools ADD COLUMN smoothed INTEGER NOT NULL DEFAULT 1;
    ALTER TABLE tools ADD COLUMN smooth_level REAL NOT NULL DEFAULT 0.5;
    ",
    // 3 -> 4: the tool's finger holes, a JSON array in the tool's own frame.
    "
    ALTER TABLE tools ADD COLUMN finger_holes TEXT;
    ",
    // 4 -> 5: tracing sessions: the uploaded photo, its corners and the scale chosen for it.
    "
    CREATE TABLE traces (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        photo BLOB NOT NULL,
        width INTEGER NOT NULL,
        height INTEGER NOT NULL,
        corners TEXT,
        sheet TEXT,
        mode TEXT NOT NULL DEFAULT 'none',
        reference TEXT,
        mm_per_px REAL,
        outline TEXT
    );
    ",
    // 5 -> 6: the traced mask (PNG, corrected-photo size) for the overlay.
    "
    ALTER TABLE traces ADD COLUMN mask BLOB;
    ",
    // 6 -> 7: the smoothing level the stored outline was derived at, and the model that
    // produced its mask.
    "
    ALTER TABLE traces ADD COLUMN level REAL NOT NULL DEFAULT 0.5;
    ALTER TABLE traces ADD COLUMN model TEXT;
    ",
    // 7 -> 8: whether the stored outline was enforced mirror-symmetric.
    "
    ALTER TABLE traces ADD COLUMN symmetrize INTEGER NOT NULL DEFAULT 0;
    ",
    // 8 -> 9: saved bins: their grid, options and placements (one JSON column, always written
    // and read whole).
    "
    CREATE TABLE bins (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        grid_x REAL NOT NULL,
        grid_y REAL NOT NULL,
        height_units REAL NOT NULL,
        magnets INTEGER NOT NULL,
        stacking_lip INTEGER NOT NULL,
        cutout_depth REAL NOT NULL,
        clearance REAL NOT NULL,
        cutout_chamfer REAL NOT NULL,
        placements TEXT NOT NULL,
        created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
    ",
    // 9 -> 10: soft delete. A tool can sit in the trash (deleted_at set) until it is purged;
    // while trashed it leaves the library but its stored bins keep their placements, so a
    // restore brings the layout back whole.
    "
    ALTER TABLE tools ADD COLUMN deleted_at TEXT;
    ",
    // 10 -> 11: the plumb rotation applied to the session outline, degrees (NULL when no
    // trace has run yet or the ring was already plumb). Fixed at the trace: a re-smooth
    // reuses it instead of re-measuring.
    "
    ALTER TABLE traces ADD COLUMN aligned_deg REAL;
    ",
    // 11 -> 12: a stored bin keeps its bin-level finger channels (a JSON array of Cut).
    "
    ALTER TABLE bins ADD COLUMN channels TEXT;
    ",
    // 12 -> 13: a stored bin keeps its padding (material kept around the pockets, mm).
    "
    ALTER TABLE bins ADD COLUMN padding REAL NOT NULL DEFAULT 0;
    ",
    // 13 -> 14: a stored bin keeps its outer margin (space kept clear at the wall, mm).
    "
    ALTER TABLE bins ADD COLUMN margin_mm REAL NOT NULL DEFAULT 5;
    ",
    // 15 -> 16: a stored bin keeps its text labels (a JSON array of Label objects).
    "
    ALTER TABLE bins ADD COLUMN labels TEXT;
    ",
    // 16 -> 17: photos of a tool by view; they go when the tool is purged.
    "
    CREATE TABLE tool_photos (
        tool_id INTEGER NOT NULL REFERENCES tools(id) ON DELETE CASCADE,
        view TEXT NOT NULL,
        photo BLOB NOT NULL,
        PRIMARY KEY (tool_id, view)
    );
    ",
    // 17 -> 18: a stored bin keeps whether its size is fixed.
    "
    ALTER TABLE bins ADD COLUMN fixed_size INTEGER NOT NULL DEFAULT 0;
    ",
    // 18 -> 19: a stored bin keeps whether its tools push each other apart.
    "
    ALTER TABLE bins ADD COLUMN collide INTEGER NOT NULL DEFAULT 1;
    ",
    // 19 -> 20: the trace a tool was made from, so its photo can be shown and traced again.
    "
    ALTER TABLE tools ADD COLUMN trace_id INTEGER;
    ",
    // 20 -> 21: versions of a tool share the first one's id as their family, and each keeps
    // how far its outline has been turned from the traced one.
    "
    ALTER TABLE tools ADD COLUMN family INTEGER;
    ALTER TABLE tools ADD COLUMN version INTEGER NOT NULL DEFAULT 1;
    ALTER TABLE tools ADD COLUMN frame_deg REAL NOT NULL DEFAULT 0;
    ",
    // 21 -> 22: the underside's shape, read from the side and end photos.
    "
    ALTER TABLE tools ADD COLUMN profile_shape TEXT;
    ",
    // 22 -> 23: a tool deleted for good while a saved bin still holds it is kept for that bin.
    "
    ALTER TABLE tools ADD COLUMN purged INTEGER NOT NULL DEFAULT 0;
    ",
];

/// Every id in the family of the tool `?1`.
const FAMILY: &str =
    "COALESCE(family, id) = (SELECT COALESCE(family, id) FROM tools WHERE id = ?1)";

/// The outer margin a row stored before the column reads, mm: the core default.
fn default_margin() -> f64 {
    5.0
}

fn default_collide() -> bool {
    true
}

/// The column list every tool read shares.
const TOOL_COLUMNS: &str = "id, name, thickness_mm, outline, profile_axis_deg, profile_step_mm, smoothed, smooth_level, finger_holes, trace_id, \
    COALESCE(family, id), version, frame_deg, profile_shape, purged";

/// Map one `tools` row (in `TOOL_COLUMNS` order) to a `Tool` without its stations.
fn tool_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Tool> {
    let outline_json: Option<String> = row.get(3)?;
    let outline: Vec<Point> = outline_json
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    Ok(Tool {
        id: row.get(0)?,
        name: row.get(1)?,
        thickness_mm: row.get(2)?,
        stations: Vec::new(),
        outline,
        profile_axis_deg: row.get(4)?,
        profile_step_mm: row.get(5)?,
        smoothed: row.get::<_, i64>(6)? != 0,
        smooth_level: row.get(7)?,
        finger_holes: row
            .get::<_, Option<String>>(8)?
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default(),
        trace_id: row.get(9)?,
        family: row.get(10)?,
        version: row.get(11)?,
        frame_deg: row.get(12)?,
        purged: row.get::<_, i64>(14)? != 0,
        profile_shape: row
            .get::<_, Option<String>>(13)?
            .and_then(|j| serde_json::from_str(&j).ok()),
    })
}

impl Store {
    /// Open (or create) the store at `path` and migrate it to the current schema.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    /// An in-memory store, for tests and probes.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let mut store = Store { conn };
        store.migrate()?;
        Ok(store)
    }

    fn version(&self) -> Result<i64, StoreError> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?)
    }

    /// Apply every migration the database has not seen, each in its own transaction, and
    /// record the new version. Re-opening a store at the current version does nothing.
    pub fn migrate(&mut self) -> Result<(), StoreError> {
        let mut version = self.version()?;
        while (version as usize) < MIGRATIONS.len() {
            let sql = MIGRATIONS[version as usize];
            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", version + 1)?;
            tx.commit()?;
            version += 1;
        }
        Ok(())
    }

    /// Create a tool with its optional thickness and outline.
    pub fn create_tool(
        &mut self,
        name: &str,
        thickness_mm: Option<f64>,
        outline: &[Point],
        finger_holes: &[Cut],
    ) -> Result<Tool, StoreError> {
        let outline_json = serde_json::to_string(outline).unwrap_or_else(|_| "[]".to_string());
        let holes_json = serde_json::to_string(finger_holes).unwrap_or_else(|_| "[]".to_string());
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO tools (name, thickness_mm, outline, finger_holes) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![name, thickness_mm, outline_json, holes_json],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(Tool {
            id,
            name: name.to_string(),
            thickness_mm,
            stations: Vec::new(),
            outline: outline.to_vec(),
            profile_axis_deg: None,
            profile_step_mm: None,
            profile_shape: None,
            purged: false,
            smoothed: true,
            smooth_level: 0.5,
            finger_holes: finger_holes.to_vec(),
            trace_id: None,
            family: id,
            version: 1,
            frame_deg: 0.0,
        })
    }

    /// Store the profile's axis and depth step beside its stations.
    pub fn set_profile_meta(
        &mut self,
        tool_id: i64,
        axis_deg: Option<f64>,
        step_mm: Option<f64>,
    ) -> Result<(), StoreError> {
        let n = self.conn.execute(
            "UPDATE tools SET profile_axis_deg = ?1, profile_step_mm = ?2 WHERE id = ?3",
            rusqlite::params![axis_deg, step_mm, tool_id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(tool_id));
        }
        Ok(())
    }

    /// Store or clear the underside's shape.
    pub fn set_profile_shape(
        &mut self,
        tool_id: i64,
        shape: Option<&ProfileShape>,
    ) -> Result<(), StoreError> {
        let json = shape.and_then(|s| serde_json::to_string(s).ok());
        let n = self.conn.execute(
            "UPDATE tools SET profile_shape = ?1 WHERE id = ?2",
            rusqlite::params![json, tool_id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(tool_id));
        }
        Ok(())
    }

    /// Keep a photo of a tool from one side, replacing the one it had.
    pub fn set_tool_photo(
        &mut self,
        tool_id: i64,
        view: &str,
        photo: &[u8],
    ) -> Result<(), StoreError> {
        self.get_tool(tool_id)?;
        self.conn.execute(
            "INSERT OR REPLACE INTO tool_photos (tool_id, view, photo) VALUES (?1, ?2, ?3)",
            rusqlite::params![tool_id, view, photo],
        )?;
        Ok(())
    }

    /// The views a tool has a photo for.
    pub fn tool_photo_views(&self, tool_id: i64) -> Result<Vec<String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT view FROM tool_photos WHERE tool_id = ?1 ORDER BY view")?;
        let rows = stmt.query_map([tool_id], |row| row.get(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn tool_photo(&self, tool_id: i64, view: &str) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT photo FROM tool_photos WHERE tool_id = ?1 AND view = ?2",
                rusqlite::params![tool_id, view],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn delete_tool_photo(&mut self, tool_id: i64, view: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "DELETE FROM tool_photos WHERE tool_id = ?1 AND view = ?2",
            rusqlite::params![tool_id, view],
        )?;
        Ok(())
    }

    /// Store whether the outline is smoothed and at what level.
    /// Copy a version, stations and photos with it, as its family's newest one.
    pub fn new_version(&mut self, from: i64) -> Result<Tool, StoreError> {
        let tx = self.conn.transaction()?;
        let n = tx.execute(
            "INSERT INTO tools (name, thickness_mm, outline, profile_axis_deg, profile_step_mm, \
             smoothed, smooth_level, finger_holes, trace_id, frame_deg, family, profile_shape, \
             deleted_at, purged) \
             SELECT name, thickness_mm, outline, profile_axis_deg, profile_step_mm, smoothed, \
             smooth_level, finger_holes, trace_id, frame_deg, COALESCE(family, id), profile_shape, \
             deleted_at, purged \
             FROM tools WHERE id = ?1",
            [from],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(from));
        }
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO thickness_stations (tool_id, ordinal, u, thickness_mm) \
             SELECT ?2, ordinal, u, thickness_mm FROM thickness_stations WHERE tool_id = ?1",
            [from, id],
        )?;
        tx.commit()?;
        self.join_family(id, from)?;
        self.get_tool(id)
    }

    /// Make `id` the newest version in the family of `of`, keeping the photos it lacks.
    pub fn join_family(&mut self, id: i64, of: i64) -> Result<(), StoreError> {
        let (family, newest): (i64, i64) = self.conn.query_row(
            &format!(
                "SELECT COALESCE(MAX(COALESCE(family, id)), 0), COALESCE(MAX(version), 0) \
                 FROM tools WHERE {FAMILY} AND id != ?2"
            ),
            [of, id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        if newest == 0 {
            return Err(StoreError::NotFound(of));
        }
        self.conn.execute(
            "UPDATE tools SET family = ?1, version = ?2 WHERE id = ?3",
            [family, newest + 1, id],
        )?;
        self.conn.execute(
            "INSERT OR IGNORE INTO tool_photos (tool_id, view, photo) \
             SELECT ?2, view, photo FROM tool_photos WHERE tool_id = ?1",
            [of, id],
        )?;
        Ok(())
    }

    pub fn set_frame(&mut self, tool_id: i64, deg: f64) -> Result<(), StoreError> {
        let n = self.conn.execute(
            "UPDATE tools SET frame_deg = ?1 WHERE id = ?2",
            rusqlite::params![deg, tool_id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(tool_id));
        }
        Ok(())
    }

    /// Keep the trace a tool was made from.
    pub fn set_trace_id(&mut self, tool_id: i64, trace_id: i64) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE tools SET trace_id = ?1 WHERE id = ?2",
            [trace_id, tool_id],
        )?;
        Ok(())
    }

    pub fn set_smoothing(
        &mut self,
        tool_id: i64,
        smoothed: bool,
        smooth_level: f64,
    ) -> Result<(), StoreError> {
        let n = self.conn.execute(
            "UPDATE tools SET smoothed = ?1, smooth_level = ?2 WHERE id = ?3",
            rusqlite::params![if smoothed { 1 } else { 0 }, smooth_level, tool_id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(tool_id));
        }
        Ok(())
    }

    /// Replace a tool's finger holes.
    /// Replace a tool's traced outline (its own frame, millimetres).
    pub fn set_outline(&mut self, tool_id: i64, outline: &[Point]) -> Result<(), StoreError> {
        let json = serde_json::to_string(outline).unwrap_or_else(|_| "[]".to_string());
        let n = self.conn.execute(
            "UPDATE tools SET outline = ?1 WHERE id = ?2",
            rusqlite::params![json, tool_id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(tool_id));
        }
        Ok(())
    }

    pub fn set_finger_holes(&mut self, tool_id: i64, holes: &[Cut]) -> Result<(), StoreError> {
        let json = serde_json::to_string(holes).unwrap_or_else(|_| "[]".to_string());
        let n = self.conn.execute(
            "UPDATE tools SET finger_holes = ?1 WHERE id = ?2",
            rusqlite::params![json, tool_id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(tool_id));
        }
        Ok(())
    }

    /// Change a tool's name in place (trimmed by the caller). A missing id is NotFound; a
    /// trashed tool is renamed too, its row is still there.
    pub fn rename_tool(&mut self, id: i64, name: &str) -> Result<Tool, StoreError> {
        let n = self.conn.execute(
            // every version of the tool goes by the name
            "UPDATE tools SET name = ?2 WHERE COALESCE(family, id) = \
             (SELECT COALESCE(family, id) FROM tools WHERE id = ?1)",
            rusqlite::params![id, name],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(id));
        }
        self.get_tool(id)
    }

    /// Read one tool and its stations, ordered along the profile axis.
    pub fn get_tool(&self, id: i64) -> Result<Tool, StoreError> {
        let mut tool = self
            .conn
            .query_row(
                &format!("SELECT {TOOL_COLUMNS} FROM tools WHERE id = ?1"),
                [id],
                tool_from_row,
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => StoreError::NotFound(id),
                other => StoreError::Sqlite(other),
            })?;
        let mut stmt = self.conn.prepare(
            "SELECT u, thickness_mm FROM thickness_stations WHERE tool_id = ?1 ORDER BY ordinal",
        )?;
        tool.stations = stmt
            .query_map([id], |row| {
                Ok(Station {
                    u: row.get(0)?,
                    thickness_mm: row.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(tool)
    }

    /// Every tool in the library (not in the trash), ordered by id. Two statements whatever
    /// the size of the library: one for the rows and one for all their stations.
    pub fn list_tools(&self) -> Result<Vec<Tool>, StoreError> {
        self.list_where("deleted_at IS NULL")
    }

    /// The tools waiting in the trash, ordered by id; the same two-query read as `list_tools`.
    pub fn list_trashed(&self) -> Result<Vec<Tool>, StoreError> {
        self.list_where("deleted_at IS NOT NULL")
    }

    /// Read the tools matching `where_clause` in one row query, then all stations in one more
    /// query grouped by tool id and attached. Shared by the two list paths so they cannot
    /// drift apart; `get_tool` stays its own two tiny queries for a single tool.
    fn list_where(&self, where_clause: &str) -> Result<Vec<Tool>, StoreError> {
        let sql = format!("SELECT {TOOL_COLUMNS} FROM tools WHERE {where_clause} ORDER BY id");
        let mut stmt = self.conn.prepare(&sql)?;
        let mut tools: Vec<Tool> = stmt
            .query_map([], tool_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        if tools.is_empty() {
            return Ok(tools);
        }
        // stations in one query, in the order the per-tool read gave: by tool, then ordinal
        let mut by_tool: std::collections::HashMap<i64, Vec<Station>> =
            std::collections::HashMap::new();
        let mut st = self.conn.prepare(
            "SELECT tool_id, u, thickness_mm FROM thickness_stations ORDER BY tool_id, ordinal",
        )?;
        let rows = st.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                Station {
                    u: row.get(1)?,
                    thickness_mm: row.get(2)?,
                },
            ))
        })?;
        for r in rows {
            let (id, s) = r?;
            by_tool.entry(id).or_default().push(s);
        }
        for t in &mut tools {
            if let Some(stations) = by_tool.remove(&t.id) {
                t.stations = stations;
            }
        }
        Ok(tools)
    }

    /// Replace a tool's thickness stations with `stations`, in order.
    pub fn replace_stations(
        &mut self,
        tool_id: i64,
        stations: &[Station],
    ) -> Result<Tool, StoreError> {
        // A tool that does not exist is an error, not an orphaned insert.
        self.get_tool(tool_id)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM thickness_stations WHERE tool_id = ?1",
            [tool_id],
        )?;
        for (i, s) in stations.iter().enumerate() {
            tx.execute(
                "INSERT INTO thickness_stations (tool_id, ordinal, u, thickness_mm) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![tool_id, i as i64, s.u, s.thickness_mm],
            )?;
        }
        tx.commit()?;
        self.get_tool(tool_id)
    }

    /// Move a tool to the trash. False when the id does not exist; trashing twice keeps the
    /// first timestamp and still answers true. Stored bins are left alone so a restore is whole.
    pub fn trash_tool(&mut self, id: i64) -> Result<bool, StoreError> {
        let n = self.conn.execute(
            &format!(
                "UPDATE tools SET deleted_at = COALESCE(deleted_at, datetime('now')) WHERE {FAMILY}"
            ),
            [id],
        )?;
        Ok(n > 0)
    }

    /// Bring a trashed tool back. False when the id does not exist.
    pub fn restore_tool(&mut self, id: i64) -> Result<bool, StoreError> {
        let n = self.conn.execute(
            &format!("UPDATE tools SET deleted_at = NULL, purged = 0 WHERE {FAMILY}"),
            [id],
        )?;
        Ok(n > 0)
    }

    /// Purge every trashed tool, exactly as `delete_tool` does. Returns how many left the trash.
    pub fn empty_trash(&mut self) -> Result<usize, StoreError> {
        let ids: Vec<(i64, bool)> = {
            let mut stmt = self
                .conn
                .prepare("SELECT id, purged FROM tools WHERE deleted_at IS NOT NULL ORDER BY id")?;
            let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let mut purged = 0;
        for (id, gone) in ids {
            if self.delete_tool(id)? && !gone {
                purged += 1;
            }
        }
        Ok(purged)
    }

    /// Delete a tool for good, every version of it. A version a saved bin holds is kept for that
    /// bin, out of the library and the trash, until a later purge finds no bin holding it.
    /// Returns whether the tool was there.
    pub fn delete_tool(&mut self, id: i64) -> Result<bool, StoreError> {
        let ids: Vec<i64> = {
            let mut stmt = self
                .conn
                .prepare(&format!("SELECT id FROM tools WHERE {FAMILY}"))?;
            let rows = stmt.query_map([id], |row| row.get(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let bins = self.list_bins(None)?;
        for version in &ids {
            let held = bins
                .iter()
                .any(|b| b.placements.iter().any(|p| p.tool_id == *version));
            let sql = if held {
                "UPDATE tools SET deleted_at = COALESCE(deleted_at, datetime('now')), purged = 1 \
                 WHERE id = ?1"
            } else {
                "DELETE FROM tools WHERE id = ?1"
            };
            self.conn.execute(sql, [version])?;
        }
        Ok(!ids.is_empty())
    }

    /// Store an uploaded photo as a new trace session. No scale yet.
    pub fn create_trace(
        &mut self,
        photo: &[u8],
        width: u32,
        height: u32,
    ) -> Result<Trace, StoreError> {
        self.conn.execute(
            "INSERT INTO traces (photo, width, height) VALUES (?1, ?2, ?3)",
            rusqlite::params![photo, width, height],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(Trace {
            id,
            width,
            height,
            corners: None,
            sheet: None,
            mode: "none".to_string(),
            reference: None,
            mm_per_px: None,
            outline: Vec::new(),
            level: default_trace_level(),
            symmetrize: false,
            aligned_deg: None,
            model: None,
            photo: Vec::new(),
            mask_png: None,
        })
    }

    /// Record the corners found at upload, before any scale is chosen.
    pub fn set_trace_detection(
        &mut self,
        id: i64,
        corners: Option<[[f64; 2]; 4]>,
        sheet: Option<&str>,
    ) -> Result<(), StoreError> {
        let json =
            corners.map(|c| serde_json::to_string(&c).unwrap_or_else(|_| "null".to_string()));
        let n = self.conn.execute(
            "UPDATE traces SET corners = ?1, sheet = ?2 WHERE id = ?3",
            rusqlite::params![json, sheet, id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(id));
        }
        Ok(())
    }

    /// Record that the trace is scaled by a sheet: its four corners and its name.
    pub fn set_trace_sheet(
        &mut self,
        id: i64,
        corners: [[f64; 2]; 4],
        sheet: &str,
        mm_per_px: f64,
    ) -> Result<(), StoreError> {
        let json = serde_json::to_string(&corners).unwrap_or_else(|_| "null".to_string());
        let n = self.conn.execute(
            "UPDATE traces SET corners = ?1, sheet = ?2, mode = 'sheet', reference = NULL, mm_per_px = ?3 WHERE id = ?4",
            rusqlite::params![json, sheet, mm_per_px, id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(id));
        }
        Ok(())
    }

    /// Record that the trace is scaled by a reference pair: two points and their length.
    pub fn set_trace_reference(
        &mut self,
        id: i64,
        reference: Reference,
        mm_per_px: f64,
    ) -> Result<(), StoreError> {
        let json = serde_json::to_string(&reference).unwrap_or_else(|_| "null".to_string());
        let n = self.conn.execute(
            "UPDATE traces SET corners = NULL, sheet = NULL, mode = 'reference', reference = ?1, mm_per_px = ?2 WHERE id = ?3",
            rusqlite::params![json, mm_per_px, id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(id));
        }
        Ok(())
    }

    /// Store the traced outline (millimetres, the tool's frame), the smoothing level it was
    /// derived at, the model that produced the mask and whether it was enforced symmetric,
    /// on a trace session.
    #[allow(clippy::too_many_arguments)]
    pub fn set_trace_outline(
        &mut self,
        id: i64,
        outline: &[Point],
        level: f64,
        model: &str,
        symmetrize: bool,
        aligned_deg: Option<f64>,
    ) -> Result<(), StoreError> {
        let json = serde_json::to_string(outline).unwrap_or_else(|_| "[]".to_string());
        let n = self.conn.execute(
            "UPDATE traces SET outline = ?1, level = ?2, model = ?3, symmetrize = ?4, aligned_deg = ?5 WHERE id = ?6",
            rusqlite::params![json, level, model, if symmetrize { 1 } else { 0 }, aligned_deg, id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(id));
        }
        Ok(())
    }

    /// Replace a trace session's outline only, keeping its level, model and symmetry flag:
    /// this is a manual point edit on the ring the trace answered.
    pub fn set_trace_points(&mut self, id: i64, outline: &[Point]) -> Result<(), StoreError> {
        let json = serde_json::to_string(outline).unwrap_or_else(|_| "[]".to_string());
        let n = self.conn.execute(
            "UPDATE traces SET outline = ?1 WHERE id = ?2",
            rusqlite::params![json, id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(id));
        }
        Ok(())
    }

    /// Store the traced mask (PNG, the corrected photo's size) on a trace session.
    pub fn set_trace_mask(&mut self, id: i64, png: &[u8]) -> Result<(), StoreError> {
        let n = self.conn.execute(
            "UPDATE traces SET mask = ?1 WHERE id = ?2",
            rusqlite::params![png, id],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(id));
        }
        Ok(())
    }

    /// Read one trace session, photo bytes included.
    pub fn get_trace(&self, id: i64) -> Result<Trace, StoreError> {
        self.conn
            .query_row(
                "SELECT id, width, height, corners, sheet, mode, reference, mm_per_px, outline, photo, mask, level, model, symmetrize, aligned_deg FROM traces WHERE id = ?1",
                [id],
                |row| {
                    Ok(Trace {
                        id: row.get(0)?,
                        width: row.get(1)?,
                        height: row.get(2)?,
                        corners: row
                            .get::<_, Option<String>>(3)?
                            .and_then(|j| serde_json::from_str(&j).ok()),
                        sheet: row.get(4)?,
                        mode: row.get(5)?,
                        reference: row
                            .get::<_, Option<String>>(6)?
                            .and_then(|j| serde_json::from_str(&j).ok()),
                        mm_per_px: row.get(7)?,
                        outline: row
                            .get::<_, Option<String>>(8)?
                            .and_then(|j| serde_json::from_str(&j).ok())
                            .unwrap_or_default(),
                        photo: row.get(9)?,
                        mask_png: row.get(10)?,
                        level: row.get(11)?,
                        model: row.get(12)?,
                        symmetrize: row.get::<_, i64>(13)? != 0,
                        aligned_deg: row.get(14)?,
                    })
                },
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => StoreError::NotFound(id),
                other => StoreError::Sqlite(other),
            })
    }

    /// Delete a trace session. Returns whether a row was removed.
    pub fn delete_trace(&mut self, id: i64) -> Result<bool, StoreError> {
        let n = self
            .conn
            .execute("DELETE FROM traces WHERE id = ?1", [id])?;
        Ok(n > 0)
    }
}

impl Store {
    fn row_to_bin(row: &rusqlite::Row<'_>) -> rusqlite::Result<Bin> {
        let placements_json: String = row.get(10)?;
        let placements: Vec<StoredPlacement> =
            serde_json::from_str(&placements_json).unwrap_or_default();
        let channels: Vec<Cut> = row
            .get::<_, Option<String>>(11)?
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let labels: Vec<serde_json::Value> = row
            .get::<_, Option<String>>(15)?
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        Ok(Bin {
            id: row.get(0)?,
            name: row.get(1)?,
            grid_x: row.get(2)?,
            grid_y: row.get(3)?,
            height_units: row.get(4)?,
            magnets: row.get::<_, i64>(5)? != 0,
            stacking_lip: row.get::<_, i64>(6)? != 0,
            cutout_depth: row.get(7)?,
            clearance: row.get(8)?,
            cutout_chamfer: row.get(9)?,
            placements,
            channels,
            labels,
            created_at: row.get(12)?,
            padding: row.get(13)?,
            margin_mm: row.get(14)?,
            fixed_size: row.get::<_, i64>(16)? != 0,
            collide: row.get::<_, i64>(17)? != 0,
        })
    }

    const BIN_COLUMNS: &'static str = "id, name, grid_x, grid_y, height_units, magnets, \
        stacking_lip, cutout_depth, clearance, cutout_chamfer, placements, channels, created_at, \
        padding, margin_mm, labels, fixed_size, collide";

    /// Store a new bin from its draft; its placements keep the order given.
    pub fn create_bin(&mut self, draft: &BinDraft) -> Result<Bin, StoreError> {
        let placements = serde_json::to_string(&draft.placements).unwrap_or_else(|_| "[]".into());
        let channels = serde_json::to_string(&draft.channels).unwrap_or_else(|_| "[]".into());
        let labels = serde_json::to_string(&draft.labels).unwrap_or_else(|_| "[]".into());
        self.conn.execute(
            "INSERT INTO bins (name, grid_x, grid_y, height_units, magnets, stacking_lip, \
             cutout_depth, clearance, cutout_chamfer, placements, channels, padding, margin_mm, \
             labels, fixed_size, collide) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, \
             ?15, ?16)",
            rusqlite::params![
                draft.name,
                draft.grid_x,
                draft.grid_y,
                draft.height_units,
                draft.magnets as i64,
                draft.stacking_lip as i64,
                draft.cutout_depth,
                draft.clearance,
                draft.cutout_chamfer,
                placements,
                channels,
                draft.padding,
                draft.margin_mm,
                labels,
                draft.fixed_size as i64,
                draft.collide as i64
            ],
        )?;
        let id = self.conn.last_insert_rowid();
        self.get_bin(id)
    }

    /// One stored bin by id; a missing id is `NotFound`.
    pub fn get_bin(&mut self, id: i64) -> Result<Bin, StoreError> {
        let sql = format!("SELECT {} FROM bins WHERE id = ?1", Self::BIN_COLUMNS);
        let mut stmt = self.conn.prepare(&sql)?;
        let mut rows = stmt.query([id])?;
        match rows.next()? {
            Some(row) => Self::row_to_bin(row).map_err(StoreError::from),
            None => Err(StoreError::NotFound(id)),
        }
    }

    /// Every stored bin, oldest first; with a tool id only the bins whose board holds it.
    pub fn list_bins(&mut self, tool_id: Option<i64>) -> Result<Vec<Bin>, StoreError> {
        let sql = format!("SELECT {} FROM bins ORDER BY id", Self::BIN_COLUMNS);
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], Self::row_to_bin)?;
        let mut out = Vec::new();
        for row in rows {
            let b = row?;
            if let Some(t) = tool_id
                && !b.placements.iter().any(|p| p.tool_id == t)
            {
                continue;
            }
            out.push(b);
        }
        Ok(out)
    }

    /// Replace a stored bin's grid, options and placements; a missing id is `NotFound`.
    pub fn replace_bin(&mut self, id: i64, draft: &BinDraft) -> Result<Bin, StoreError> {
        let placements = serde_json::to_string(&draft.placements).unwrap_or_else(|_| "[]".into());
        let channels = serde_json::to_string(&draft.channels).unwrap_or_else(|_| "[]".into());
        let labels = serde_json::to_string(&draft.labels).unwrap_or_else(|_| "[]".into());
        let n = self.conn.execute(
            "UPDATE bins SET name = ?1, grid_x = ?2, grid_y = ?3, height_units = ?4, \
             magnets = ?5, stacking_lip = ?6, cutout_depth = ?7, clearance = ?8, \
             cutout_chamfer = ?9, placements = ?10, channels = ?11, padding = ?12, \
             margin_mm = ?13, labels = ?14, fixed_size = ?15, collide = ?16 WHERE id = ?17",
            rusqlite::params![
                draft.name,
                draft.grid_x,
                draft.grid_y,
                draft.height_units,
                draft.magnets as i64,
                draft.stacking_lip as i64,
                draft.cutout_depth,
                draft.clearance,
                draft.cutout_chamfer,
                placements,
                channels,
                draft.padding,
                draft.margin_mm,
                labels,
                draft.fixed_size as i64,
                draft.collide as i64,
                id
            ],
        )?;
        if n == 0 {
            return Err(StoreError::NotFound(id));
        }
        self.get_bin(id)
    }

    /// Delete a stored bin; false when the id did not exist.
    pub fn delete_bin(&mut self, id: i64) -> Result<bool, StoreError> {
        let n = self.conn.execute("DELETE FROM bins WHERE id = ?1", [id])?;
        Ok(n > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_store_is_migrated_to_the_current_version() {
        let store = Store::open_in_memory().unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        assert!(store.list_tools().unwrap().is_empty());
    }

    #[test]
    fn a_tool_round_trips_through_sqlite() {
        let mut store = Store::open_in_memory().unwrap();
        let created = store
            .create_tool("Bahco 2101G-160", Some(20.0), &[], &[])
            .unwrap();
        let read = store.get_tool(created.id).unwrap();
        assert_eq!(read.name, "Bahco 2101G-160");
        assert_eq!(read.thickness_mm, Some(20.0));
    }

    #[test]
    fn stations_replace_and_stay_ordered() {
        let mut store = Store::open_in_memory().unwrap();
        let tool = store.create_tool("driver", None, &[], &[]).unwrap();
        store
            .replace_stations(
                tool.id,
                &[
                    Station {
                        u: 0.0,
                        thickness_mm: 33.0,
                    },
                    Station {
                        u: 30.0,
                        thickness_mm: 13.0,
                    },
                ],
            )
            .unwrap();
        let read = store.get_tool(tool.id).unwrap();
        assert_eq!(read.stations.len(), 2);
        assert_eq!(read.stations[0].u, 0.0);
        assert_eq!(read.stations[1].thickness_mm, 13.0);

        // Replacing removes the previous rows rather than appending.
        store
            .replace_stations(
                tool.id,
                &[Station {
                    u: 5.0,
                    thickness_mm: 20.0,
                }],
            )
            .unwrap();
        let read = store.get_tool(tool.id).unwrap();
        assert_eq!(read.stations.len(), 1);
        assert_eq!(read.stations[0].u, 5.0);
    }

    #[test]
    fn deleting_a_tool_removes_its_stations() {
        let mut store = Store::open_in_memory().unwrap();
        let tool = store.create_tool("x", None, &[], &[]).unwrap();
        store
            .replace_stations(
                tool.id,
                &[Station {
                    u: 1.0,
                    thickness_mm: 2.0,
                }],
            )
            .unwrap();
        assert!(store.delete_tool(tool.id).unwrap());
        assert!(matches!(
            store.get_tool(tool.id),
            Err(StoreError::NotFound(_))
        ));
        let remaining: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM thickness_stations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(remaining, 0);
    }

    #[test]
    fn a_missing_tool_is_not_found_not_a_sqlite_error() {
        let store = Store::open_in_memory().unwrap();
        assert!(matches!(store.get_tool(42), Err(StoreError::NotFound(42))));
    }

    #[test]
    fn a_file_store_reopens_with_its_rows_and_version() {
        let dir = std::env::temp_dir().join(format!("sporvaerk-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("reopen.db");
        let _ = std::fs::remove_file(&path);
        {
            let mut store = Store::open(&path).unwrap();
            store.create_tool("kept", Some(1.5), &[], &[]).unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        assert_eq!(store.list_tools().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_outline_and_profile_meta_round_trip() {
        let mut store = Store::open_in_memory().unwrap();
        let outline = vec![
            Point { x: -20.0, y: -10.0 },
            Point { x: 20.0, y: -10.0 },
            Point { x: 20.0, y: 10.0 },
            Point { x: -20.0, y: 10.0 },
        ];
        let tool = store
            .create_tool("outlined", Some(20.0), &outline, &[])
            .unwrap();
        assert_eq!(tool.outline, outline);
        store
            .set_profile_meta(tool.id, Some(15.0), Some(0.1))
            .unwrap();
        let read = store.get_tool(tool.id).unwrap();
        assert_eq!(read.outline, outline);
        assert_eq!(read.profile_axis_deg, Some(15.0));
        assert_eq!(read.profile_step_mm, Some(0.1));
        assert!(matches!(
            store.set_profile_meta(99, Some(0.0), Some(0.1)),
            Err(StoreError::NotFound(99))
        ));
    }

    #[test]
    fn an_older_store_migrates_to_the_outline_schema() {
        // a version-1 database: tools without the outline columns
        let dir = std::env::temp_dir().join(format!("sporvaerk-store-mig-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v1.db");
        let _ = std::fs::remove_file(&path);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE tools (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, thickness_mm REAL);
                 CREATE TABLE thickness_stations (tool_id INTEGER NOT NULL REFERENCES tools(id) ON DELETE CASCADE, ordinal INTEGER NOT NULL, u REAL NOT NULL, thickness_mm REAL NOT NULL, PRIMARY KEY (tool_id, ordinal));
                 PRAGMA user_version = 1;",
            )
            .unwrap();
            conn.execute(
                "INSERT INTO tools (name, thickness_mm) VALUES ('old', 3.0)",
                [],
            )
            .unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        let tools = store.list_tools().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "old");
        assert!(tools[0].outline.is_empty());
        assert_eq!(tools[0].profile_axis_deg, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_smoothing_flags_default_on_and_round_trip() {
        let mut store = Store::open_in_memory().unwrap();
        let tool = store.create_tool("traced", None, &[], &[]).unwrap();
        assert!(tool.smoothed, "legacy default: smoothed");
        assert_eq!(tool.smooth_level, 0.5);
        store.set_smoothing(tool.id, false, 0.25).unwrap();
        let read = store.get_tool(tool.id).unwrap();
        assert!(!read.smoothed);
        assert_eq!(read.smooth_level, 0.25);
        assert!(matches!(
            store.set_smoothing(99, true, 0.5),
            Err(StoreError::NotFound(99))
        ));
    }

    #[test]
    fn a_version_two_store_migrates_to_the_smoothing_flags() {
        // the version-2 schema: outline and profile meta, no smoothing columns
        let dir = std::env::temp_dir().join(format!("sporvaerk-store-mig2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v2.db");
        let _ = std::fs::remove_file(&path);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE tools (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, thickness_mm REAL, outline TEXT, profile_axis_deg REAL, profile_step_mm REAL);
                 CREATE TABLE thickness_stations (tool_id INTEGER NOT NULL REFERENCES tools(id) ON DELETE CASCADE, ordinal INTEGER NOT NULL, u REAL NOT NULL, thickness_mm REAL NOT NULL, PRIMARY KEY (tool_id, ordinal));
                 PRAGMA user_version = 2;",
            )
            .unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        let tools = store.list_tools().unwrap();
        assert!(tools.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn finger_holes_round_trip_through_the_store() {
        let mut store = Store::open_in_memory().unwrap();
        let holes = vec![Cut {
            x: 4.0,
            y: -6.0,
            radius: 8.0,
            shape: sporvaerk_core::CutShape::Circle,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: Some(12.0),
            pinned_to: None,
            group: None,
        }];
        let tool = store
            .create_tool("scooped", Some(20.0), &[], &holes)
            .unwrap();
        assert_eq!(tool.finger_holes, holes);
        let read = store.get_tool(tool.id).unwrap();
        assert_eq!(read.finger_holes, holes);
        store.set_finger_holes(tool.id, &[]).unwrap();
        assert!(store.get_tool(tool.id).unwrap().finger_holes.is_empty());
        assert!(matches!(
            store.set_finger_holes(99, &holes),
            Err(StoreError::NotFound(99))
        ));
    }

    #[test]
    fn a_version_three_store_migrates_to_finger_holes() {
        let dir = std::env::temp_dir().join(format!("sporvaerk-store-mig3-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v3.db");
        let _ = std::fs::remove_file(&path);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE tools (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, thickness_mm REAL, outline TEXT, profile_axis_deg REAL, profile_step_mm REAL, smoothed INTEGER NOT NULL DEFAULT 1, smooth_level REAL NOT NULL DEFAULT 0.5);
                 CREATE TABLE thickness_stations (tool_id INTEGER NOT NULL REFERENCES tools(id) ON DELETE CASCADE, ordinal INTEGER NOT NULL, u REAL NOT NULL, thickness_mm REAL NOT NULL, PRIMARY KEY (tool_id, ordinal));
                 PRAGMA user_version = 3;",
            )
            .unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        assert!(store.list_tools().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_finger_hole_row_written_as_a_plain_shape_name_still_loads() {
        // migration 4 wrote the hole shape as a bare string name; the enum parses it
        let dir =
            std::env::temp_dir().join(format!("sporvaerk-store-holes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("holes.db");
        let _ = std::fs::remove_file(&path);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE tools (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, thickness_mm REAL, outline TEXT, profile_axis_deg REAL, profile_step_mm REAL, smoothed INTEGER NOT NULL DEFAULT 1, smooth_level REAL NOT NULL DEFAULT 0.5, finger_holes TEXT);
                 CREATE TABLE thickness_stations (tool_id INTEGER NOT NULL REFERENCES tools(id) ON DELETE CASCADE, ordinal INTEGER NOT NULL, u REAL NOT NULL, thickness_mm REAL NOT NULL, PRIMARY KEY (tool_id, ordinal));
                 INSERT INTO tools (name, thickness_mm, outline, finger_holes) VALUES ('old', 20.0, '[]', '[{\"x\":1.0,\"y\":2.0,\"radius\":3.0,\"shape\":\"cylinder\",\"rotation\":0.0}]');
                 PRAGMA user_version = 4;",
            )
            .unwrap();
        }
        let store = Store::open(&path).unwrap();
        let tool = store.get_tool(1).unwrap();
        assert_eq!(tool.finger_holes.len(), 1);
        assert_eq!(
            tool.finger_holes[0].shape,
            sporvaerk_core::CutShape::Cylinder
        );
        assert_eq!(tool.finger_holes[0].radius, 3.0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_version_eight_store_gains_the_bins_table() {
        let dir =
            std::env::temp_dir().join(format!("sporvaerk-store-mig-bins-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v8.db");
        let _ = std::fs::remove_file(&path);
        {
            // a version-8 database: every table except bins, and no trash column yet
            let store = Store::open(&path).unwrap();
            store
                .conn
                .execute_batch(
                    "DROP TABLE tool_photos; DROP TABLE bins; ALTER TABLE tools DROP COLUMN deleted_at; \
                     ALTER TABLE traces DROP COLUMN aligned_deg; \
                     ALTER TABLE tools DROP COLUMN trace_id; ALTER TABLE tools DROP COLUMN family; \
                     ALTER TABLE tools DROP COLUMN version; ALTER TABLE tools DROP COLUMN frame_deg; \
                     ALTER TABLE tools DROP COLUMN profile_shape; \
                     ALTER TABLE tools DROP COLUMN purged; \
                     PRAGMA user_version = 8;",
                )
                .unwrap();
        }
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        // the migrated table is usable
        let tool = store.create_tool("a", None, &[], &[]).unwrap();
        let bin = store
            .create_bin(&draft(vec![place(tool.id, 63.0, 84.0, 0.0)]))
            .unwrap();
        assert_eq!(store.get_bin(bin.id).unwrap().placements.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_trashed_tool_waits_in_the_trash_until_restored() {
        let mut store = Store::open_in_memory().unwrap();
        let a = store.create_tool("a", None, &[], &[]).unwrap().id;
        let b = store.create_tool("b", None, &[], &[]).unwrap().id;
        assert!(store.trash_tool(a).unwrap());
        // out of the library, in the trash; still readable so a stored bin can rebuild
        assert_eq!(store.list_tools().unwrap().len(), 1);
        assert_eq!(store.list_tools().unwrap()[0].id, b);
        assert_eq!(store.list_trashed().unwrap().len(), 1);
        assert_eq!(store.list_trashed().unwrap()[0].id, a);
        assert_eq!(store.get_tool(a).unwrap().name, "a");
        // trashing twice is a no-op that still answers true
        assert!(store.trash_tool(a).unwrap());
        assert_eq!(store.list_trashed().unwrap().len(), 1);
        // restore brings it back
        assert!(store.restore_tool(a).unwrap());
        assert_eq!(store.list_tools().unwrap().len(), 2);
        assert!(store.list_trashed().unwrap().is_empty());
        // an unknown id is not a trash: it is "no such tool"
        assert!(!store.trash_tool(9999).unwrap());
        assert!(!store.restore_tool(9999).unwrap());
    }

    #[test]
    fn trashing_a_tool_leaves_its_stored_bin_alone() {
        let mut store = Store::open_in_memory().unwrap();
        let a = store.create_tool("a", None, &[], &[]).unwrap().id;
        let bin = store
            .create_bin(&draft(vec![place(a, 63.0, 84.0, 0.0)]))
            .unwrap();
        // trashed: the bin keeps its placement, so a restore brings the layout back whole
        assert!(store.trash_tool(a).unwrap());
        assert_eq!(store.get_bin(bin.id).unwrap().placements.len(), 1);
        // restored: the board still holds the tool
        assert!(store.restore_tool(a).unwrap());
        assert_eq!(store.get_bin(bin.id).unwrap().placements.len(), 1);
        // purged: the bin still holds it
        assert!(store.delete_tool(a).unwrap());
        assert_eq!(store.get_bin(bin.id).unwrap().placements.len(), 1);
        assert!(store.get_tool(a).unwrap().purged);
    }

    #[test]
    fn emptying_the_trash_purges_every_trashed_tool() {
        let mut store = Store::open_in_memory().unwrap();
        let a = store.create_tool("a", None, &[], &[]).unwrap().id;
        let b = store.create_tool("b", None, &[], &[]).unwrap().id;
        let c = store.create_tool("c", None, &[], &[]).unwrap().id;
        let bin = store
            .create_bin(&draft(vec![place(a, 63.0, 84.0, 0.0)]))
            .unwrap();
        assert!(store.trash_tool(a).unwrap());
        assert!(store.trash_tool(b).unwrap());
        assert_eq!(store.empty_trash().unwrap(), 2);
        assert_eq!(store.list_tools().unwrap().len(), 1);
        assert_eq!(store.list_tools().unwrap()[0].id, c);
        assert!(matches!(store.get_tool(b), Err(StoreError::NotFound(_))));
        // the tool a bin holds is kept for it, marked as gone
        let held = store.list_trashed().unwrap();
        assert_eq!(
            held.iter().map(|t| (t.id, t.purged)).collect::<Vec<_>>(),
            [(a, true)]
        );
        assert_eq!(store.get_bin(bin.id).unwrap().placements.len(), 1);
        // emptying an empty trash is zero, not an error
        assert_eq!(store.empty_trash().unwrap(), 0);
    }

    #[test]
    fn a_version_nine_store_gains_the_trash_column() {
        let dir =
            std::env::temp_dir().join(format!("sporvaerk-store-mig-trash-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v9.db");
        let _ = std::fs::remove_file(&path);
        {
            let store = Store::open(&path).unwrap();
            store
                .conn
                .execute_batch(
                    "DROP TABLE tool_photos; ALTER TABLE tools DROP COLUMN deleted_at; \
                     ALTER TABLE traces DROP COLUMN aligned_deg; \
                     ALTER TABLE bins DROP COLUMN channels; \
                     ALTER TABLE bins DROP COLUMN padding; \
                     ALTER TABLE bins DROP COLUMN margin_mm; \
                     ALTER TABLE bins DROP COLUMN labels; \
                     ALTER TABLE bins DROP COLUMN fixed_size; \
                     ALTER TABLE bins DROP COLUMN collide; \
                     ALTER TABLE tools DROP COLUMN trace_id; ALTER TABLE tools DROP COLUMN family; \
                     ALTER TABLE tools DROP COLUMN version; ALTER TABLE tools DROP COLUMN frame_deg; \
                     ALTER TABLE tools DROP COLUMN profile_shape; \
                     ALTER TABLE tools DROP COLUMN purged; \
                     PRAGMA user_version = 9;",
                )
                .unwrap();
        }
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        let tool = store.create_tool("a", None, &[], &[]).unwrap();
        assert!(store.trash_tool(tool.id).unwrap());
        assert_eq!(store.list_trashed().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn versions_share_a_family_and_go_together() {
        let mut store = Store::open_in_memory().unwrap();
        let first = store.create_tool("saw", None, &[], &[]).unwrap();
        store.set_frame(first.id, 30.0).unwrap();
        let second = store.new_version(first.id).unwrap();
        assert_eq!(
            (second.family, second.version, second.frame_deg),
            (first.id, 2, 30.0)
        );
        let traced = store.create_tool("saw", None, &[], &[]).unwrap();
        store.join_family(traced.id, first.id).unwrap();
        assert_eq!(store.get_tool(traced.id).unwrap().version, 3);
        store.rename_tool(second.id, "tenon saw").unwrap();
        assert_eq!(store.get_tool(first.id).unwrap().name, "tenon saw");
        assert!(store.trash_tool(first.id).unwrap());
        assert_eq!(store.list_trashed().unwrap().len(), 3);
        assert!(store.delete_tool(second.id).unwrap());
        assert!(store.list_trashed().unwrap().is_empty());
    }

    #[test]
    fn a_tool_name_can_be_changed() {
        let mut store = Store::open_in_memory().unwrap();
        let tool = store.create_tool("old", None, &[], &[]).unwrap();
        let renamed = store.rename_tool(tool.id, "new").unwrap();
        assert_eq!(renamed.id, tool.id);
        assert_eq!(renamed.name, "new");
        assert_eq!(store.get_tool(tool.id).unwrap().name, "new");
        assert_eq!(store.list_tools().unwrap()[0].name, "new");
    }

    #[test]
    fn renaming_a_missing_tool_is_not_found() {
        let mut store = Store::open_in_memory().unwrap();
        assert!(matches!(
            store.rename_tool(9999, "x"),
            Err(StoreError::NotFound(9999))
        ));
    }

    #[test]
    fn a_trashed_tool_can_still_be_renamed() {
        let mut store = Store::open_in_memory().unwrap();
        let tool = store.create_tool("old", None, &[], &[]).unwrap();
        assert!(store.trash_tool(tool.id).unwrap());
        assert_eq!(store.rename_tool(tool.id, "new").unwrap().name, "new");
        assert_eq!(store.list_trashed().unwrap()[0].name, "new");
    }

    #[test]
    fn an_outline_is_set_on_a_stored_tool() {
        let mut store = Store::open_in_memory().unwrap();
        let tool = store.create_tool("bare", None, &[], &[]).unwrap();
        let outline = vec![
            Point { x: -10.0, y: -5.0 },
            Point { x: 10.0, y: -5.0 },
            Point { x: 10.0, y: 5.0 },
            Point { x: -10.0, y: 5.0 },
        ];
        store.set_outline(tool.id, &outline).unwrap();
        assert_eq!(store.get_tool(tool.id).unwrap().outline, outline);
        assert!(matches!(
            store.set_outline(99, &outline),
            Err(StoreError::NotFound(99))
        ));
    }

    #[test]
    fn a_trace_session_stores_its_photo_corners_and_scale() {
        let mut store = Store::open_in_memory().unwrap();
        let photo = vec![1u8, 2, 3, 4, 5];
        let trace = store.create_trace(&photo, 2268, 2785).unwrap();
        assert_eq!(trace.mode, "none");
        assert_eq!(store.get_trace(trace.id).unwrap().photo, photo);
        let corners = [[10.0, 20.0], [100.0, 20.0], [100.0, 140.0], [10.0, 140.0]];
        store.set_trace_sheet(trace.id, corners, "a4", 0.1).unwrap();
        let read = store.get_trace(trace.id).unwrap();
        assert_eq!(read.mode, "sheet");
        assert_eq!(read.sheet.as_deref(), Some("a4"));
        assert_eq!(read.corners, Some(corners));
        assert_eq!(read.mm_per_px, Some(0.1));
        // a reference calibration replaces the sheet scale
        store
            .set_trace_reference(
                trace.id,
                Reference {
                    start: [0.0, 0.0],
                    end: [200.0, 0.0],
                    length_mm: 100.0,
                },
                0.5,
            )
            .unwrap();
        let read = store.get_trace(trace.id).unwrap();
        assert_eq!(read.mode, "reference");
        assert_eq!(read.sheet, None);
        assert_eq!(read.corners, None);
        assert_eq!(read.reference.unwrap().length_mm, 100.0);
        assert_eq!(read.mm_per_px, Some(0.5));
        assert!(store.delete_trace(trace.id).unwrap());
        assert!(matches!(
            store.get_trace(trace.id),
            Err(StoreError::NotFound(_))
        ));
        assert!(matches!(
            store.set_trace_sheet(99, corners, "a4", 0.1),
            Err(StoreError::NotFound(99))
        ));
    }

    #[test]
    fn a_trace_session_stores_its_outline_and_the_level_it_came_from() {
        let mut store = Store::open_in_memory().unwrap();
        let trace = store.create_trace(&[1u8], 10, 10).unwrap();
        assert_eq!(trace.level, 0.5, "a new session sits at the default level");
        let outline = vec![
            Point { x: -10.0, y: -5.0 },
            Point { x: 10.0, y: -5.0 },
            Point { x: 10.0, y: 5.0 },
            Point { x: -10.0, y: 5.0 },
        ];
        assert_eq!(trace.model, None, "no model before a trace");
        store
            .set_trace_outline(trace.id, &outline, 0.8, "birefnet-v2", true, None)
            .unwrap();
        let read = store.get_trace(trace.id).unwrap();
        assert_eq!(read.outline, outline);
        assert_eq!(read.level, 0.8);
        assert_eq!(read.model.as_deref(), Some("birefnet-v2"));
        assert!(matches!(
            store.set_trace_outline(99, &outline, 0.5, "birefnet-v2", false, None),
            Err(StoreError::NotFound(99))
        ));
    }

    #[test]
    fn a_manual_point_edit_replaces_only_the_outline() {
        let mut store = Store::open_in_memory().unwrap();
        let trace = store.create_trace(&[1u8], 10, 10).unwrap();
        let traced = vec![
            Point { x: -10.0, y: -5.0 },
            Point { x: 10.0, y: -5.0 },
            Point { x: 10.0, y: 5.0 },
            Point { x: -10.0, y: 5.0 },
        ];
        store
            .set_trace_outline(trace.id, &traced, 0.75, "birefnet-v2", true, None)
            .unwrap();
        // move one vertex: a notch pulled in 2 mm
        let mut edited = traced.clone();
        edited[1] = Point { x: 8.0, y: -5.0 };
        store.set_trace_points(trace.id, &edited).unwrap();
        let read = store.get_trace(trace.id).unwrap();
        assert_eq!(read.outline, edited);
        assert_eq!(read.level, 0.75, "the level survives an edit");
        assert_eq!(read.model.as_deref(), Some("birefnet-v2"));
        assert!(read.symmetrize, "the symmetry flag survives an edit");
        assert!(matches!(
            store.set_trace_points(99, &edited),
            Err(StoreError::NotFound(99))
        ));
    }

    #[test]
    fn a_trace_session_stores_and_reads_its_mask() {
        let mut store = Store::open_in_memory().unwrap();
        let trace = store.create_trace(&[1u8, 2, 3], 64, 64).unwrap();
        assert!(trace.mask_png.is_none());
        assert!(store.get_trace(trace.id).unwrap().mask_png.is_none());
        let png = vec![0x89u8, b'P', b'N', b'G', 1, 2, 3];
        store.set_trace_mask(trace.id, &png).unwrap();
        assert_eq!(store.get_trace(trace.id).unwrap().mask_png, Some(png));
        assert!(matches!(
            store.set_trace_mask(99, &[0u8]),
            Err(StoreError::NotFound(99))
        ));
    }

    fn draft(placements: Vec<StoredPlacement>) -> BinDraft {
        BinDraft {
            name: "board".into(),
            grid_x: 3.0,
            grid_y: 4.0,
            height_units: 4.0,
            magnets: true,
            stacking_lip: true,
            cutout_depth: 20.0,
            clearance: 1.0,
            cutout_chamfer: 0.0,
            padding: 0.0,
            margin_mm: 5.0,
            fixed_size: false,
            collide: true,
            placements,
            channels: Vec::new(),
            labels: Vec::new(),
        }
    }

    fn place(tool_id: i64, x: f64, y: f64, rot: f64) -> StoredPlacement {
        StoredPlacement {
            tool_id,
            x_mm: x,
            y_mm: y,
            rotation_deg: rot,
            scale: None,
            group: None,
        }
    }

    #[test]
    fn a_bin_round_trips_with_its_placements_in_order() {
        let mut store = Store::open_in_memory().unwrap();
        let a = store.create_tool("a", None, &[], &[]).unwrap().id;
        let b = store.create_tool("b", None, &[], &[]).unwrap().id;
        let made = store
            .create_bin(&draft(vec![
                place(a, 63.0, 84.0, 0.0),
                place(b, 108.0, 84.0, 90.0),
            ]))
            .unwrap();
        assert!(made.id > 0);
        let got = store.get_bin(made.id).unwrap();
        assert_eq!(got.grid_x, 3.0);
        assert_eq!(got.grid_y, 4.0);
        assert_eq!(
            got.placements,
            vec![place(a, 63.0, 84.0, 0.0), place(b, 108.0, 84.0, 90.0)]
        );

        // replace: options and placements swap, order kept
        let mut next = draft(vec![place(b, 50.0, 60.0, 180.0)]);
        next.grid_x = 2.0;
        let replaced = store.replace_bin(made.id, &next).unwrap();
        assert_eq!(replaced.id, made.id);
        assert_eq!(replaced.grid_x, 2.0);
        assert_eq!(replaced.placements, vec![place(b, 50.0, 60.0, 180.0)]);

        // list with and without a tool filter
        assert_eq!(store.list_bins(None).unwrap().len(), 1);
        assert_eq!(store.list_bins(Some(b)).unwrap().len(), 1);
        assert_eq!(
            store.list_bins(Some(a)).unwrap().len(),
            0,
            "a left the board"
        );

        // delete, and a missing id is NotFound
        assert!(store.delete_bin(made.id).unwrap());
        assert!(matches!(
            store.get_bin(made.id),
            Err(StoreError::NotFound(_))
        ));
        assert!(matches!(
            store.replace_bin(made.id, &draft(vec![place(a, 1.0, 1.0, 0.0)])),
            Err(StoreError::NotFound(_))
        ));
    }

    #[test]
    fn a_deleted_tool_stays_for_the_bins_that_hold_it() {
        let mut store = Store::open_in_memory().unwrap();
        let a = store.create_tool("a", None, &[], &[]).unwrap().id;
        let b = store.create_tool("b", None, &[], &[]).unwrap().id;
        let two = store
            .create_bin(&draft(vec![
                place(a, 63.0, 84.0, 0.0),
                place(b, 108.0, 84.0, 0.0),
            ]))
            .unwrap();
        let one = store
            .create_bin(&draft(vec![place(a, 63.0, 84.0, 0.0)]))
            .unwrap();
        assert!(store.delete_tool(a).unwrap());
        // both bins keep it, though it has left the library
        assert_eq!(store.get_bin(two.id).unwrap().placements.len(), 2);
        assert_eq!(store.get_bin(one.id).unwrap().placements.len(), 1);
        assert_eq!(store.list_tools().unwrap().len(), 1);
        assert!(store.get_tool(a).unwrap().purged);
        // once no bin holds it, the next purge removes it
        store.delete_bin(two.id).unwrap();
        store.delete_bin(one.id).unwrap();
        assert_eq!(store.empty_trash().unwrap(), 0);
        assert!(matches!(store.get_tool(a), Err(StoreError::NotFound(_))));
        assert!(store.get_tool(b).is_ok());
    }

    #[test]
    fn a_stored_bin_keeps_its_outer_margin() {
        let mut store = Store::open_in_memory().unwrap();
        let a = store.create_tool("a", None, &[], &[]).unwrap().id;
        let wide = store
            .create_bin(&BinDraft {
                margin_mm: 8.0,
                ..draft(vec![place(a, 63.0, 84.0, 0.0)])
            })
            .unwrap();
        assert_eq!(wide.margin_mm, 8.0);
        assert_eq!(store.get_bin(wide.id).unwrap().margin_mm, 8.0);
        let replaced = store
            .replace_bin(
                wide.id,
                &BinDraft {
                    margin_mm: 3.0,
                    ..draft(vec![place(a, 63.0, 84.0, 0.0)])
                },
            )
            .unwrap();
        assert_eq!(replaced.margin_mm, 3.0);
        assert_eq!(store.list_bins(None).unwrap()[0].margin_mm, 3.0);
        // a row written before the column reads the default 5
        store
            .conn
            .execute("UPDATE bins SET margin_mm = 5 WHERE id = ?1", [wide.id])
            .unwrap();
        assert_eq!(store.get_bin(wide.id).unwrap().margin_mm, 5.0);
    }

    /// Number of statements SQLite prepared on this test's connection; `trace_v2` reports
    /// each `Stmt` event. A module-level cell because the trace callback is a plain `fn`.
    static STMT_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    fn count_stmt(_ev: rusqlite::trace::TraceEvent<'_>) {
        STMT_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    #[test]
    fn list_tools_prepares_two_statements_not_one_per_tool() {
        let mut store = Store::open_in_memory().unwrap();
        let outline: Vec<Point> = (0..40)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / 40.0;
                Point {
                    x: 20.0 * a.cos(),
                    y: 70.0 * a.sin(),
                }
            })
            .collect();
        let mut ids = Vec::new();
        for i in 0..20 {
            ids.push(
                store
                    .create_tool(&format!("tool {i}"), Some(20.0), &outline, &[])
                    .unwrap()
                    .id,
            );
        }
        for &id in &ids {
            store
                .replace_stations(
                    id,
                    &[
                        Station {
                            u: 0.0,
                            thickness_mm: 33.0,
                        },
                        Station {
                            u: 50.0,
                            thickness_mm: 13.0,
                        },
                    ],
                )
                .unwrap();
        }
        store.trash_tool(ids[2]).unwrap();

        // count what list_tools prepares on this connection
        STMT_COUNT.store(0, std::sync::atomic::Ordering::Relaxed);
        store.conn.trace_v2(
            rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT,
            Some(count_stmt),
        );
        let listed = store.list_tools().unwrap();
        store
            .conn
            .trace_v2(rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT, None);
        let n = STMT_COUNT.load(std::sync::atomic::Ordering::Relaxed);
        println!(
            "list_tools prepared {n} statements for {} tools",
            listed.len()
        );
        assert!(
            n <= 4,
            "list_tools prepared {n} statements for {} tools (expected <= 4: tools, stations, and the where-clause variants)",
            listed.len()
        );

        // and the output is unchanged: equal to get_tool, stations attached, order by id
        assert_eq!(listed.len(), 19);
        for t in &listed {
            assert_eq!(
                *t,
                store.get_tool(t.id).unwrap(),
                "get_tool differs for {}",
                t.id
            );
        }
        let two = listed.iter().find(|t| t.id == ids[1]).unwrap();
        assert_eq!(two.stations.len(), 2);
        assert!(listed.windows(2).all(|w| w[0].id < w[1].id));

        // the trashed path is the same shape
        STMT_COUNT.store(0, std::sync::atomic::Ordering::Relaxed);
        store.conn.trace_v2(
            rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT,
            Some(count_stmt),
        );
        let trashed = store.list_trashed().unwrap();
        store
            .conn
            .trace_v2(rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT, None);
        let tn = STMT_COUNT.load(std::sync::atomic::Ordering::Relaxed);
        println!(
            "list_trashed prepared {tn} statements for {} tools",
            trashed.len()
        );
        assert!(tn <= 4, "list_trashed prepared {tn} statements");
        assert_eq!(trashed.len(), 1);
        assert_eq!(trashed[0], store.get_tool(ids[2]).unwrap());
    }

    #[test]
    fn a_trace_stores_its_alignment_angle_and_a_hand_edit_keeps_it() {
        let mut store = Store::open_in_memory().unwrap();
        let photo = vec![0u8; 4];
        let trace = store.create_trace(&photo, 2, 2).unwrap();
        assert_eq!(trace.aligned_deg, None, "no angle before a trace");
        let ring = vec![
            Point { x: -10.0, y: -2.0 },
            Point { x: 10.0, y: -2.0 },
            Point { x: 10.0, y: 2.0 },
            Point { x: -10.0, y: 2.0 },
        ];
        store
            .set_trace_outline(trace.id, &ring, 0.5, "birefnet-v2", false, Some(-7.25))
            .unwrap();
        assert_eq!(store.get_trace(trace.id).unwrap().aligned_deg, Some(-7.25));
        // a hand edit replaces the points only: the stored angle is unchanged
        let edited = vec![
            Point { x: -9.0, y: -2.0 },
            Point { x: 9.0, y: -2.0 },
            Point { x: 9.0, y: 2.0 },
        ];
        store.set_trace_points(trace.id, &edited).unwrap();
        let after = store.get_trace(trace.id).unwrap();
        assert_eq!(after.outline, edited);
        assert_eq!(
            after.aligned_deg,
            Some(-7.25),
            "the angle survives a hand edit"
        );
    }
}
