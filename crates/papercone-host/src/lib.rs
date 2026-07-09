mod ring;

use std::fmt;
use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    Device, SampleFormat, SampleRate, Stream, StreamConfig, SupportedStreamConfig,
    SupportedStreamConfigRange,
};
use papercone_dsp::{preset_by_name, CheapSpeakerProcessor};
use ring::SpscRing;

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub index: usize,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone)]
pub struct DeviceList {
    pub inputs: Vec<DeviceInfo>,
    pub outputs: Vec<DeviceInfo>,
}

#[derive(Debug)]
pub enum AudioError {
    DeviceEnumeration(String),
    InvalidInputIndex {
        index: usize,
        available: usize,
    },
    InvalidOutputIndex {
        index: usize,
        available: usize,
    },
    MissingDefaultOutputConfig(String),
    NoMatchingInputConfig {
        sample_rate: u32,
    },
    UnsupportedSampleFormat {
        direction: &'static str,
        format: String,
    },
    PresetNotFound(String),
    BuildStream {
        direction: &'static str,
        device: String,
        sample_rate: u32,
        channels: u16,
        format: String,
        source: String,
    },
    PlayStream(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeviceEnumeration(message) => {
                write!(formatter, "failed to enumerate audio devices: {message}")
            }
            Self::InvalidInputIndex { index, available } => {
                write!(formatter, "input device index {index} is invalid; {available} input device(s) are available")
            }
            Self::InvalidOutputIndex { index, available } => {
                write!(formatter, "output device index {index} is invalid; {available} output device(s) are available")
            }
            Self::MissingDefaultOutputConfig(name) => {
                write!(
                    formatter,
                    "output device \"{name}\" has no default output config"
                )
            }
            Self::NoMatchingInputConfig { sample_rate } => {
                write!(
                    formatter,
                    "input device does not support the output sample rate {sample_rate} Hz; resampling is not implemented in the MVP"
                )
            }
            Self::UnsupportedSampleFormat { direction, format } => {
                write!(
                    formatter,
                    "{direction} sample format {format} is unsupported; supported formats are f32, i16, and u16"
                )
            }
            Self::PresetNotFound(name) => write!(formatter, "preset \"{name}\" does not exist"),
            Self::BuildStream {
                direction,
                device,
                sample_rate,
                channels,
                format,
                source,
            } => {
                write!(
                    formatter,
                    "failed to build {direction} stream for \"{device}\" ({channels} channel(s), {sample_rate} Hz, {format}): {source}"
                )
            }
            Self::PlayStream(message) => {
                write!(formatter, "failed to start audio stream: {message}")
            }
        }
    }
}

impl std::error::Error for AudioError {}

pub struct AudioSettings {
    pub input_index: usize,
    pub output_index: usize,
    pub preset_name: String,
    pub gain_db: f32,
}

pub struct RunningAudio {
    _input_stream: Stream,
    _output_stream: Stream,
    pub sample_rate: u32,
    pub input_channels: u16,
    pub output_channels: u16,
}

pub fn list_devices() -> Result<DeviceList, AudioError> {
    let host = cpal::default_host();
    let default_input_name = host
        .default_input_device()
        .and_then(|device| device.name().ok());
    let default_output_name = host
        .default_output_device()
        .and_then(|device| device.name().ok());

    Ok(DeviceList {
        inputs: collect_devices(host.input_devices(), default_input_name)?,
        outputs: collect_devices(host.output_devices(), default_output_name)?,
    })
}

pub fn start_processing(settings: AudioSettings) -> Result<RunningAudio, AudioError> {
    let preset = preset_by_name(&settings.preset_name)
        .ok_or_else(|| AudioError::PresetNotFound(settings.preset_name.clone()))?;

    let host = cpal::default_host();
    let input_device = select_device(host.input_devices(), settings.input_index, true)?;
    let output_device = select_device(host.output_devices(), settings.output_index, false)?;

    let input_name = input_device
        .name()
        .unwrap_or_else(|_| format!("input #{}", settings.input_index));
    let output_name = output_device
        .name()
        .unwrap_or_else(|_| format!("output #{}", settings.output_index));
    let output_config = output_device
        .default_output_config()
        .map_err(|_| AudioError::MissingDefaultOutputConfig(output_name.clone()))?;

    ensure_supported_format("output", output_config.sample_format())?;
    let sample_rate = output_config.sample_rate().0;
    let output_channels = output_config.channels();
    let output_stream_config: StreamConfig = output_config.clone().into();

    let input_config = select_input_config(&input_device, sample_rate)?;
    ensure_supported_format("input", input_config.sample_format())?;
    let input_channels = input_config.channels();
    let input_stream_config: StreamConfig = input_config.clone().into();

    let ring_capacity_samples = (sample_rate as usize)
        .saturating_mul(output_channels as usize)
        .saturating_mul(2);
    let ring = Arc::new(SpscRing::new(ring_capacity_samples));

    let processor =
        CheapSpeakerProcessor::from_preset(preset, sample_rate as f32, settings.gain_db);
    let input_stream = build_input_stream(
        &input_device,
        &input_name,
        &input_stream_config,
        input_config.sample_format(),
        output_channels as usize,
        ring.clone(),
        processor,
    )?;

    let output_stream = build_output_stream(
        &output_device,
        &output_name,
        &output_stream_config,
        output_config.sample_format(),
        ring,
    )?;

    output_stream
        .play()
        .map_err(|error| AudioError::PlayStream(error.to_string()))?;
    input_stream
        .play()
        .map_err(|error| AudioError::PlayStream(error.to_string()))?;

    Ok(RunningAudio {
        _input_stream: input_stream,
        _output_stream: output_stream,
        sample_rate,
        input_channels,
        output_channels,
    })
}

fn collect_devices(
    devices: Result<impl Iterator<Item = Device>, cpal::DevicesError>,
    default_name: Option<String>,
) -> Result<Vec<DeviceInfo>, AudioError> {
    let devices = devices
        .map_err(|error| AudioError::DeviceEnumeration(error.to_string()))?
        .enumerate()
        .map(|(index, device)| {
            let name = device
                .name()
                .unwrap_or_else(|_| format!("unknown device #{index}"));
            let is_default = default_name.as_deref() == Some(name.as_str());
            DeviceInfo {
                index,
                name,
                is_default,
            }
        })
        .collect::<Vec<_>>();
    Ok(devices)
}

fn select_device(
    devices: Result<impl Iterator<Item = Device>, cpal::DevicesError>,
    index: usize,
    input: bool,
) -> Result<Device, AudioError> {
    let devices = devices
        .map_err(|error| AudioError::DeviceEnumeration(error.to_string()))?
        .collect::<Vec<_>>();
    let available = devices.len();

    devices.into_iter().nth(index).ok_or_else(|| {
        if input {
            AudioError::InvalidInputIndex { index, available }
        } else {
            AudioError::InvalidOutputIndex { index, available }
        }
    })
}

fn select_input_config(
    input_device: &Device,
    sample_rate: u32,
) -> Result<SupportedStreamConfig, AudioError> {
    let requested = SampleRate(sample_rate);
    let configs = input_device
        .supported_input_configs()
        .map_err(|error| AudioError::DeviceEnumeration(error.to_string()))?;

    for config in configs {
        if is_supported_sample_format(config.sample_format())
            && supports_sample_rate(&config, sample_rate)
        {
            return Ok(config.with_sample_rate(requested));
        }
    }

    Err(AudioError::NoMatchingInputConfig { sample_rate })
}

fn supports_sample_rate(config: &SupportedStreamConfigRange, sample_rate: u32) -> bool {
    config.min_sample_rate().0 <= sample_rate && sample_rate <= config.max_sample_rate().0
}

fn build_input_stream(
    device: &Device,
    device_name: &str,
    config: &StreamConfig,
    sample_format: SampleFormat,
    output_channels: usize,
    ring: Arc<SpscRing>,
    processor: CheapSpeakerProcessor,
) -> Result<Stream, AudioError> {
    match sample_format {
        SampleFormat::F32 => {
            build_typed_input_stream::<f32>(device, config, output_channels, ring, processor)
                .map_err(|error| {
                    build_stream_error("input", device_name, config, sample_format, error)
                })
        }
        SampleFormat::I16 => {
            build_typed_input_stream::<i16>(device, config, output_channels, ring, processor)
                .map_err(|error| {
                    build_stream_error("input", device_name, config, sample_format, error)
                })
        }
        SampleFormat::U16 => {
            build_typed_input_stream::<u16>(device, config, output_channels, ring, processor)
                .map_err(|error| {
                    build_stream_error("input", device_name, config, sample_format, error)
                })
        }
        other => Err(AudioError::UnsupportedSampleFormat {
            direction: "input",
            format: format!("{other:?}"),
        }),
    }
}

fn build_output_stream(
    device: &Device,
    device_name: &str,
    config: &StreamConfig,
    sample_format: SampleFormat,
    ring: Arc<SpscRing>,
) -> Result<Stream, AudioError> {
    match sample_format {
        SampleFormat::F32 => {
            build_typed_output_stream::<f32>(device, config, ring).map_err(|error| {
                build_stream_error("output", device_name, config, sample_format, error)
            })
        }
        SampleFormat::I16 => {
            build_typed_output_stream::<i16>(device, config, ring).map_err(|error| {
                build_stream_error("output", device_name, config, sample_format, error)
            })
        }
        SampleFormat::U16 => {
            build_typed_output_stream::<u16>(device, config, ring).map_err(|error| {
                build_stream_error("output", device_name, config, sample_format, error)
            })
        }
        other => Err(AudioError::UnsupportedSampleFormat {
            direction: "output",
            format: format!("{other:?}"),
        }),
    }
}

fn build_typed_input_stream<T>(
    device: &Device,
    config: &StreamConfig,
    output_channels: usize,
    ring: Arc<SpscRing>,
    mut processor: CheapSpeakerProcessor,
) -> Result<Stream, cpal::BuildStreamError>
where
    T: InputSample + cpal::SizedSample,
{
    let input_channels = usize::from(config.channels.max(1));
    device.build_input_stream(
        config,
        move |data: &[T], _| {
            for frame in data.chunks(input_channels) {
                let left = frame.first().map_or(0.0, |sample| (*sample).to_f32());
                let right = frame.get(1).map_or(left, |sample| (*sample).to_f32());
                let (left, right) = processor.process_frame(left, right);

                for channel in 0..output_channels {
                    let sample = if output_channels == 1 {
                        (left + right) * 0.5
                    } else if channel % 2 == 0 {
                        left
                    } else {
                        right
                    };
                    let _ = ring.push(sample);
                }
            }
        },
        |error| eprintln!("papercone input stream error: {error}"),
        None,
    )
}

fn build_typed_output_stream<T>(
    device: &Device,
    config: &StreamConfig,
    ring: Arc<SpscRing>,
) -> Result<Stream, cpal::BuildStreamError>
where
    T: OutputSample + cpal::SizedSample,
{
    device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            for sample in data {
                *sample = T::from_f32(ring.pop().unwrap_or(0.0));
            }
        },
        |error| eprintln!("papercone output stream error: {error}"),
        None,
    )
}

fn build_stream_error(
    direction: &'static str,
    device_name: &str,
    config: &StreamConfig,
    sample_format: SampleFormat,
    error: cpal::BuildStreamError,
) -> AudioError {
    AudioError::BuildStream {
        direction,
        device: device_name.to_string(),
        sample_rate: config.sample_rate.0,
        channels: config.channels,
        format: format!("{sample_format:?}"),
        source: error.to_string(),
    }
}

fn ensure_supported_format(
    direction: &'static str,
    sample_format: SampleFormat,
) -> Result<(), AudioError> {
    if is_supported_sample_format(sample_format) {
        Ok(())
    } else {
        Err(AudioError::UnsupportedSampleFormat {
            direction,
            format: format!("{sample_format:?}"),
        })
    }
}

fn is_supported_sample_format(sample_format: SampleFormat) -> bool {
    matches!(
        sample_format,
        SampleFormat::F32 | SampleFormat::I16 | SampleFormat::U16
    )
}

trait InputSample: Copy {
    fn to_f32(self) -> f32;
}

impl InputSample for f32 {
    fn to_f32(self) -> f32 {
        self
    }
}

impl InputSample for i16 {
    fn to_f32(self) -> f32 {
        self as f32 / i16::MAX as f32
    }
}

impl InputSample for u16 {
    fn to_f32(self) -> f32 {
        (self as f32 / u16::MAX as f32) * 2.0 - 1.0
    }
}

trait OutputSample: Copy {
    fn from_f32(value: f32) -> Self;
}

impl OutputSample for f32 {
    fn from_f32(value: f32) -> Self {
        value.clamp(-1.0, 1.0)
    }
}

impl OutputSample for i16 {
    fn from_f32(value: f32) -> Self {
        (value.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16
    }
}

impl OutputSample for u16 {
    fn from_f32(value: f32) -> Self {
        ((value.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32).round() as u16
    }
}
