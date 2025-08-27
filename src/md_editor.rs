use std::sync::Arc;
use egui::{text::LayoutJob, Color32, FontId, TextFormat, Ui};

fn colors() -> (Color32, Color32, Color32, Color32, Color32) {
    // (heading, bold, italic, code_bg, link/tag)
    (
        Color32::from_rgb(0x0A, 0xE9, 0x8A), // verde aurora
        Color32::from_rgb(0xEE, 0xEE, 0xEE), // bold
        Color32::from_rgb(0xCC, 0xCC, 0xCC), // italic
        Color32::from_rgb(0x18, 0x25, 0x3A), // bg code
        Color32::from_rgb(0x6E, 0xE7, 0xF9), // links/tags
    )
}

/// Converte Markdown leve -> Galley para o TextEdit::layouter
pub fn markdown_galley(ui: &Ui, text: &str, wrap_width: f32) -> Arc<egui::Galley> {
    use regex::Regex;

    let (col_h, col_b, col_i, col_code_bg, col_link) = colors();

    // Formatos base
    let fmt_body = TextFormat {
        font_id: FontId::proportional(16.0),
        color: Color32::from_gray(220),
        ..Default::default()
    };
    let mut fmt_code = TextFormat {
        font_id: FontId::monospace(16.0),
        color: Color32::from_gray(220),
        ..Default::default()
    };
    fmt_code.background = col_code_bg;

    // Regex
    let re_heading = Regex::new(r"^(#{1,6})\s+(.*)$").unwrap();
    let re_bold = Regex::new(r"\*\*([^*]+)\*\*").unwrap();
    let re_italic = Regex::new(r"\*([^*\n]+)\*").unwrap();
    let re_code_inline = Regex::new(r"`([^`]+)`").unwrap();
    let re_wikilink = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    let re_tag = Regex::new(r"(^|\s)#([A-Za-z0-9_\-/]+)").unwrap();

    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;

    let mut in_fence = false;

    for line in text.split_inclusive('\n') {
        let line_no_nl = line.strip_suffix('\n').unwrap_or(line);

        // Cercas ``` (liga/desliga bloco)
        if line_no_nl.starts_with("```") {
            in_fence = !in_fence;
            job.append(line, 0.0, fmt_code.clone());
            continue;
        }

        if in_fence {
            job.append(line, 0.0, fmt_code.clone());
            continue;
        }

        // Headings
        if let Some(cap) = re_heading.captures(line_no_nl) {
            let level = cap.get(1).unwrap().as_str().len();
            let text = cap.get(2).unwrap().as_str();
            let size = match level {
                1 => 28.0,
                2 => 24.0,
                3 => 20.0,
                4 => 18.0,
                _ => 16.0,
            };
            let fmt_h = TextFormat {
                font_id: FontId::proportional(size),
                color: col_h,
                ..Default::default()
            };
            job.append(text, 0.0, fmt_h);
            job.append("\n", 0.0, fmt_body.clone());
            continue;
        }

        // Inline por etapas no restante da linha
        let mut rest = line.to_string(); // mantém \n se houver
        // ordem: code -> bold -> italic -> wikilink -> tag
        // vamos consumir da esquerda p/ direita
        while !rest.is_empty() {
            let mut best_start = usize::MAX;
            let mut best_end = 0usize;
            let mut kind = 999usize;

            for (k, re) in [
                (0usize, &re_code_inline),
                (1, &re_bold),
                (2, &re_italic),
                (3, &re_wikilink),
                (4, &re_tag),
            ] {
                if let Some(m) = re.find(&rest) {
                    if m.start() < best_start {
                        best_start = m.start();
                        best_end = m.end();
                        kind = k;
                    }
                }
            }

            if best_start == usize::MAX {
                // nada mais encontrado
                job.append(&rest, 0.0, fmt_body.clone());
                break;
            }

            // antes do match
            if best_start > 0 {
                job.append(&rest[..best_start], 0.0, fmt_body.clone());
            }

            let token = &rest[best_start..best_end];
            match kind {
                0 => {
                    // `code`
                    let inner = token.trim_matches('`');
                    job.append(inner, 0.0, fmt_code.clone());
                }
                1 => {
                    // **bold**
                    let inner = &token[2..token.len() - 2];
                    let mut f = fmt_body.clone();
                    f.color = col_b;
                    //f.strong = true;
                    job.append(inner, 0.0, f);
                }
                2 => {
                    // *italic*
                    let inner = &token[1..token.len() - 1];
                    let mut f = fmt_body.clone();
                    f.color = col_i;
                    f.italics = true;
                    job.append(inner, 0.0, f);
                }
                3 => {
                    // [[wikilink]]
                    let inner = &token[2..token.len() - 2];
                    let mut f = fmt_body.clone();
                    f.color = col_link;
                    job.append(inner, 0.0, f);
                }
                _ => {
                    // #tag (mantém o #)
                    let mut f = fmt_body.clone();
                    f.color = col_link;
                    job.append(token, 0.0, f);
                }
            }

            rest = rest[best_end..].to_string();
        }
    }

    // Converte LayoutJob -> Galley
    ui.fonts(|f| f.layout_job(job))
}
