# papercone

Papercone makes playback feel like it is coming through a small, cheap, saturated speaker for low-information, sleep-friendly listening.

This repository currently contains the first MVP scaffold: a runnable Rust CLI that lists audio devices, opens a realtime input/output stream, applies the core cheap-speaker DSP chain, and writes the limited output to a selected playback device.

## Current MVP Status

- Windows-focused native Rust audio app.
- User-space audio I/O through `cpal`.
- No Windows driver, APO, tray UI, GUI, or auto-start integration.
- System audio routing is expected to happen through an external virtual audio device.
- DSP is isolated in `papercone-dsp` for offline testing.

## Windows Routing Assumptions

Papercone does not capture system audio directly and does not install an audio driver. Route system playback into a virtual input device such as VB-CABLE or VoiceMeeter, then select that virtual device as Papercone's input. Select a real Windows playback device as Papercone's output.

## Usage

List devices:

```powershell
papercone --list-devices
```

Run with explicit devices and preset:

```powershell
papercone --input 2 --output 5 --preset paper-speaker-strain
```

Run with a custom preset JSON file:

```powershell
papercone --input 2 --output 5 --preset-file examples/presets/night-box.json
```

Apply an input trim:

```powershell
papercone --input 2 --output 5 --preset am-radio-sleep --gain -6
```

The process runs until Enter is pressed.

## Built-In Presets

- `am-radio-sleep`: narrow bandwidth, near-mono, light saturation, slight mid focus.
- `paper-speaker-strain`: stronger box resonance, more compression, more obvious cheap-speaker limitation.
- `cassette-pillow`: softer high end, mild saturation, warmer and less boxy.
- `effect-check`: deliberately obvious diagnostic preset for confirming that processing is audible.

## Custom Preset JSON

Use `--preset-file <PATH>` to load one preset from a JSON file. `--preset` and `--preset-file` are mutually exclusive. A custom preset uses this shape:

```json
{
  "name": "night-box",
  "description": "A quiet custom preset with narrow bandwidth and restrained drive.",
  "params": {
    "input_gain_db": -3.0,
    "stereo_width": 0.08,
    "high_pass_hz": 190.0,
    "low_pass_hz": 3400.0,
    "box_frequency_hz": 860.0,
    "box_q": 1.2,
    "box_gain_db": 2.2,
    "saturation_drive": 1.2,
    "saturation_output_gain": 0.82,
    "compressor_threshold_db": -27.0,
    "compressor_ratio": 2.4,
    "compressor_attack_ms": 28.0,
    "compressor_release_ms": 320.0,
    "compressor_makeup_db": 1.4,
    "limiter_ceiling": 0.58
  }
}
```

All `params` fields are required. Unknown fields are rejected so typos fail early.

## DSP Chain

Input -> gain trim -> mono blend / stereo narrowing -> high-pass filter -> low-pass filter -> fixed box resonance -> cheap device saturation -> simple compressor -> final limiter -> output

The saturation is deliberately smooth and restrained. It models a small playback device running out of clean headroom, not hard digital clipping, guitar overdrive, or aggressive distortion.

## Safety

Papercone includes a conservative final limiter, but it is still an audio processor running on live device streams. Start with low system and output volume, especially when testing new routing setups or virtual devices.

## Troubleshooting

If stream startup fails with `0x80070005` or "access is denied", Windows rejected access to the selected audio device. For input devices, check:

- Windows privacy settings allow microphone access for desktop apps.
- The selected recording device is enabled in Windows Sound settings.
- `Stereo Mix` is enabled and allowed by the audio driver, if using it as the input.
- No other audio app has taken the device in exclusive mode.

For the cleanest routing, use a virtual cable input such as VB-CABLE or VoiceMeeter instead of `Stereo Mix`, then select that virtual input with `--input`.

If the effect is hard to hear while using `Stereo Mix`, the unprocessed system playback may still be going directly to the same output device. In that case Papercone is mixed on top of the original dry signal. Use `effect-check` to confirm that processing is running, then move to a virtual-cable route for a true wet-only signal.

## Current Limitations

- No resampling. The selected input device must support the selected output device's default sample rate.
- Supported stream sample formats are `f32`, `i16`, and `u16`.
- No latency controls yet.
- No GUI or tray controls yet.

## Development

```powershell
cargo build
cargo test
```

Workspace crates:

- `papercone-dsp`: pure DSP, presets, filters, saturation, compressor, limiter, unit tests.
- `papercone-host`: CPAL device listing, stream setup, realtime buffering.
- `papercone-cli`: argument parsing and process lifetime.

Development operations:

- `docs/playbook.md`: adopted engineering playbook source and local adaptations.
- `docs/dev-workflow.md`: branch, testing, documentation, and release workflow.
- `docs/github-workflow.md`: GitHub issue, PR, label, and branch rules.
- `docs/troubleshooting/windows-realtime-audio.md`: Windows audio routing and device troubleshooting.

## Future Roadmap

- Tray app.
- Windows startup integration.
- Spring reverb.
- Tape echo.
- Fixed or slow phaser.
- Leslie / rotary cabinet.
- Envelope tone / auto-wah.
- Device drift, where parameters slowly wander instead of abrupt random effect on/off.
- Optional Windows APO investigation much later.
