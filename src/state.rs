#[derive(Clone, Debug)]
pub struct BackendState {
    // Metadata variables
    pub input_file_path: String,
    pub output_file_path: String,
    pub choosing_input_file: bool,
    pub choosing_output_file: bool,
    pub is_processing: bool,
    pub update_spectrogram: bool,
    pub progress: f32,

    // How the fourier transform is calculated
    pub chunk_duration: f32,

    // Other things we can do to the audio
    pub most_prominent_frequencies: f32,
    pub lowpass_cutoff: f32,
    pub highpass_cutoff: f32,
    pub scramble_amplitudes: bool,

    // Final stage
    pub output_gain: f32,
}

impl Default for BackendState {
    fn default() -> Self {
        BackendState {
            input_file_path: String::new(),
            output_file_path: "assets/out/output.wav".to_string(),
            choosing_input_file: false,
            choosing_output_file: false,
            is_processing: false,
            update_spectrogram: false,
            progress: 0.0,
            chunk_duration: 0.0,
            most_prominent_frequencies: 100.0,
            lowpass_cutoff: 20000.0,
            highpass_cutoff: 0.0,
            scramble_amplitudes: false,
            output_gain: 0.0,
        }
    }
}