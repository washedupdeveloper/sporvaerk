//! The bin spec and the pocket description: plain data, serde-serialisable so the API and the
//! store can carry them. The cut vocabulary (`Cut`, `CutShape`) lives in `sporvaerk-core`,
//! once, for finger holes and bin-level channels alike.

use serde::{Deserialize, Serialize};
use sporvaerk_core::{Cut, Point};

/// The Gridfinity bin parameters this generator honours.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BinSpec {
    pub grid_x: f64,
    pub grid_y: f64,
    pub height_units: f64,
    #[serde(default = "default_true")]
    pub magnets: bool,
    #[serde(default = "default_magnet_diameter")]
    pub magnet_diameter: f64,
    #[serde(default = "default_magnet_depth")]
    pub magnet_depth: f64,
    #[serde(default = "default_true")]
    pub stacking_lip: bool,
    #[serde(default = "default_wall")]
    pub wall_thickness: f64,
    /// The bin's outer margin, mm: the distance kept clear between the bin's edge and
    /// anything cut into it. The interior inset is the wall/lip rule or this, whichever is
    /// larger (0 keeps the wall/lip rule alone).
    #[serde(default)]
    pub margin_mm: f64,
    #[serde(default = "default_cutout_depth")]
    pub cutout_depth: f64,
    /// The top-edge chamfer width in millimetres (0 = no bevel), clamped per feature to
    /// `pocket_depth - 1` so a shallow cutout keeps a floor under its bevel.
    #[serde(default)]
    pub cutout_chamfer: f64,
    /// Bin-level finger channels: scoops that join several pockets, in the bin layout frame
    /// (millimetres from the bin's top-left). They belong to the bin, not to a tool, so they
    /// are cut whether or not the bin holds any tools, and are clipped to the bin interior.
    #[serde(default)]
    pub channels: Vec<Cut>,
    /// Text labels on the bin's top face, raised or engraved.
    #[serde(default)]
    pub labels: Vec<Label>,
}

/// A font face a label can be set in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LabelFamily {
    #[default]
    Sans,
    Serif,
}

/// Whether a label stands proud of the surface or is cut into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LabelMode {
    #[default]
    Raised,
    Engraved,
}

/// A text label on the bin's top face, anchored at its centre in the layout frame.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Label {
    pub text: String,
    #[serde(default)]
    pub x_mm: f64,
    #[serde(default)]
    pub y_mm: f64,
    #[serde(default)]
    pub rotation_deg: f64,
    #[serde(default = "default_label_size")]
    pub size_mm: f64,
    #[serde(default = "default_label_depth")]
    pub depth_mm: f64,
    #[serde(default)]
    pub family: LabelFamily,
    #[serde(default)]
    pub mode: LabelMode,
    /// The plane group, as on a cut; the solid ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u32>,
}

fn default_label_size() -> f64 {
    6.0
}
fn default_label_depth() -> f64 {
    0.6
}

fn default_true() -> bool {
    true
}
fn default_magnet_diameter() -> f64 {
    6.0
}
fn default_magnet_depth() -> f64 {
    2.4
}
fn default_wall() -> f64 {
    1.6
}
fn default_cutout_depth() -> f64 {
    20.0
}

impl Default for BinSpec {
    fn default() -> Self {
        Self {
            grid_x: 2.0,
            grid_y: 2.0,
            height_units: 4.0,
            magnets: true,
            magnet_diameter: 6.0,
            magnet_depth: 2.4,
            stacking_lip: true,
            wall_thickness: 1.6,
            margin_mm: 0.0,
            cutout_depth: 20.0,
            cutout_chamfer: 0.0,
            channels: Vec::new(),
            labels: Vec::new(),
        }
    }
}

/// One station of a depth profile: `f` is a fraction of the outline's extent along the axis,
/// `thickness_mm` the measured thickness there.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ProfileStation {
    pub f: f64,
    pub thickness_mm: f64,
}

/// The profile a placement carries into the generator: the axis already turned by the
/// placement rotation, stations as fractions.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DepthProfile {
    pub axis_deg: f64,
    pub t_max: f64,
    pub step_mm: f64,
    pub stations: Vec<ProfileStation>,
    /// The underside's rise in strips across the tool, as a part of its width.
    #[serde(default)]
    pub cross: Vec<f64>,
    /// Hand-tuned sections (rise in mm along the axis, and in parts of the width across it):
    /// when given they replace the stations' floor and `cross`.
    #[serde(default)]
    pub length: Vec<sporvaerk_core::Knot>,
    #[serde(default)]
    pub width: Vec<sporvaerk_core::Knot>,
    /// The radius the floor turns up into the walls with, mm; zero is a square corner.
    #[serde(default)]
    pub fillet: f64,
}

/// A pocket to cut: an outline (layout frame, mm from the bin's top-left), optional holes,
/// an optional depth override and an optional depth profile.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pocket {
    pub points: Vec<Point>,
    #[serde(default)]
    pub holes: Vec<Vec<Point>>,
    #[serde(default)]
    pub depth_override: Option<f64>,
    #[serde(default)]
    pub profile: Option<DepthProfile>,
    /// The finger holes that ride on this pocket's tool (same frame as the outline).
    #[serde(default)]
    pub finger_holes: Vec<Cut>,
}
