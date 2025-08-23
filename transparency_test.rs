use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([300.0, 200.0])
            .with_title("Transparency Test")
            .with_transparent(true)
            .with_decorations(false),
        ..Default::default()
    };

    eframe::run_native(
        "Transparency Test",
        options,
        Box::new(|_cc| {
            Ok(Box::new(TransparencyTestApp))
        }),
    )
}

struct TransparencyTestApp;

impl eframe::App for TransparencyTestApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Set transparent visuals
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = egui::Color32::TRANSPARENT;
        visuals.panel_fill = egui::Color32::TRANSPARENT;
        visuals.extreme_bg_color = egui::Color32::TRANSPARENT;
        visuals.faint_bg_color = egui::Color32::TRANSPARENT;
        ctx.set_visuals(visuals);

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                // Just a simple test with a semi-transparent button
                let frame = egui::Frame::none()
                    .fill(egui::Color32::from_rgba_premultiplied(100, 100, 100, 150))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(20.0));
                
                frame.show(ui, |ui| {
                    ui.heading("Transparency Test");
                    ui.label("If you can see your desktop behind this, transparency works!");
                    if ui.button("Close").clicked() {
                        std::process::exit(0);
                    }
                });
            });
    }
}
