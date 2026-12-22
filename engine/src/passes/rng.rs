pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(if seed == 0 { 0x9e3779b9 } else { seed })
    }

    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    pub fn gen_range(&mut self, low: i64, high_inclusive: i64) -> i64 {
        let span = (high_inclusive - low + 1).max(1) as u32;
        low + (self.next_u32() % span) as i64
    }
}
