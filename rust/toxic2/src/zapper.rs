use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct Zapper {
    pub angle: i16,
    pub direction: i16,
    pub state: u8,
    pub zap_count: u8,
    pub wait_count: u8,
    pub beam: Option<[f64; 2]>,
    pub visible: bool,
}

impl Default for Zapper {
    fn default() -> Self {
        Self {
            angle: 0,
            direction: 2,
            state: 0,
            zap_count: 0,
            wait_count: 0,
            beam: None,
            visible: true,
        }
    }
}

impl Zapper {
    pub fn step(
        &mut self,
        visible: bool,
        origin: [f64; 2],
        size: [f64; 2],
        mut bomb_at: impl FnMut(f64, f64) -> Option<usize>,
    ) -> Option<usize> {
        self.visible = visible;
        if !visible {
            return None;
        }
        match self.state {
            0 => {
                self.angle += self.direction;
                if self.angle == 80 {
                    self.direction = -2;
                } else if self.angle == -80 {
                    self.direction = 2;
                }
                static TRIG: OnceLock<Vec<[f64; 2]>> = OnceLock::new();
                let trig = TRIG.get_or_init(|| {
                    serde_json::from_str(include_str!("../../assets/toxic2/zapper-trig.json"))
                        .expect("Original zapper trigonometry")
                });
                let [cos, sin] = trig[(self.angle + 80) as usize];
                for distance in (0..=600).step_by(5) {
                    let offset = [f64::from(distance) * cos, f64::from(distance) * sin];
                    let x = (origin[0] + offset[0] + 0.5).floor();
                    let y = (origin[1] + offset[1] + 0.5).floor();
                    if x < 0.0 || x > size[0] || y < 0.0 || y > size[1] {
                        break;
                    }
                    if let Some(bomb) = bomb_at(x, y) {
                        self.beam = Some(offset);
                        self.zap_count = 0;
                        self.state = 1;
                        return Some(bomb);
                    }
                }
            }
            1 => {
                self.zap_count += 1;
                if self.zap_count >= 10 {
                    self.beam = None;
                    self.wait_count = 0;
                    self.state = 2;
                }
            }
            2 => {
                self.wait_count += 1;
                if self.wait_count >= 30 {
                    self.state = 0;
                }
            }
            _ => unreachable!(),
        }
        None
    }
}
