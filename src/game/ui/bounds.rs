use super::point::Point;

pub struct Bounds {
    pub lt: Point,
    pub rb: Point,
}

impl Bounds {
    pub fn new(lt: Point, rb: Point) -> Self {
        Self { lt, rb }
    }
}