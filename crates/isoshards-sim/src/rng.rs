//! The dice: Mulberry32, the same rolls as the first JavaScript game.

#[derive(Clone, Copy, Debug)]
pub struct Rng {
    pub dice: i32,
}

impl Rng {
    #[inline]
    pub fn new(seed: i32) -> Self {
        Self { dice: seed }
    }

    #[inline]
    pub fn next_f64(&mut self) -> f64 {
        self.dice = self.dice.wrapping_add(0x6D2B_79F5u32 as i32);
        let d = self.dice as u32;
        let mut t = (d ^ (d >> 15)).wrapping_mul(1 | d);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }

    #[inline]
    pub fn idx(&mut self, n: usize) -> usize {
        (self.next_f64() * (n as f64)).floor() as usize
    }

    #[inline]
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        if slice.len() <= 1 {
            return;
        }
        for i in (1..slice.len()).rev() {
            let j = (self.next_f64() * (i + 1) as f64).floor() as usize;
            slice.swap(i, j);
        }
    }
}
