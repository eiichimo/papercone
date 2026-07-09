use std::f32::consts::PI;

#[derive(Debug, Clone)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    pub fn high_pass(sample_rate: f32, cutoff_hz: f32, q: f32) -> Self {
        let cutoff_hz = clamp_cutoff(sample_rate, cutoff_hz);
        let q = q.max(0.1);
        let omega = 2.0 * PI * cutoff_hz / sample_rate.max(1.0);
        let sin = omega.sin();
        let cos = omega.cos();
        let alpha = sin / (2.0 * q);

        let b0 = (1.0 + cos) * 0.5;
        let b1 = -(1.0 + cos);
        let b2 = (1.0 + cos) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos;
        let a2 = 1.0 - alpha;

        Self::normalized(b0, b1, b2, a0, a1, a2)
    }

    pub fn low_pass(sample_rate: f32, cutoff_hz: f32, q: f32) -> Self {
        let cutoff_hz = clamp_cutoff(sample_rate, cutoff_hz);
        let q = q.max(0.1);
        let omega = 2.0 * PI * cutoff_hz / sample_rate.max(1.0);
        let sin = omega.sin();
        let cos = omega.cos();
        let alpha = sin / (2.0 * q);

        let b0 = (1.0 - cos) * 0.5;
        let b1 = 1.0 - cos;
        let b2 = (1.0 - cos) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos;
        let a2 = 1.0 - alpha;

        Self::normalized(b0, b1, b2, a0, a1, a2)
    }

    pub fn peaking(sample_rate: f32, frequency_hz: f32, q: f32, gain_db: f32) -> Self {
        let frequency_hz = clamp_cutoff(sample_rate, frequency_hz);
        let q = q.max(0.1);
        let omega = 2.0 * PI * frequency_hz / sample_rate.max(1.0);
        let sin = omega.sin();
        let cos = omega.cos();
        let alpha = sin / (2.0 * q);
        let a = 10.0_f32.powf(gain_db / 40.0);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos;
        let a2 = 1.0 - alpha / a;

        Self::normalized(b0, b1, b2, a0, a1, a2)
    }

    pub fn process(&mut self, input: f32) -> f32 {
        // Transposed direct form II keeps the filter state compact for realtime use.
        let output = self.b0 * input + self.z1;
        self.z1 = self.b1 * input - self.a1 * output + self.z2;
        self.z2 = self.b2 * input - self.a2 * output;
        sanitize(output)
    }

    fn normalized(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Self {
        let a0 = if a0.abs() < f32::EPSILON { 1.0 } else { a0 };
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }
}

fn clamp_cutoff(sample_rate: f32, cutoff_hz: f32) -> f32 {
    let nyquist = sample_rate.max(1.0) * 0.5;
    cutoff_hz.clamp(20.0, nyquist * 0.9)
}

fn sanitize(value: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}
