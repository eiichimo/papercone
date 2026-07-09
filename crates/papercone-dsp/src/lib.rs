mod compressor;
mod filter;
mod limiter;
pub mod preset;
mod saturation;

pub use limiter::{limit_sample, FinalLimiter};
pub use preset::{preset_by_name, preset_names, Preset, BUILT_IN_PRESETS};
pub use saturation::cheap_device_saturate;

use compressor::Compressor;
use filter::Biquad;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DspParams {
    pub input_gain_db: f32,
    pub stereo_width: f32,
    pub high_pass_hz: f32,
    pub low_pass_hz: f32,
    pub box_frequency_hz: f32,
    pub box_q: f32,
    pub box_gain_db: f32,
    pub saturation_drive: f32,
    pub saturation_output_gain: f32,
    pub compressor_threshold_db: f32,
    pub compressor_ratio: f32,
    pub compressor_attack_ms: f32,
    pub compressor_release_ms: f32,
    pub compressor_makeup_db: f32,
    pub limiter_ceiling: f32,
}

#[derive(Debug, Clone)]
pub struct CheapSpeakerProcessor {
    params: DspParams,
    gain: f32,
    high_pass_left: Biquad,
    high_pass_right: Biquad,
    low_pass_left: Biquad,
    low_pass_right: Biquad,
    box_left: Biquad,
    box_right: Biquad,
    compressor: Compressor,
    limiter: FinalLimiter,
}

impl CheapSpeakerProcessor {
    pub fn from_preset(preset: Preset, sample_rate: f32, extra_gain_db: f32) -> Self {
        let mut params = preset.params;
        params.input_gain_db += extra_gain_db;
        Self::new(sample_rate, params)
    }

    pub fn new(sample_rate: f32, params: DspParams) -> Self {
        let sample_rate = sample_rate.max(1.0);
        let gain = db_to_linear(params.input_gain_db);
        Self {
            params,
            gain,
            high_pass_left: Biquad::high_pass(sample_rate, params.high_pass_hz, 0.707),
            high_pass_right: Biquad::high_pass(sample_rate, params.high_pass_hz, 0.707),
            low_pass_left: Biquad::low_pass(sample_rate, params.low_pass_hz, 0.707),
            low_pass_right: Biquad::low_pass(sample_rate, params.low_pass_hz, 0.707),
            box_left: Biquad::peaking(
                sample_rate,
                params.box_frequency_hz,
                params.box_q,
                params.box_gain_db,
            ),
            box_right: Biquad::peaking(
                sample_rate,
                params.box_frequency_hz,
                params.box_q,
                params.box_gain_db,
            ),
            compressor: Compressor::new(
                sample_rate,
                params.compressor_threshold_db,
                params.compressor_ratio,
                params.compressor_attack_ms,
                params.compressor_release_ms,
                params.compressor_makeup_db,
            ),
            limiter: FinalLimiter::new(params.limiter_ceiling),
        }
    }

    pub fn process_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        let mut left = sanitize(left) * self.gain;
        let mut right = sanitize(right) * self.gain;

        let mid = (left + right) * 0.5;
        let side_left = left - mid;
        let side_right = right - mid;
        let width = self.params.stereo_width.clamp(0.0, 1.0);
        left = mid + side_left * width;
        right = mid + side_right * width;

        left = self.high_pass_left.process(left);
        right = self.high_pass_right.process(right);
        left = self.low_pass_left.process(left);
        right = self.low_pass_right.process(right);

        // Static peaking EQ gives the "small enclosure / half-cocked wah" focus.
        // It is intentionally fixed, not an animated wah effect.
        left = self.box_left.process(left);
        right = self.box_right.process(right);

        left = cheap_device_saturate(
            left,
            self.params.saturation_drive,
            self.params.saturation_output_gain,
        );
        right = cheap_device_saturate(
            right,
            self.params.saturation_drive,
            self.params.saturation_output_gain,
        );

        let (left, right) = self.compressor.process_stereo(left, right);
        self.limiter.process_stereo(sanitize(left), sanitize(right))
    }

    pub fn limiter_ceiling(&self) -> f32 {
        self.limiter.ceiling()
    }
}

fn db_to_linear(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

fn sanitize(value: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_saturation_stays_in_expected_range() {
        for sample in [-100.0, -2.0, -1.0, 0.0, 1.0, 2.0, 100.0] {
            let saturated = cheap_device_saturate(sample, 2.0, 0.9);
            assert!(saturated.is_finite());
            assert!((-1.0..=1.0).contains(&saturated));
        }
    }

    #[test]
    fn limiter_clamps_above_ceiling() {
        assert_eq!(limit_sample(2.0, 0.6), 0.6);
        assert_eq!(limit_sample(-2.0, 0.6), -0.6);
        assert_eq!(limit_sample(0.2, 0.6), 0.2);
    }

    #[test]
    fn preset_lookup_works() {
        assert!(preset_by_name("am-radio-sleep").is_some());
        assert!(preset_by_name("paper-speaker-strain").is_some());
        assert!(preset_by_name("cassette-pillow").is_some());
        assert!(preset_by_name("effect-check").is_some());
        assert!(preset_by_name("not-a-real-preset").is_none());
    }

    #[test]
    fn process_frame_does_not_produce_nan() {
        let preset = preset_by_name("paper-speaker-strain").unwrap();
        let mut processor = CheapSpeakerProcessor::from_preset(preset, 48_000.0, -3.0);

        for index in 0..48_000 {
            let phase = index as f32 * 440.0 * std::f32::consts::TAU / 48_000.0;
            let input = phase.sin() * 0.5;
            let (left, right) = processor.process_frame(input, input * 0.8);
            assert!(left.is_finite());
            assert!(right.is_finite());
            assert!(left.abs() <= processor.limiter_ceiling());
            assert!(right.abs() <= processor.limiter_ceiling());
        }
    }
}
