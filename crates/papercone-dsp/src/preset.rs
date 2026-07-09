use crate::DspParams;

#[derive(Debug, Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub params: DspParams,
}

pub const BUILT_IN_PRESETS: &[Preset] = &[
    Preset {
        name: "am-radio-sleep",
        description: "Narrow, near-mono, lightly saturated and mid-focused.",
        params: DspParams {
            input_gain_db: 0.0,
            stereo_width: 0.05,
            high_pass_hz: 180.0,
            low_pass_hz: 3_800.0,
            box_frequency_hz: 900.0,
            box_q: 1.25,
            box_gain_db: 2.5,
            saturation_drive: 1.15,
            saturation_output_gain: 0.82,
            compressor_threshold_db: -28.0,
            compressor_ratio: 2.2,
            compressor_attack_ms: 30.0,
            compressor_release_ms: 260.0,
            compressor_makeup_db: 2.0,
            limiter_ceiling: 0.62,
        },
    },
    Preset {
        name: "paper-speaker-strain",
        description: "More box resonance, more compression, obvious cheap-speaker constraint.",
        params: DspParams {
            input_gain_db: 0.0,
            stereo_width: 0.12,
            high_pass_hz: 220.0,
            low_pass_hz: 4_500.0,
            box_frequency_hz: 1_020.0,
            box_q: 1.6,
            box_gain_db: 5.0,
            saturation_drive: 1.85,
            saturation_output_gain: 0.72,
            compressor_threshold_db: -30.0,
            compressor_ratio: 3.2,
            compressor_attack_ms: 18.0,
            compressor_release_ms: 360.0,
            compressor_makeup_db: 3.0,
            limiter_ceiling: 0.60,
        },
    },
    Preset {
        name: "cassette-pillow",
        description: "Softer top end, mild saturation, warmer and less boxy.",
        params: DspParams {
            input_gain_db: 0.0,
            stereo_width: 0.42,
            high_pass_hz: 130.0,
            low_pass_hz: 5_800.0,
            box_frequency_hz: 760.0,
            box_q: 0.9,
            box_gain_db: 1.5,
            saturation_drive: 1.25,
            saturation_output_gain: 0.86,
            compressor_threshold_db: -24.0,
            compressor_ratio: 2.0,
            compressor_attack_ms: 42.0,
            compressor_release_ms: 420.0,
            compressor_makeup_db: 1.5,
            limiter_ceiling: 0.68,
        },
    },
    Preset {
        name: "effect-check",
        description:
            "Deliberately obvious diagnostic preset: narrow, honky, crushed, and heavily limited.",
        params: DspParams {
            input_gain_db: 0.0,
            stereo_width: 0.0,
            high_pass_hz: 450.0,
            low_pass_hz: 1_800.0,
            box_frequency_hz: 1_050.0,
            box_q: 4.5,
            box_gain_db: 15.0,
            saturation_drive: 7.5,
            saturation_output_gain: 0.48,
            compressor_threshold_db: -42.0,
            compressor_ratio: 10.0,
            compressor_attack_ms: 5.0,
            compressor_release_ms: 650.0,
            compressor_makeup_db: 8.0,
            limiter_ceiling: 0.45,
        },
    },
];

pub fn preset_by_name(name: &str) -> Option<Preset> {
    BUILT_IN_PRESETS
        .iter()
        .copied()
        .find(|preset| preset.name.eq_ignore_ascii_case(name))
}

pub fn preset_names() -> impl Iterator<Item = &'static str> {
    BUILT_IN_PRESETS.iter().map(|preset| preset.name)
}
