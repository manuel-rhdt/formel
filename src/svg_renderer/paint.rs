use cssparser::{
    AtRuleParser, CowRcStr, DeclarationParser, ParseError, Parser, ParserState,
    QualifiedRuleParser, RuleBodyItemParser, RuleBodyParser, parse_important,
};
use cssparser_color::Color;

use crate::standalone::{MathDocument, NodeId, border_line_style, border_property, split_value};

/// How a border side is drawn. `double`, `groove` and the other 3D styles are drawn solid.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum LineStyle {
    #[default]
    None,
    Solid,
    Dashed,
    Dotted,
}

/// The colour and style of one border side; `color: None` is `currentcolor`.
#[derive(Clone, Default)]
pub(super) struct BorderPaint {
    pub color: Option<Color>,
    pub style: LineStyle,
}

fn line_style(token: &str) -> Option<LineStyle> {
    border_line_style(token).map(|visible| match token.to_ascii_lowercase().as_str() {
        _ if !visible => LineStyle::None,
        "dashed" => LineStyle::Dashed,
        "dotted" => LineStyle::Dotted,
        _ => LineStyle::Solid,
    })
}

/// The colour of a border side; a plain `currentcolor` is `None`.
fn border_color(token: &str) -> Option<Option<Color>> {
    let color = Parser::new(token).parse_entirely(Color::parse).ok()?;
    Some(match color {
        Color::CurrentColor => None,
        color => Some(color),
    })
}

/// Colours and styles of the four border sides (top, right, bottom, left) from the physical
/// `border*` properties of an inline style; later declarations win.
fn border_paint(inline: &str) -> [BorderPaint; 4] {
    let mut sides: [BorderPaint; 4] = Default::default();
    for (name, value) in inline
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
    {
        let Some((targets, part)) = border_property(&name.trim().to_ascii_lowercase()) else {
            continue;
        };
        let tokens = split_value(value.trim());
        match part {
            "" => {
                // `<width> || <style> || <color>`: unset parts return to their initial values
                let mut style = Some(LineStyle::None);
                let mut color = Some(None);
                let mut valid = !tokens.is_empty();
                for token in &tokens {
                    if let Some(s) = line_style(token) {
                        style = Some(s);
                    } else if let Some(c) = border_color(token) {
                        color = Some(c);
                    } else if !token
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_digit() || c == '.')
                        && !matches!(
                            token.to_ascii_lowercase().as_str(),
                            "thin" | "medium" | "thick"
                        )
                    {
                        valid = false;
                    }
                }
                if let (true, Some(style), Some(color)) = (valid, style, color) {
                    for &i in targets {
                        sides[i] = BorderPaint {
                            color: color.clone(),
                            style,
                        };
                    }
                }
            }
            "style" => {
                let values: Option<Vec<_>> = tokens.iter().map(|t| line_style(t)).collect();
                set_sides(&mut sides, targets, values, |side, v| side.style = v);
            }
            "color" => {
                let values: Option<Vec<_>> = tokens.iter().map(|t| border_color(t)).collect();
                set_sides(&mut sides, targets, values, |side, v| side.color = v);
            }
            _ => {}
        }
    }
    sides
}

/// Applies the one to four values of a `border-style` or `border-color` to the sides.
fn set_sides<T: Clone>(
    sides: &mut [BorderPaint; 4],
    targets: &[usize],
    values: Option<Vec<T>>,
    set: impl Fn(&mut BorderPaint, T),
) {
    let Some(values) = values else { return };
    let per_side = match (targets.len(), values.as_slice()) {
        (1, [v]) => vec![v.clone()],
        (4, [a]) => vec![a.clone(); 4],
        (4, [a, b]) => vec![a.clone(), b.clone(), a.clone(), b.clone()],
        (4, [a, b, c]) => vec![a.clone(), b.clone(), c.clone(), b.clone()],
        (4, [a, b, c, d]) => vec![a.clone(), b.clone(), c.clone(), d.clone()],
        _ => return,
    };
    for (&i, v) in targets.iter().zip(per_side) {
        set(&mut sides[i], v);
    }
}

#[derive(Default)]
pub(super) struct Paint {
    pub color: Option<Color>,
    pub background: Option<Color>,
    /// Top, right, bottom and left border.
    pub borders: [BorderPaint; 4],
}

impl Paint {
    pub fn for_node(document: &MathDocument, node: NodeId) -> Self {
        let hint = |name| {
            Parser::new(document.attribute(node, name)?)
                .parse_entirely(Color::parse)
                .ok()
        };
        let mut paint = Self {
            color: hint("mathcolor"),
            background: hint("mathbackground"),
            borders: Default::default(),
        };

        if let Some(inline) = document.attribute(node, "style") {
            paint.borders = border_paint(inline);
            let mut input = Parser::new(inline);
            let mut important_color = false;
            let mut important_background = false;
            for (property, color, important) in
                RuleBodyParser::new(&mut input, &mut PaintDeclarations).flatten()
            {
                let (value, was_important) = match property {
                    Property::Color => (&mut paint.color, &mut important_color),
                    Property::Background => (&mut paint.background, &mut important_background),
                };
                if important || !*was_important {
                    *value = Some(color);
                    *was_important = important;
                }
            }
        }

        paint
    }
}

enum Property {
    Color,
    Background,
}

type Declaration = (Property, Color, bool);

struct PaintDeclarations;

impl<'i> DeclarationParser<'i> for PaintDeclarations {
    type Declaration = Declaration;
    type Error = ();

    fn parse_value(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        _: &ParserState,
    ) -> Result<Declaration, ParseError<()>> {
        let property = cssparser::match_ignore_ascii_case! { &name,
            "color" => Property::Color,
            "background-color" | "background" => Property::Background,
            _ => return Err(ParseError::unexpected_token()),
        };
        let color = Color::parse(input)?;
        let important = input.try_parse(parse_important).is_ok();
        Ok((property, color, important))
    }
}

impl<'i> AtRuleParser<'i> for PaintDeclarations {
    type Prelude = ();
    type AtRule = Declaration;
    type Error = ();
}

impl<'i> QualifiedRuleParser<'i> for PaintDeclarations {
    type Prelude = ();
    type QualifiedRule = Declaration;
    type Error = ();
}

impl<'i> RuleBodyItemParser<'i, Declaration, ()> for PaintDeclarations {
    fn parse_declarations(&self) -> bool {
        true
    }

    fn parse_qualified(&self) -> bool {
        false
    }
}
