use std::sync::OnceLock;

pub fn endpoint(
    origin: [f64; 2],
    degrees: i32,
    size: [f64; 2],
    mut collision: impl FnMut(f64, f64) -> bool,
) -> [f64; 2] {
    static TRIG: OnceLock<Vec<[f64; 2]>> = OnceLock::new();
    let trig = TRIG.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/toxic2/laser-trig.json"))
            .expect("Original laser trigonometry")
    });
    let [cos, sin] = trig[(degrees - 90).rem_euclid(360) as usize];
    let blocked = |distance: i32, collision: &mut dyn FnMut(f64, f64) -> bool| {
        let x = (origin[0] + f64::from(distance) * cos + 0.5).floor();
        let y = (origin[1] + f64::from(distance) * sin + 0.5).floor();
        x < 0.0 || x > size[0] || y < 0.0 || y > size[1] || collision(x, y)
    };
    let mut coarse = 1;
    while coarse <= 600 && !blocked(coarse, &mut collision) {
        coarse += 20;
    }
    let mut distance = coarse - 10;
    while distance <= coarse + 10 && !blocked(distance, &mut collision) {
        distance += 1;
    }
    // The original loop draws its last sampled offset, not the incremented counter.
    distance = distance.min(coarse + 10);
    [
        origin[0] + f64::from(distance) * cos,
        origin[1] + f64::from(distance) * sin,
    ]
}
