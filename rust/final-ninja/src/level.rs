//! Level-data loading from Game.as::decodeXML and engine/Levels.as.

use crate::geometry::Point;

#[derive(Debug, Clone)]
pub struct Sign {
    pub text: String,
    pub number: i32,
    pub layer: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone)]
pub struct Level {
    pub width: usize,
    pub height: usize,
    pub start_x: i32,
    pub start_y: i32,
    pub layers: Vec<Vec<Option<i32>>>,
    pub signs: Vec<Sign>,
    pub message: String,
}

impl Level {
    pub fn from_xml(xml: &str) -> Result<Self, String> {
        let document = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
        let root = document.root_element();
        let header = root
            .children()
            .find(|n| n.has_tag_name("level"))
            .ok_or("Missing level header")?;
        let number = |name| {
            header
                .attribute(name)
                .and_then(parse_int)
                .ok_or_else(|| format!("Missing or invalid level attribute: {name}"))
        };
        let width = usize::try_from(number("width")?).map_err(|e| e.to_string())?;
        let height = usize::try_from(number("height")?).map_err(|e| e.to_string())?;
        if width == 0 || height == 0 {
            return Err("Level dimensions must be nonzero".into());
        }
        let cells = width
            .checked_mul(height)
            .ok_or("Level dimensions overflow")?;
        let layers = root
            .children()
            .filter(|n| n.has_tag_name("tiles"))
            .map(|node| {
                let mut values: Vec<_> = node
                    .attribute("values")
                    .unwrap_or("")
                    .split(',')
                    .take(cells)
                    .map(parse_int)
                    .collect();
                values.resize(cells, None);
                values
            })
            .collect();
        let signs = root
            .children()
            .filter(|n| n.has_tag_name("sign"))
            .map(|node| {
                let attr = |name| node.attribute(name).and_then(parse_int).unwrap_or(0);
                Sign {
                    text: node.attribute("text").unwrap_or("").to_owned(),
                    number: attr("n"),
                    layer: attr("layer"),
                    width: attr("width"),
                    height: attr("height"),
                }
            })
            .collect();
        Ok(Self {
            width,
            height,
            start_x: number("start_x")?,
            start_y: number("start_y")?,
            layers,
            signs,
            message: root
                .children()
                .find(|n| n.has_tag_name("msg"))
                .and_then(|n| n.attribute("text"))
                .unwrap_or("")
                .to_owned(),
        })
    }

    pub fn player_start(&self) -> Point {
        Point {
            x: 32.0 + f64::from(self.start_x) * 64.0,
            y: -21.0 + f64::from(self.start_y + 1) * 64.0,
        }
    }
}

fn parse_int(value: &str) -> Option<i32> {
    let text = value.trim_start();
    let length = text
        .char_indices()
        .take_while(|(i, c)| c.is_ascii_digit() || (*i == 0 && (*c == '-' || *c == '+')))
        .map(|(i, c)| i + c.len_utf8())
        .last()?;
    // Original maps contain numeric prefixes followed by the word "undefined".
    text[..length].parse().ok()
}
