#[derive(Debug, Clone)]
pub struct FinalLimiter {
    ceiling: f32,
}

impl FinalLimiter {
    pub fn new(ceiling: f32) -> Self {
        Self {
            ceiling: ceiling.abs().clamp(0.05, 0.95),
        }
    }

    pub fn process_stereo(&self, left: f32, right: f32) -> (f32, f32) {
        (
            limit_sample(left, self.ceiling),
            limit_sample(right, self.ceiling),
        )
    }

    pub fn ceiling(&self) -> f32 {
        self.ceiling
    }
}

pub fn limit_sample(sample: f32, ceiling: f32) -> f32 {
    let ceiling = ceiling.abs().clamp(0.05, 0.95);
    if sample.is_finite() {
        sample.clamp(-ceiling, ceiling)
    } else {
        0.0
    }
}
