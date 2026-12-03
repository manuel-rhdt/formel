use cssparser::{
    AtRuleParser, CowRcStr, DeclarationParser, ParseError, Parser, ParserState,
    QualifiedRuleParser, RuleBodyItemParser, RuleBodyParser, parse_important,
};
use cssparser_color::Color;

use crate::standalone::{MathDocument, NodeId};

#[derive(Default)]
pub(super) struct Paint {
    pub color: Option<Color>,
    pub background: Option<Color>,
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
        };

        if let Some(inline) = document.attribute(node, "style") {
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
