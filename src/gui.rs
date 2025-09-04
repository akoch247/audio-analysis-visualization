use eframe::egui;
use eframe::egui::{FontId, TextStyle::*, FontFamily::Proportional};
use crate::backend::run_backend;
use crate::state::BackendState;
use egui_extras::install_image_loaders;
use image::ImageFormat;

pub fn run_gui() {
    eframe::run_native(
        "FFT Processor GUI",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(BackendState::default()))),
    ).expect("Failed to run the GUI");
}

impl eframe::App for BackendState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        install_image_loaders(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            // Styling
            // Make everything bigger
            ui.style_mut().spacing.button_padding = (20.0, 10.0).into();
            ui.style_mut().spacing.slider_width = 300.0;
            // https://github.com/emilk/egui/discussions/1478
            let mut style = (*ctx.style()).clone();
            style.text_styles = [
                (Heading, FontId::new(30.0, Proportional)),
                (Body, FontId::new(18.0, Proportional)),
                (Monospace, FontId::new(14.0, Proportional)),
                (Button, FontId::new(14.0, Proportional)),
                (Small, FontId::new(10.0, Proportional)),
            ]
            .into();
            ctx.set_style(style);
            // Actual UI
            ui.heading("Fourier Transform Audio Program");

            ui.horizontal(|ui| {
                ui.label("File:");
                ui.label(self.input_file_path.clone());
                if ui.button("Choose File").clicked() {
                    self.choosing_input_file = true;
                }
            });

            if self.choosing_input_file {
                match tinyfiledialogs::open_file_dialog("Open File", "", None) {
                    Some(file) => self.input_file_path = file,
                    None => self.input_file_path = "".to_string(),
                }
                self.choosing_input_file = false;
            }

            if ui.add_enabled(!self.input_file_path.is_empty(), egui::Button::new("Process File")).clicked() {
                println!("Processing file: {}", self.input_file_path);
                run_backend(self.clone());

                self.is_processing = true;
                self.progress = 0.0;
            }

            // How the fourier transform is calculated
            // Chunk Duration
            ui.add(egui::Slider::new(&mut self.chunk_duration, 0.0..=5.0).text("Chunk Duration (s)"));
            // Most Prominent Frequencies
            ui.add(egui::Slider::new(&mut self.most_prominent_frequencies, 0.025..=100.0).text("Include most prominent frequencies (%)").logarithmic(true));
            // Lowpass Cutoff
            ui.add(egui::Slider::new(&mut self.lowpass_cutoff, 20.0..=20000.0).text("Lowpass Cutoff (Hz)").logarithmic(true));
            // Highpass Cutoff
            ui.add(egui::Slider::new(&mut self.highpass_cutoff, 20.0..=20000.0).text("Highpass Cutoff (Hz)").logarithmic(true));
            // Scramble Amplitudes
            ui.checkbox(&mut self.scramble_amplitudes, "Scramble Amplitudes");
            // Output Gain
            ui.add(egui::Slider::new(&mut self.output_gain, -12.0..=30.0).text("Output Gain (dB)"));

            // Adding the progress bar
            if self.is_processing { 
                ui.add(egui::ProgressBar::new(self.progress).show_percentage());
                //Only gets displayed when the file is being processed
                if self.progress < 1.0 {
                    self.progress += 0.01;
                    self.update_spectrogram = false;
                } else {
                    self.is_processing = false;
                    println!("Processing complete!");
                    println!("Output file: {}", self.progress);
                    self.update_spectrogram = true;
                }
	        }

            // Export file
            if ui.add_enabled(self.progress >= 1.0, egui::Button::new("Export Audio")).clicked() {
                println!("Exporting file: {}", self.output_file_path);
                match tinyfiledialogs::save_file_dialog("Save Audio", "output.wav") {
                    Some(file) => self.output_file_path = file,
                    None => self.output_file_path = "".to_string(),
                }
                self.choosing_output_file = false;
            }
            if self.update_spectrogram {
                update_image(ctx, ui);
            }
            
        });

        // Updating the progress bar as needed
        if self.is_processing {
            ctx.request_repaint();
        }
    }
    
}

// Update the spectrogram image generated from the backend
fn update_image(ctx: &egui::Context, ui: &mut egui::Ui) {
    let img_path = "./assets/out/spectrogram.png";

    let image_data = std::fs::read(img_path).expect("Failed to read image");
    let img = image::load_from_memory_with_format(&image_data, ImageFormat::Png).expect("Failed to decode image");

    let rgba = img.to_rgba8();
    let width = img.width();
    let height = img.height();
    let color_image = egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);

    let texture_id = ctx.load_texture("spectrogram_image", color_image, Default::default());
    ui.image(&texture_id);
}