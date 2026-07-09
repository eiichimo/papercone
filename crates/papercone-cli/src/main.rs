use std::env;
use std::io;
use std::process::ExitCode;

use papercone_dsp::{preset_by_name, preset_names, BUILT_IN_PRESETS};
use papercone_host::{list_devices, start_processing, AudioSettings, DeviceList};

#[derive(Debug)]
struct CliArgs {
    list_devices: bool,
    show_help: bool,
    input: Option<usize>,
    output: Option<usize>,
    preset: String,
    gain_db: f32,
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

    if preset_by_name(&args.preset).is_none() {
        return Err(format!(
            "preset \"{}\" does not exist; available presets: {}",
            args.preset,
            preset_names().collect::<Vec<_>>().join(", ")
        ));
    }

    let running = start_processing(AudioSettings {
        input_index,
        output_index,
        preset_name: args.preset.clone(),
        gain_db: args.gain_db,
    })
    .map_err(|error| error.to_string())?;

    println!(
        "papercone is running at {} Hz (input channels: {}, output channels: {}).",
        running.sample_rate, running.input_channels, running.output_channels
    );
    println!(
        "preset: {} | gain trim: {:.1} dB",
        args.preset, args.gain_db
    );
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
        preset: "am-radio-sleep".to_string(),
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
                parsed.preset = next_value(&mut args, "--preset")?;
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
    println!("  papercone --input 2 --output 5 --preset am-radio-sleep --gain -6");
    println!();
    println!("Options:");
    println!("  --list-devices        List input and output devices");
    println!("  --input <INDEX>       Select input device index");
    println!("  --output <INDEX>      Select output device index");
    println!("  --preset <NAME>       Select built-in preset (default: am-radio-sleep)");
    println!("  --gain <DB>           Input gain trim in dB (default: 0)");
    println!("  -h, --help            Show this help");
    println!();
    println!("Presets:");
    for preset in BUILT_IN_PRESETS {
        println!("  {:<22} {}", preset.name, preset.description);
    }
}
