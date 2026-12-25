pub fn read() -> f64 {
    calibrate(21.0)
}

fn calibrate(raw: f64) -> f64 {
    raw + 0.5
}
