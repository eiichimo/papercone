use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use papercone_dsp::{preset_by_name, preset_names, DspParams, BUILT_IN_PRESETS};
use papercone_host::{list_devices, start_processing, AudioSettings, DeviceList};
use serde::Deserialize;

#[derive(Debug)]
struct CliArgs {
    list_devices: bool,
    show_help: bool,
    input: Option<usize>,
    output: Option<usize>,
    preset: Option<String>,
    preset_file: Option<PathBuf>,
    gain_db: f32,
}

#[derive(Debug, Clone)]
struct RuntimePreset {
    name: String,
    description: String,
    params: DspParams,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PresetFile {
    name: String,
    description: String,
    params: DspParams,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = parse_args(env::args().skip(1))?;

    if args.show_help {
        print_help();
        return Ok(());
    }

    if args.list_devices {
        let devices = list_devices().map_err(|error| error.to_string())?;
        print_devices(&devices);
        return Ok(());
    }

    let input_index = args.input.ok_or_else(|| {
        "no input device selected; run `papercone --list-devices`, then pass `--input <INDEX>`"
            .to_string()
    })?;
    let output_index = args.output.ok_or_else(|| {
        "no output device selected; run `papercone --list-devices`, then pass `--output <INDEX>`"
            .to_string()
    })?;

    let preset = resolve_preset(&args)?;

    let running = start_processing(AudioSettings {
        input_index,
        output_index,
        params: preset.params,
        gain_db: args.gain_db,
    })
    .map_err(|error| error.to_string())?;

    println!(
        "papercone is running at {} Hz (input channels: {}, output channels: {}).",
        running.sample_rate, running.input_channels, running.output_channels
    );
    println!(
        "preset: {} | gain trim: {:.1} dB",
        preset.name, args.gain_db
    );
    if !preset.description.is_empty() {
        println!("description: {}", preset.description);
    }
    println!("Press Enter to stop.");

    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|error| format!("failed to wait for Enter: {error}"))?;

    drop(running);
    Ok(())
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<CliArgs, String> {
    let mut parsed = CliArgs {
        list_devices: false,
        show_help: false,
        input: None,
        output: None,
        preset: None,
        preset_file: None,
        gain_db: 0.0,
    };

    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list-devices" => parsed.list_devices = true,
            "--help" | "-h" => parsed.show_help = true,
            "--input" => {
                let value = next_value(&mut args, "--input")?;
                parsed.input = Some(parse_usize(&value, "--input")?);
            }
            "--output" => {
                let value = next_value(&mut args, "--output")?;
                parsed.output = Some(parse_usize(&value, "--output")?);
            }
            "--preset" => {
                parsed.preset = Some(next_value(&mut args, "--preset")?);
            }
            "--preset-file" => {
                parsed.preset_file = Some(PathBuf::from(next_value(&mut args, "--preset-file")?));
            }
            "--gain" => {
                let value = next_value(&mut args, "--gain")?;
                parsed.gain_db = value
                    .parse::<f32>()
                    .map_err(|_| format!("--gain expects a dB number, got \"{value}\""))?;
            }
            unknown => {
                return Err(format!(
                    "unknown argument \"{unknown}\"; run `papercone --help` for usage"
                ));
            }
        }
    }

    Ok(parsed)
}

fn resolve_preset(args: &CliArgs) -> Result<RuntimePreset, String> {
    match (&args.preset, &args.preset_file) {
        (Some(_), Some(_)) => {
            Err("choose either --preset <NAME> or --preset-file <PATH>, not both".to_string())
        }
        (Some(name), None) => built_in_runtime_preset(name),
        (None, Some(path)) => load_preset_file(path),
        (None, None) => built_in_runtime_preset("am-radio-sleep"),
    }
}

fn built_in_runtime_preset(name: &str) -> Result<RuntimePreset, String> {
    let preset = preset_by_name(name).ok_or_else(|| {
        format!(
            "preset \"{}\" does not exist; available presets: {}",
            name,
            preset_names().collect::<Vec<_>>().join(", ")
        )
    })?;

    Ok(RuntimePreset {
        name: preset.name.to_string(),
        description: preset.description.to_string(),
        params: preset.params,
    })
}

fn load_preset_file(path: &Path) -> Result<RuntimePreset, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("failed to read preset file \"{}\": {error}", path.display()))?;
    parse_preset_file(&contents).map_err(|error| {
        format!(
            "failed to parse preset file \"{}\": {error}",
            path.display()
        )
    })
}

fn parse_preset_file(contents: &str) -> Result<RuntimePreset, String> {
    let preset: PresetFile = serde_json::from_str(contents).map_err(|error| error.to_string())?;
    Ok(RuntimePreset {
        name: preset.name,
        description: preset.description,
        params: preset.params,
    })
}

fn next_value(
    args: &mut std::iter::Peekable<impl Iterator<Item = String>>,
    flag: &str,
) -> Result<String, String> {
    args.next()
        .filter(|value| !value.starts_with("--"))
        .ok_or_else(|| format!("{flag} requires a value"))
}

fn parse_usize(value: &str, flag: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .map_err(|_| format!("{flag} expects a non-negative device index, got \"{value}\""))
}

fn print_devices(devices: &DeviceList) {
    println!("Input devices:");
    if devices.inputs.is_empty() {
        println!("  (none)");
    } else {
        for device in &devices.inputs {
            let marker = if device.is_default { " [default]" } else { "" };
            println!("  {}: {}{}", device.index, device.name, marker);
        }
    }

    println!();
    println!("Output devices:");
    if devices.outputs.is_empty() {
        println!("  (none)");
    } else {
        for device in &devices.outputs {
            let marker = if device.is_default { " [default]" } else { "" };
            println!("  {}: {}{}", device.index, device.name, marker);
        }
    }
}

fn print_help() {
    println!("papercone - sleep-friendly cheap speaker DSP");
    println!();
    println!("Usage:");
    println!("  papercone --list-devices");
    println!("  papercone --input 2 --output 5 --preset paper-speaker-strain");
    println!("  papercone --input 2 --output 5 --preset-file examples/presets/night-box.json");
    println!("  papercone --input 2 --output 5 --preset am-radio-sleep --gain -6");
    println!();
    println!("Options:");
    println!("  --list-devices        List input and output devices");
    println!("  --input <INDEX>       Select input device index");
    println!("  --output <INDEX>      Select output device index");
    println!("  --preset <NAME>       Select built-in preset (default: am-radio-sleep)");
    println!("  --preset-file <PATH>  Load preset parameters from a JSON file");
    println!("  --gain <DB>           Input gain trim in dB (default: 0)");
    println!("  -h, --help            Show this help");
    println!();
    println!("Presets:");
    for preset in BUILT_IN_PRESETS {
        println!("  {:<22} {}", preset.name, preset.description);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_PRESET_JSON: &str = r#"{
  "name": "night-box",
  "description": "Quiet custom preset for testing.",
  "params": {
    "input_gain_db": -3.0,
    "stereo_width": 0.1,
    "high_pass_hz": 200.0,
    "low_pass_hz": 3600.0,
    "box_frequency_hz": 880.0,
    "box_q": 1.2,
    "box_gain_db": 2.0,
    "saturation_drive": 1.3,
    "saturation_output_gain": 0.8,
    "compressor_threshold_db": -26.0,
    "compressor_ratio": 2.4,
    "compressor_attack_ms": 25.0,
    "compressor_release_ms": 300.0,
    "compressor_makeup_db": 1.0,
    "limiter_ceiling": 0.6
  }
}"#;

    #[test]
    fn parses_preset_json() {
        let preset = parse_preset_file(VALID_PRESET_JSON).unwrap();
        assert_eq!(preset.name, "night-box");
        assert_eq!(preset.description, "Quiet custom preset for testing.");
        assert_eq!(preset.params.input_gain_db, -3.0);
        assert_eq!(preset.params.limiter_ceiling, 0.6);
    }

    #[test]
    fn rejects_missing_param_fields() {
        let error = parse_preset_file(
            r#"{
  "name": "broken",
  "description": "Missing limiter ceiling.",
  "params": {
    "input_gain_db": 0.0
  }
}"#,
        )
        .unwrap_err();

        assert!(error.contains("missing field"));
    }

    #[test]
    fn rejects_ambiguous_preset_source() {
        let args = CliArgs {
            list_devices: false,
            show_help: false,
            input: Some(1),
            output: Some(2),
            preset: Some("am-radio-sleep".to_string()),
            preset_file: Some(PathBuf::from("preset.json")),
            gain_db: 0.0,
        };

        let error = resolve_preset(&args).unwrap_err();
        assert!(error.contains("not both"));
    }
}
