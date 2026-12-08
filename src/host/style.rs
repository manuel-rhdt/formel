//! The computed CSS values mlayout needs from the host for every node.

use super::font::{FontFeatures, MathConstant, MathFont};
use super::geometry::Edges;
pub use crate::mathmlparser::Form;

/// The CSS `math-style` property.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MathStyle {
    /// Display style (`math-style: normal`): large operators, tall fractions.
    #[default]
    Normal,
    /// Inline style (`math-style: compact`): flatter layout to fit into a line of text.
    Compact,
}

/// The CSS `math-shift` property.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MathShift {
    #[default]
    Normal,
    /// "Cramped" style: superscripts are raised less (denominators, subscripts, radicands).
    Compact,
}

/// The CSS `direction` property.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    #[default]
    Ltr,
    /// Reserved; right-to-left math layout is not implemented yet.
    Rtl,
}

/// Computed CSS `line-height` (inherited). Layout uses it only for the strut of table cells.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum LineHeight {
    /// `normal`: `1.2em`. Not taken from the font, since some math fonts declare line heights of
    /// several em to fit their largest glyphs.
    #[default]
    Normal,
    /// A multiple of the font size, which descendants inherit as a multiple.
    Number(f32),
    /// An absolute length in px, which is what lengths and percentages compute to.
    Length(f32),
}

impl LineHeight {
    /// The used line height in px.
    pub fn to_px(self, font_size: f32) -> f32 {
        match self {
            LineHeight::Normal => 1.2 * font_size,
            LineHeight::Number(factor) => factor * font_size,
            LineHeight::Length(length) => length,
        }
    }
}

/// Computed style of a node, using CSS terminology.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MathComputedStyle {
    /// Computed `font-size` in px. It already includes any `font-size: math` scaling
    /// (see [`script_scale_factor`]).
    pub font_size: f32,
    /// Computed `line-height` (inherited). It sets the minimum height of table cells: TeX's
    /// strut, `0.7` of it above the baseline and `0.3` below.
    pub line_height: LineHeight,
    /// Computed `math-depth`. Used to select script glyph variants (OpenType `ssty`). It
    /// does not scale the font size above.
    pub math_depth: i32,
    /// `font-feature-settings` (inherited).
    pub font_features: FontFeatures,
    /// Display or inline style (`MathStyle::Normal` vs `MathStyle::Compact`)
    pub math_style: MathStyle,
    /// Affects the positioning of superscripts and subscripts.
    pub math_shift: MathShift,
    /// Writing direction
    pub direction: Direction,
    /// Used padding in px.
    pub padding: Edges<f32>,
    /// Used border widths in px (0 for `border-style: none`).
    pub border: Edges<f32>,
    /// Used margins in px. `auto` must be resolved to 0.
    pub margin: Edges<f32>,
}

impl Default for MathComputedStyle {
    fn default() -> Self {
        MathComputedStyle {
            font_size: 16.0,
            line_height: LineHeight::Normal,
            math_depth: 0,
            font_features: FontFeatures::default(),
            math_style: MathStyle::Normal,
            math_shift: MathShift::Normal,
            direction: Direction::Ltr,
            padding: Edges::default(),
            border: Edges::default(),
            margin: Edges::default(),
        }
    }
}

/// Operator properties that override the MathML operator dictionary.
///
/// In MathML these are attributes of `<mo>`. A host may also take them from CSS (e.g. a
/// custom `stretchy` property). `None` means "use the operator dictionary".
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct OperatorOverrides {
    pub form: Option<Form>,
    pub stretchy: Option<bool>,
    pub symmetric: Option<bool>,
    pub largeop: Option<bool>,
    pub movablelimits: Option<bool>,
    /// in px
    pub lspace: Option<f32>,
    /// in px
    pub rspace: Option<f32>,
    /// in px
    pub minsize: Option<f32>,
    /// in px
    pub maxsize: Option<f32>,
    /// `minsize` as a percentage, as a fraction (1.2 for `120%`). MathML Core resolves it against
    /// the height of the unstretched glyph, which only the layout knows. Ignored if `minsize` is
    /// set.
    pub minsize_fraction: Option<f32>,
    /// `maxsize` as a percentage, as a fraction; see `minsize_fraction`.
    pub maxsize_fraction: Option<f32>,
}

/// The `scriptlevel` and `math-depth` values accepted are those from `-MAX_MATH_DEPTH` to
/// `MAX_MATH_DEPTH`; others are ignored. The script scale is 0.71 per level, so no formula
/// has use for more than about 15. Without a bound, the depth overflows and the scale
/// reaches 0 or infinity.
pub const MAX_MATH_DEPTH: i32 = 100;

/// The factor by which `font-size: math` scales the font size when `math-depth` changes from
/// `parent_depth` to `depth` (CSS Fonts 4 / MathML Core).
///
/// It uses the font's `ScriptPercentScaleDown` and `ScriptScriptPercentScaleDown` constants
/// (0.71 and 0.5041 if the font doesn't set them). Every step beyond script-script level scales
/// by a further 0.71.
pub fn script_scale_factor<F: MathFont + ?Sized>(font: &F, parent_depth: i32, depth: i32) -> f32 {
    let percent = |c, default: f32| {
        let value = font.constant(c);
        if value > 0 {
            value as f32 / 100.0
        } else {
            default
        }
    };
    let a = percent(MathConstant::ScriptPercentScaleDown, 0.71);
    let b = percent(MathConstant::ScriptScriptPercentScaleDown, 0.5041);

    // Scale of depth `level` relative to depth 0.
    let scale_at = |level: i32| -> f32 {
        match level {
            l if l <= 0 => 0.71f32.powi(l),
            1 => a,
            l => b * 0.71f32.powi(l - 2),
        }
    };
    let in_range = |depth: i32| depth.clamp(-MAX_MATH_DEPTH, MAX_MATH_DEPTH);
    scale_at(in_range(depth)) / scale_at(in_range(parent_depth))
}
