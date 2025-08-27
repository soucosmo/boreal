use anyhow::Result;
use egui::{self, Align, Layout, TextEdit, Key, Modifiers};
use std::path::PathBuf;
use crate::{
    markdown::{new_cache, render_markdown, MdCache},
    theme::BorealTheme,
    vault::Vault,
    slugify::slugify,
};

pub struct BorealApp {
    vault: Option<Vault>,
    current_key: Option<String>,
    current_buffer: String,
    status: String,
    md_cache: MdCache, 
    new_note_name: String,
    untitled_counter: u32,
}

impl Default for BorealApp {
    fn default() -> Self {
        Self {
            vault: None,
            current_key: None,
            current_buffer: String::new(),
            status: String::new(),
            md_cache: new_cache(),
            new_note_name: String::new(),
            untitled_counter: 1,
        }
    }
}

impl BorealApp {
    pub fn open_vault(&mut self, dir: PathBuf) {
        match Vault::open(dir) {
            Ok(v) => { self.status = "Vault aberto".into(); self.vault = Some(v); }
            Err(e) => { self.status = format!("Erro: {e}"); }
        }
    }

    fn create_note(&mut self, name: &str) {
        if let Some(vault) = &mut self.vault {
            let slug = slugify(name);
            let content = format!("# {}\n\n", name.trim());
            match vault.create(&slug, &content) {
                Ok(key) => {
                    self.status = format!("Nota criada: {}", name.trim());
                    self.current_key = Some(key.clone());
                    if let Ok(c) = vault.read(&key) {
                        self.current_buffer = c;
                    }
                }
                Err(e) => {
                    self.status = format!("Falha ao criar nota: {e}");
                }
            }
        } else {
            self.status = "Abra um vault antes de criar notas".into();
        }
    }
}

impl eframe::App for BorealApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(BorealTheme::visuals());

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Abrir Vault").clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() { self.open_vault(dir); }
                }

                // criação rápida
                let resp = ui.add(
                    TextEdit::singleline(&mut self.new_note_name)
                        .hint_text("Nova nota (ex.: Ideias do projeto)")
                        .desired_width(220.0)
                );
                let pressed_enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("+ Criar").clicked() || pressed_enter {
                    let name = if self.new_note_name.trim().is_empty() {
                        format!("Sem título {}", self.untitled_counter)
                    } else { self.new_note_name.trim().to_string() };
                    self.create_note(&name);
                    self.new_note_name.clear();
                    self.untitled_counter += 1;
                }

                ui.separator();
                ui.label(&self.status);
            });

            // atalho Ctrl/Cmd+N
            let want_new = ctx.input(|i| {
                let m = i.modifiers;
                i.key_pressed(egui::Key::N) && (m.command_only() || (m.ctrl && !m.shift && !m.alt && !m.mac_cmd))
            });
            if want_new {
                let name = format!("Sem título {}", self.untitled_counter);
                self.create_note(&name);
                self.untitled_counter += 1;
            }
        });


        egui::SidePanel::left("sidebar").resizable(true).show(ctx, |ui| {
            ui.heading("Notas");
            if let Some(vault) = &mut self.vault {
                for (ref key, ref meta) in vault.notes.clone() {
                    let selected = self.current_key.as_deref() == Some(key);
                    let resp = ui.selectable_label(selected, &meta.title);

                    // clique normal para abrir
                    if resp.clicked() {
                        if let Ok(c) = vault.read(key) {
                            self.current_key = Some(key.clone());
                            self.current_buffer = c;
                        }
                    }

                    // menu de contexto (botão direito)
                    resp.context_menu(|ui| {
                        if ui.button("Excluir nota").clicked() {
                            if let Some(cur) = self.current_key.clone() {
                                if cur == *key { self.current_key = None; self.current_buffer.clear(); }
                            }
                            if let Err(e) = vault.delete(key) {
                                self.status = format!("Falha ao excluir: {e}");
                            } else {
                                self.status = "Nota excluída".into();
                            }
                            ui.close_menu();
                        }
                    });
                }
            } else {
                ui.weak("Nenhum vault aberto");
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.current_key.is_none() {
                ui.centered_and_justified(|ui| ui.label("Selecione ou crie uma nota"));
                return;
            }

            // Editor de texto (ocupa parte da altura visível)
            let edit_height = ui.available_height() * 0.45; // ~45% editor, ~55% preview
            egui::ScrollArea::vertical()
                .max_height(edit_height)
                .show(ui, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut self.current_buffer)
                            .code_editor()
                            .lock_focus(true)
                            .desired_rows(12)
                    );
                });

            // Linha de separação
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // Preview ao vivo (re-render a cada frame)
            egui::ScrollArea::vertical().show(ui, |ui| {
                render_markdown(ui, &mut self.md_cache, &self.current_buffer);
            });
        });


        egui::TopBottomPanel::bottom("bottom").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Salvar").clicked() {
                    if let (Some(vault), Some(key)) = (&mut self.vault, &self.current_key) {
                        if let Err(e) = vault.write(key, &self.current_buffer) {
                            self.status = format!("Falha ao salvar: {e}");
                        } else {
                            self.status = "Salvo".into();
                        }
                    }
                }
                if let (Some(vault), Some(key)) = (&self.vault, &self.current_key) {
                    let backlinks = vault.backlinks_of(key);
                    if !backlinks.is_empty() { ui.label(format!("Backlinks: {}", backlinks.join(", "))); }
                }
            });
        });
    }
}