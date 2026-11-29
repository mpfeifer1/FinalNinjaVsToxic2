//! Native translation of com/nitrome/toxic/Path.as.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TilePoint {
    pub row: i32,
    pub col: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    pub points: Vec<TilePoint>,
    pub names: Vec<Option<String>>,
}

impl Path {
    pub fn new(row: i32, col: i32) -> Self {
        Self {
            points: vec![TilePoint { row, col }],
            names: vec![Some(String::new())],
        }
    }

    pub fn add_point(&mut self, row: i32, col: i32) {
        self.points.push(TilePoint { row, col });
    }

    pub fn add_holo_tile(&mut self, name: String, row: i32, col: i32) {
        let index = self
            .points
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, point)| point.row == row && point.col == col)
            .map(|(index, _)| index)
            .unwrap_or(self.points.len());
        self.names.resize(self.names.len().max(index + 1), None);
        self.names[index] = Some(name);
    }
}
