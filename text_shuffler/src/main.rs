use std::io::Write;
use eframe::egui;
use rand::seq::SliceRandom;

fn shuffle_text(text: &str) -> String {
    let mut rng = rand::rng();

    text.split('\n')
        .map(|line| {
            let mut letters: Vec<char> = line.chars().filter(|c| c.is_alphanumeric()).collect();

            letters.shuffle(&mut rng);

            let mut letter_iter = letters.into_iter();
            line.chars()
                .map(|c| {
                    if c.is_alphanumeric() {
                        letter_iter.next().unwrap_or(c)
                    } else {
                        c
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Default)]
struct TextShufflerApp {
    input: String,
    output: String,
    copied: bool,
    exported: bool,
}

impl eframe::App for TextShufflerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("Enter text to shuffle:");

            let available_height = ui.available_height();
            let button_and_spacing_height = 44.0;
            let pane_height = ((available_height - button_and_spacing_height) / 2.0).max(60.0);

            egui::ScrollArea::vertical()
                .id_salt("input_scroll")
                .max_height(pane_height)
                .show(ui, |ui| {
                    ui.add_sized(
                        [ui.available_width(), pane_height],
                        egui::TextEdit::multiline(&mut self.input),
                    );
                });

            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("output_scroll")
                .max_height(pane_height)
                .show(ui, |ui| {
                    ui.add_sized(
                        [ui.available_width(), pane_height],
                        egui::TextEdit::multiline(&mut self.output),
                    );
                });

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                let shuffle_text_width = 120.0;
                let shuffle_files_width = 120.0;
                let copy_width = 120.0;
                let export_width = 120.0;
                let spacing = ui.spacing().item_spacing.x;
                let total_width = shuffle_text_width + spacing + shuffle_files_width + spacing + copy_width + spacing + export_width;
                let offset = ((ui.available_width() - total_width) / 2.0).max(0.0);
                ui.add_space(offset);

                if ui
                    .add_sized([shuffle_text_width, 28.0], egui::Button::new("Shuffle Text"))
                    .clicked()
                {
                    self.output = shuffle_text(&self.input);
                    self.copied = false;
                    self.exported = false;
                }

                if ui.add_sized([shuffle_files_width, 28.0], egui::Button::new("Shuffle Files"))
                    .clicked()
                {
                    let file_dialog = rfd::FileDialog::new()
                        .set_directory(".")
                        .pick_files();

                    if let Some(files) = file_dialog {
                        let export_dir = std::path::Path::new("./export");
                        if !export_dir.exists() {
                            std::fs::create_dir(export_dir).expect("Failed to create export directory");
                        }
                        for file_path in files {
                            if let Ok(content) = std::fs::read_to_string(&file_path) {
                                let shuffled_content = shuffle_text(&content);
                                let output_filename = format!(
                                    "{}_shuffled",
                                    file_path
                                    .with_extension("")
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string()
                                );
                                println!("BONJOUR: {}", output_filename.to_string());
                                let output_path = export_dir.join(output_filename).with_extension("csv");
                                let mut output_file = std::fs::File::create(&output_path)
                                    .expect("Failed to create output file");
                                writeln!(output_file, "{}", shuffled_content)
                                    .expect("Failed to write to output file");
                            }
                        }
                    }
                }

                let copy_label = if self.copied { "Copied!" } else { "Copy Output" };
                if ui
                    .add_sized([copy_width, 28.0], egui::Button::new(copy_label))
                    .clicked()
                {
                    ui.ctx().copy_text(self.output.clone());
                    self.copied = true;
                }

                let export_label = if self.exported { "Exported!" } else { "Export Output" };
                if ui.add_sized([export_width, 28.0], egui::Button::new(export_label))
                    .clicked()
                {
                    let export_path = std::path::Path::new("export.csv");
                    let mut file = std::fs::File::create(export_path).expect("Failed to create file");
                    writeln!(file, "{}", self.output).expect("Failed to write to file");
                    self.exported = true;
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([600.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Text Shuffler",
        options,
        Box::new(|_cc| Ok(Box::new(TextShufflerApp::default()))),
    )
}
