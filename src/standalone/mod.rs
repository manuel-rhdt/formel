//! Standalone MathML DOM structure for use without a host engine including a built-in simple styling engine.
//!
//! - [`MathDocument`] is a plain element tree (produced e.g. by
//! [`mathmlparser`](crate::mathmlparser)).
//! - [`MathDocument::style`] computes the styling features following CSS rules.
//!
//! # Building a document in code
//!
//! Nodes are added bottom-up: children first, so that their ids can be passed to the parent.
//! The last node added becomes the root. This builds and lays out `x² + 1 over 2`:
//!
//! ```
//! use formel::host::{MathElement, MathTree};
//! use formel::shaper::Shaper;
//! use formel::standalone::{MathDocument, StyleOptions, layout};
//!
//! let mut doc = MathDocument::new();
//!
//! // x²
//! let x = doc.add_token(MathElement::Mi, vec![], "x");
//! let two = doc.add_token(MathElement::Mn, vec![], "2");
//! let square = doc.add_element(MathElement::Msup, vec![], vec![x, two]);
//!
//! // x² + 1
//! let plus = doc.add_token(MathElement::Mo, vec![], "+");
//! let one = doc.add_token(MathElement::Mn, vec![], "1");
//! let numerator = doc.add_element(MathElement::Mrow, vec![], vec![square, plus, one]);
//!
//! // (x² + 1) / 2, in display style
//! let denominator = doc.add_token(MathElement::Mn, vec![], "2");
//! let fraction = doc.add_element(MathElement::Mfrac, vec![], vec![numerator, denominator]);
//! let display = vec![("display".to_owned(), "block".to_owned())];
//! let math = doc.add_element(MathElement::Math, display, vec![fraction]);
//! assert_eq!(doc.root(), Some(math));
//!
//! // Any OpenType font with a MATH table.
//! # let font_data = include_bytes!(concat!(
//! #     env!("CARGO_MANIFEST_DIR"),
//! #     "/tests/testfiles/latinmodern-math.otf"
//! # ));
//! let font = Shaper::from_slice(font_data, 0).expect("font has a MATH table");
//!
//! let result = layout(&doc, &font, StyleOptions::default());
//! let fraction_box = result.get(fraction).expect("every node is laid out");
//! assert!(fraction_box.size.width > 0.0);
//!
//! // The superscript is set smaller than the base.
//! assert!(result.style(two).font_size < result.style(x).font_size);
//! ```

mod css;
mod ua_style;

use std::borrow::Cow;

pub use self::css::parse_font_feature_settings;

use crate::host::{
    FontFeatures, LayoutCollector, MathComputedStyle, MathElement, MathFont, MathStyle, MathTree,
    NodeKind, layout_math,
};

/// ID of a node in a [`MathDocument`].
pub type NodeId = usize;

/// An element of a [`MathDocument`].
#[derive(Debug, Clone, PartialEq)]
pub struct DocNode {
    /// Which MathML element this node represents
    pub element: MathElement,
    pub attributes: Vec<(String, String)>,
    /// The text content of a token element.
    pub text: Option<String>,
    pub children: Vec<NodeId>,
}

/// A MathML element tree.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MathDocument {
    nodes: Vec<DocNode>,
    root: Option<NodeId>,
}

impl MathDocument {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an element with the given children. The last added node becomes the root unless
    /// [`set_root`](Self::set_root) is called.
    ///
    /// To add an element by its local name, use [`MathElement::from_local_name`].
    pub fn add_element(
        &mut self,
        element: MathElement,
        attributes: Vec<(String, String)>,
        children: Vec<NodeId>,
    ) -> NodeId {
        self.push(DocNode {
            element,
            attributes,
            text: None,
            children,
        })
    }

    /// Adds a token element ([`Mi`](MathElement::Mi), [`Mo`](MathElement::Mo), ...) with text
    /// content.
    pub fn add_token(
        &mut self,
        element: MathElement,
        attributes: Vec<(String, String)>,
        text: impl Into<String>,
    ) -> NodeId {
        self.push(DocNode {
            element,
            attributes,
            text: Some(text.into()),
            children: Vec::new(),
        })
    }

    fn push(&mut self, node: DocNode) -> NodeId {
        self.nodes.push(node);
        let id = self.nodes.len() - 1;
        self.root = Some(id);
        id
    }

    pub fn set_root(&mut self, root: NodeId) {
        self.root = Some(root);
    }

    pub fn root(&self) -> Option<NodeId> {
        self.root
    }

    pub fn node(&self, id: NodeId) -> &DocNode {
        &self.nodes[id]
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn attribute(&self, id: NodeId, name: &str) -> Option<&str> {
        self.nodes[id]
            .attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// The parent of every node (`None` for nodes outside the tree and the root).
    pub fn parents(&self) -> Vec<Option<NodeId>> {
        let mut parents = vec![None; self.nodes.len()];
        for (id, node) in self.nodes.iter().enumerate() {
            for &child in &node.children {
                parents[child] = Some(id);
            }
        }
        parents
    }

    /// Computes the style of every node with the built-in user agent stylesheet, using `font`
    /// for all text.
    pub fn style<F: MathFont + Clone>(
        &self,
        font: F,
        options: StyleOptions,
    ) -> StyledDocument<'_, F> {
        let (styles, texts) = ua_style::resolve(self, &font, options);
        StyledDocument {
            document: self,
            font,
            styles,
            texts,
        }
    }
}

/// Settings for the root of a [`MathDocument`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StyleOptions {
    /// `font-size` of the root in px.
    pub font_size: f32,
    /// `math-style` of the root. Note this will be overriden by a `display` attribute on `<math>`.
    pub math_style: MathStyle,
    /// `font-feature-settings` of the root.
    pub font_features: FontFeatures,
}

impl Default for StyleOptions {
    fn default() -> Self {
        StyleOptions {
            font_size: 16.0,
            math_style: MathStyle::Normal,
            font_features: FontFeatures::default(),
        }
    }
}

/// A [`MathDocument`] with computed styles. This tree can be passed to layout.
pub struct StyledDocument<'d, F> {
    document: &'d MathDocument,
    font: F,
    styles: Vec<MathComputedStyle>,
    texts: Vec<Option<String>>,
}

impl<'d, F> StyledDocument<'d, F> {
    pub fn document(&self) -> &'d MathDocument {
        self.document
    }
}

impl<'d, F: MathFont + Clone> MathTree for StyledDocument<'d, F> {
    type NodeId = NodeId;
    type Font = F;

    fn kind(&self, node: NodeId) -> NodeKind {
        NodeKind::Math(self.document.nodes[node].element)
    }

    fn children(&self, node: NodeId) -> impl Iterator<Item = NodeId> {
        self.document.nodes[node].children.iter().copied()
    }

    fn child_count(&self, node: NodeId) -> usize {
        self.document.nodes[node].children.len()
    }

    fn style(&self, node: NodeId) -> MathComputedStyle {
        self.styles[node]
    }

    fn table_row_strut(&self, table: NodeId) -> Option<(f32, f32)> {
        // A standard 10 pt LaTeX array has a 12 pt strut, split 70/30 at the baseline.
        let em = self.styles[table].font_size;
        Some((0.84 * em, 0.36 * em))
    }

    fn font(&self, _node: NodeId) -> F {
        self.font.clone()
    }

    fn text(&self, node: NodeId) -> Option<Cow<'_, str>> {
        self.texts[node].as_deref().map(Cow::Borrowed)
    }

    fn attribute(&self, node: NodeId, name: &str) -> Option<Cow<'_, str>> {
        if let Some(value) = self.document.attribute(node, name) {
            return Some(Cow::Borrowed(value));
        }
        // `style="text-align: ..."` on a cell stands in for a missing `columnalign`.
        if name == "columnalign" && self.document.node(node).element == MathElement::Mtd {
            let inline = self.document.attribute(node, "style")?;
            let align = css::inline_style_property(inline, "text-align")?;
            return match align {
                "left" | "start" => Some(Cow::Borrowed("left")),
                "right" | "end" => Some(Cow::Borrowed("right")),
                "center" => Some(Cow::Borrowed("center")),
                _ => None,
            };
        }
        None
    }
}

/// Styles and lays out `document` (from its root) with a single font.
///
/// # Panics
/// If the document is empty.
pub fn layout<F: MathFont + Clone>(
    document: &MathDocument,
    font: F,
    options: StyleOptions,
) -> LayoutCollector<StyledDocument<'_, F>> {
    let root = document.root().expect("the document has a root");
    let mut collector = LayoutCollector::new(document.style(font, options));
    layout_math(&mut collector, root);
    collector
}

/// The markup of the document, for the user agent stylesheet's helpers
/// ([`script_is_accent`](crate::host::script_is_accent)).
impl crate::host::MathStructure for MathDocument {
    type NodeId = NodeId;

    fn element(&self, node: NodeId) -> Option<MathElement> {
        Some(self.node(node).element)
    }

    fn children(&self, node: NodeId) -> impl Iterator<Item = NodeId> {
        self.node(node).children.iter().copied()
    }

    fn attribute(&self, node: NodeId, name: &str) -> Option<Cow<'_, str>> {
        MathDocument::attribute(self, node, name).map(Cow::Borrowed)
    }

    fn text(&self, node: NodeId) -> Option<Cow<'_, str>> {
        self.node(node).text.as_deref().map(Cow::Borrowed)
    }
}
