use egui::Ui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

/// Alias para facilitar no app
pub type MdCache = CommonMarkCache;

/// Constrói um cache (simples). Guarde no estado do App.
pub fn new_cache() -> MdCache {
    CommonMarkCache::default()
}

/// Renderiza Markdown usando egui_commonmark
pub fn render_markdown(ui: &mut Ui, cache: &mut MdCache, md: &str) {
    CommonMarkViewer::new("boreal_md_preview").show(ui, cache, md);
}
