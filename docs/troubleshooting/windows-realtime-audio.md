# Windows Realtime Audio Troubleshooting

Use this when Papercone builds or unit tests pass but live Windows audio routing
does not behave as expected.

## First Split The Problem
Separate these layers before changing DSP code:

1. Device enumeration and selected indices.
2. Input stream configuration.
3. Output stream configuration.
4. DSP processing.
5. Windows routing outside Papercone.

If DSP tests pass but live audio is wrong, suspect routing, sample-rate support,
or device access before rewriting the processor.

## Device Checklist
1. Run `papercone --list-devices`.
2. Confirm the intended virtual cable or routed capture appears under inputs.
3. Confirm the intended speakers or headphones appear under outputs.
4. Check whether the selected input supports the output device's default sample
   rate. Papercone does not resample.
5. Start with low volume.

## Common Symptoms

### Access Denied
If startup fails with access denied or `0x80070005`:

- Allow microphone access for desktop apps in Windows privacy settings.
- Enable the selected recording device in Windows Sound settings.
- Disable exclusive-mode use in other audio apps.
- Prefer a virtual cable route over `Stereo Mix` when possible.

### Effect Is Hard To Hear
The dry system playback may still be going directly to the same output device.

- Use `--preset effect-check` to confirm processing is active.
- Route system playback into a virtual cable.
- Select that virtual cable as Papercone input.
- Select the real playback device as Papercone output.

### Sample Rate Mismatch
Papercone uses the output device's default sample rate and looks for a compatible
input config. If the input cannot run at that rate, startup fails.

- Align Windows input and output device sample rates.
- Try another virtual cable or output device.
- Add resampling only as a deliberate feature, not as an incidental fix.

### Dropouts Or Choppy Audio
Likely causes include device buffering, CPU load, or changing stream state too
often.

- Check whether another app is holding the device in exclusive mode.
- Avoid rebuilding streams in response to frequent UI or config changes.
- Keep audio-thread work bounded and allocation-free.
- Capture exact preset, input type, output type, and sample rate in the issue.

## Useful Issue Details
- Papercone command line with device indices replaced by placeholders.
- Input device class, such as virtual cable, `Stereo Mix`, or microphone.
- Output device class, such as speakers, headphones, or HDMI.
- Preset and gain.
- Error text.
- Whether `papercone --list-devices` succeeds.
