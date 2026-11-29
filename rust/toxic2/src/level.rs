//! Embedded level-data decoding from com/nitrome/toxic/Game.as.

use crate::path::Path;

#[derive(Debug, Clone)]
pub struct InfoText {
    pub row: i32,
    pub col: i32,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Level {
    pub cols: usize,
    pub rows: usize,
    pub ground: Vec<i32>,
    pub solid: Vec<i32>,
    pub objects: Vec<i32>,
    pub background: Vec<i32>,
    pub lasers: Vec<Path>,
    pub holograms: Vec<Path>,
    pub texts: Vec<InfoText>,
}

impl Level {
    pub fn from_xml(xml: &str) -> Result<Self, String> {
        let document = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
        let root = document.root_element();
        if !root.has_tag_name("toxic") {
            return Err("Missing toxic level root".into());
        }
        let dimension = |name| -> Result<usize, String> {
            root.attribute(name)
                .ok_or_else(|| format!("Missing {name}"))?
                .parse()
                .map_err(|e| format!("Invalid {name}: {e}"))
        };
        let cols = dimension("cols")?;
        let rows = dimension("rows")?;
        let cells = cols
            .checked_mul(rows)
            .filter(|n| *n > 0)
            .ok_or("Invalid level dimensions")?;
        let grid = |name| -> Result<Vec<i32>, String> {
            let node = root
                .children()
                .find(|n| n.has_tag_name(name))
                .ok_or_else(|| format!("Missing tile layer {name}"))?;
            let values: Vec<i32> = node
                .text()
                .unwrap_or("")
                .split(',')
                .map(|v| {
                    v.trim()
                        .parse()
                        .map_err(|e| format!("Invalid tile {v}: {e}"))
                })
                .collect::<Result<_, _>>()?;
            if values.len() != cells {
                return Err(format!(
                    "{name}: expected {cells} tiles, found {}",
                    values.len()
                ));
            }
            Ok(values)
        };
        let paths = |name| -> Result<Vec<Path>, String> {
            root.children()
                .find(|n| n.has_tag_name(name))
                .into_iter()
                .flat_map(|node| node.children().filter(|n| n.is_element()))
                .map(|node| parse_path(node.text().unwrap_or("")))
                .collect()
        };
        let texts = root
            .children()
            .find(|n| n.has_tag_name("texts"))
            .into_iter()
            .flat_map(|node| node.children().filter(|n| n.has_tag_name("text")))
            .map(|node| {
                let attr = |name| -> Result<i32, String> {
                    node.attribute(name)
                        .ok_or_else(|| format!("Missing text {name}"))?
                        .parse()
                        .map_err(|e| format!("Invalid text {name}: {e}"))
                };
                Ok(InfoText {
                    row: attr("row")?,
                    col: attr("col")?,
                    text: node.attribute("str").unwrap_or("").to_owned(),
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(Self {
            cols,
            rows,
            ground: grid("ground")?,
            solid: grid("solid")?,
            objects: grid("object")?,
            background: grid("bg")?,
            lasers: paths("lasers")?,
            holograms: paths("holograms")?,
            texts,
        })
    }
}

fn parse_path(text: &str) -> Result<Path, String> {
    let mut points = text.split(':').map(|pair| -> Result<(i32, i32), String> {
        let (row, col) = pair
            .split_once(',')
            .ok_or_else(|| format!("Invalid path point {pair}"))?;
        Ok((
            row.trim().parse::<i32>().map_err(|e| e.to_string())?,
            col.trim().parse::<i32>().map_err(|e| e.to_string())?,
        ))
    });
    let (row, col) = points.next().ok_or("Empty path")??;
    let mut path = Path::new(row, col);
    for point in points {
        let (row, col) = point?;
        path.add_point(row, col);
    }
    Ok(path)
}
