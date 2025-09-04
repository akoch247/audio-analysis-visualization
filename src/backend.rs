use dft::Operation;
use dft::Plan;
use hound::{SampleFormat, WavSpec, WavWriter};
use sonogram::{SpecOptionsBuilder, ColourGradient, FrequencyScale};
use std::f32::consts::PI;
use std::sync::mpsc;
use std::thread;
use std::fs::File;
use std::io::BufReader;
use rand::seq::SliceRandom;
use rand::thread_rng;
use rodio::{Decoder, OutputStream, Sink};

use crate::state::BackendState;

/// LOTS of inspiration taken (parts directly translated from his C++ implementation)
/// From this Sebastian Lague video https://www.youtube.com/watch?v=iA6wRgwl7k0
/// And this code https://github.com/SebLague/Fourier-Transform

pub const TMPFILE_PATH: &str = "assets/out/tmp.wav";

#[derive(Clone)]
struct FrequencyData {
    frequency: f32,
    amplitude: f32,
    phase: f32,
}

#[derive(Clone)]
struct Signal {
    samples: Vec<f32>,
    sample_rate: u32,
    duration: f32,
}

impl Signal {
    fn new(samples: Vec<f32>, sample_rate: u32) -> Self {
        let duration = samples.len() as f32 / sample_rate as f32;
        Self {
            samples,
            sample_rate,
            duration,
        }
    }
}

// Read WAV file into Signal
fn read_wav(file_path: &str) -> Signal {
    let mut reader = hound::WavReader::open(file_path).unwrap();
    let spec = reader.spec();
    

    if spec.channels != 1 && spec.channels != 2 {
        panic!("Unsupported number of channels: {}", spec.channels);
    }

    let samples: Vec<f32> = if spec.bits_per_sample == 24 {
        // Have to handle 24-bit audio myself??
        reader
            .into_samples::<i32>() // Read as 32-bit integers
            .map(|sample| {
                let raw_sample = sample.unwrap();
                // Somehow convert from 24 bits to float
                (raw_sample as f32 / (1 << 23) as f32).clamp(-1.0, 1.0)
            })
            .collect()
    } else {
        // Hound for other bit depths
        reader
            .samples::<i16>() // 16-bit PCM
            .map(|s| s.unwrap() as f32 / i16::MAX as f32)
            .collect()
    };

    // Sum stereo to mono
    let mono_samples = if spec.channels == 2 {
        samples
            .chunks(2)
            .map(|chunk| (chunk[0] + chunk[1]) / 2.0) // Average l and r
            .collect()
    } else {
        samples
    };

    Signal::new(mono_samples, spec.sample_rate)
}

fn write_wav(file_path: &str, signal: &Signal) {
    let spec = WavSpec {
        channels: 1,
        sample_rate: signal.sample_rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut writer = WavWriter::create(file_path, spec).unwrap();
    for sample in &signal.samples {
        let sample_i16: i16 = (*sample * i16::MAX as f32) as i16;
        //let sample_i32 = (*sample * i32::MAX as f32) as i32;
        writer.write_sample(sample_i16).unwrap();
    }
}

fn dft(samples: &[f32], sample_rate: u32) -> Vec<FrequencyData> {
    let n = samples.len().next_power_of_two();

    // Pad input w zeros
    let mut padded_samples: Vec<f32> = vec![0.0; n];
    padded_samples[..samples.len()].copy_from_slice(samples);

    let plan: Plan<f32> = Plan::new(Operation::Forward, n);
    let mut data: Vec<f32> = padded_samples.to_vec();
    dft::transform(&mut data, &plan);

    let frequency_step = sample_rate as f32 / n as f32;
    data.chunks(2)
        .enumerate()
        .map(|(i, pair)| {
            let re = pair[0];
            let im = pair[1];
            let amplitude = (re * re + im * im).sqrt() / n as f32;
            let phase = im.atan2(re);
            FrequencyData {
                frequency: i as f32 * frequency_step,
                amplitude,
                phase,
            }
        })
        .collect()
}

fn generate_signal(frequencies: &[FrequencyData], sample_rate: u32, duration: f32) -> Signal {
    let num_samples = (sample_rate as f32 * duration) as usize;
    let mut samples = vec![0.0; num_samples];

    for (i, sample) in samples.iter_mut().enumerate() {
        let time = i as f32 / sample_rate as f32;
        *sample = frequencies.iter().fold(0.0, |sum, freq| {
            sum + (2.0 * PI * freq.frequency * time + freq.phase).cos() * freq.amplitude
        });
    }

    Signal::new(samples, sample_rate)
}

fn manipulate_frequencies(spectrum: Vec<FrequencyData>, state: BackendState) -> Vec<FrequencyData> {
    let mut manipulated_spectrum = spectrum.clone(); 

    if state.most_prominent_frequencies < 100.0 {
        manipulated_spectrum.sort_by(|a, b| b.amplitude.partial_cmp(&a.amplitude).unwrap());
        manipulated_spectrum = manipulated_spectrum[0..(manipulated_spectrum.len() as f32 * state.most_prominent_frequencies / 100.0) as usize].to_vec();

    }
    if state.lowpass_cutoff < 20000.0 {
        manipulated_spectrum = manipulated_spectrum.iter().filter(|freq| freq.frequency <= state.lowpass_cutoff).cloned().collect();
    }
    if state.highpass_cutoff > 20.0 {
        manipulated_spectrum = manipulated_spectrum.iter().filter(|freq| freq.frequency >= state.highpass_cutoff).cloned().collect();
    }
    if state.scramble_amplitudes {
        let mut amplitudes: Vec<f32> = manipulated_spectrum.iter().map(|freq| freq.amplitude).collect();
        let mut rng = thread_rng();
        amplitudes.shuffle(&mut rng);
        for (freq, &amplitude) in manipulated_spectrum.iter_mut().zip(amplitudes.iter()) {
            freq.amplitude = amplitude;
        }
    }
    if state.output_gain != 0.0 {
        let linear_gain = 10f32.powf(state.output_gain / 20.0);
        for freq in manipulated_spectrum.iter_mut() {
            freq.amplitude *= linear_gain;
        }
    }
    manipulated_spectrum
}

fn process_chunked_audio(source: Signal, state: BackendState) -> Signal {
    let samples_per_chunk = (state.chunk_duration * source.sample_rate as f32) as usize;

    // Channels for thread communication
    let (tx, rx) = mpsc::channel();

    // Parallelness
    for chunk_start in (0..source.samples.len()).step_by(samples_per_chunk) {
        let chunk_end = (chunk_start + samples_per_chunk).min(source.samples.len());
        let chunk_samples = source.samples[chunk_start..chunk_end].to_vec();
        let tx_clone = tx.clone();
        let sample_rate = source.sample_rate;
        let thread_state = state.clone();

        thread::spawn(move || {
            let spectrum = dft(&chunk_samples, sample_rate);

            // Sort freqs by amplitude (soon will be a processing func controlled by the gui)
            let sorted_spectrum = manipulate_frequencies(spectrum, thread_state);

            // Reconstruct signal
            let chunk_duration = chunk_samples.len() as f32 / sample_rate as f32;
            let reconstructed_chunk =
                generate_signal(&sorted_spectrum, sample_rate, chunk_duration);

            tx_clone
                .send((chunk_start, reconstructed_chunk.samples))
                .unwrap();
        });
    }

    drop(tx);

    // Collect chunks and combine
    let mut reconstructed_samples = vec![0.0; source.samples.len()];
    for (chunk_start, chunk_samples) in rx {
        let chunk_end = chunk_start + chunk_samples.len();
        reconstructed_samples[chunk_start..chunk_end].copy_from_slice(&chunk_samples);
        println!("Processed chunk: {} - {}", chunk_start, chunk_end);
    }

    Signal::new(reconstructed_samples, source.sample_rate)
}

fn process_audio(source: Signal, state: BackendState) -> Signal {
    let duration = source.samples.len() as f32 / source.sample_rate as f32;
    let sample_rate = source.sample_rate;

    let spectrum = dft(&source.samples, sample_rate);
    // Sort frequencies by amplitude
    let sorted_spectrum = manipulate_frequencies(spectrum, state);

    // Reconstruct signal
    let generated_signal = generate_signal(&sorted_spectrum, sample_rate, duration);
    Signal::new(generated_signal.samples, sample_rate)
}

fn play_audio(output: Signal, state: BackendState) {
    // Write the processed audio to the temporary file
    write_wav(TMPFILE_PATH, &output);

    // Play the audio using rodio
    let (_stream, stream_handle) = OutputStream::try_default().expect("Failed to get default output stream");
    let sink = Sink::try_new(&stream_handle).expect("Failed to create sink");
    let file = File::open(TMPFILE_PATH).expect("Failed to open temporary file");
    let source = Decoder::new(BufReader::new(file)).expect("Failed to decode audio");
    sink.append(source);
    sink.sleep_until_end();
    write_wav(&state.output_file_path, &output);
}

pub fn run_backend(state: BackendState) {
    let input = read_wav(&state.input_file_path);
    
    
    let output: Signal = if state.chunk_duration > 0.0 {
        process_chunked_audio(input, state.clone())
    } else {
        process_audio(input, state.clone())
    };
    let sample_rate: u32 = output.sample_rate;
    let waveform: Vec<f32> = output.samples.clone();

    let mut spectrograph = SpecOptionsBuilder::new(2048)
        .load_data_from_memory_f32(waveform, sample_rate)
        .build().unwrap();

    let mut spectrograph = spectrograph.compute();

    let mut gradient = ColourGradient::default_theme();
    
    let png = std::path::Path::new("./assets/out/spectrogram.png");
    spectrograph.to_png(png,
        FrequencyScale::Log,
        &mut gradient,
        700,
        220,
    ).unwrap();
    play_audio(output, state);
}