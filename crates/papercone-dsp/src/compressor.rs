#[derive(Debug, Clone)]
pub struct Compressor {
    threshold_db: f32,
    ratio: f32,
    makeup_gain: f32,
    attack_coeff: f32,
    release_coeff: f32,
    envelope: f32,
}

impl Compressor {
    pub fn new(
        sample_rate: f32,
        threshold_db: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_db: f32,
    ) -> Self {
        Self {
            threshold_db,
            ratio: ratio.max(1.0),
            makeup_gain: db_to_linear(makeup_db),
            attack_coeff: time_to_coeff(sample_rate, attack_ms),
            release_coeff: time_to_coeff(sample_rate, release_ms),
            envelope: 0.0,
        }
    }

    pub fn process_stereo(&mut self, left: f32, right: f32) -> (f32, f32) {
        let detector = left.abs().max(right.abs()).min(32.0);
        let coeff = if detector > self.envelope {
            self.attack_coeff
        } else {
            self.release_coeff
        };

        self.envelope = coeff * self.envelope + (1.0 - coeff) * detector;
        let envelope_db = linear_to_db(self.envelope.max(0.000_001));

        let gain_reduction_db = if envelope_db > self.threshold_db {
            let compressed_db = self.threshold_db + (envelope_db - self.threshold_db) / self.ratio;
            compressed_db - envelope_db
        } else {
            0.0
        };

        let gain = db_to_linear(gain_reduction_db) * self.makeup_gain;
        (left * gain, right * gain)
    }
}

fn time_to_coeff(sample_rate: f32, time_ms: f32) -> f32 {
    let seconds = (time_ms.max(1.0)) / 1000.0;
    (-1.0 / (seconds * sample_rate.max(1.0))).exp()
}

fn linear_to_db(value: f32) -> f32 {
    20.0 * value.max(0.000_001).log10()
}

fn db_to_linear(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}
