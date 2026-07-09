pub fn cheap_device_saturate(sample: f32, drive: f32, output_gain: f32) -> f32 {
    let drive = drive.max(0.1);
    let output_gain = output_gain.clamp(0.0, 1.0);

    // This is intentionally soft and rounded. It represents a small playback
    // device running out of clean headroom, not digital clipping or guitar drive.
    let stressed = sample * drive;
    stressed.tanh() * output_gain
}
