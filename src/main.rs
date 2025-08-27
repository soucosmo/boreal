mod app;
mod markdown;
mod vault;
mod theme;
mod search;
mod slugify;
mod md_editor;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Boreal",
        native_options,
        Box::new(|_cc| Box::<app::BorealApp>::default()),
    )
}