use std::sync::Arc;
use egui::{text::LayoutJob, Color32, FontId, TextFormat, Ui};

fn colors() -> (Color32, Color32, Color32, Color32, Color32, Color32) {
    // (heading, bold, italic, code_bg, link/tag, marker_dim)
    (
        Color32::from_rgb(0x0A, 0xE9, 0x8A), // heading
        Color32::from_rgb(0xEE, 0xEE, 0xEE), // bold
        Color32::from_rgb(0xCC, 0xCC, 0xCC), // italic
        Color32::from_rgb(0x18, 0x25, 0x3A), // code bg
        Color32::from_rgb(0x6E, 0xE7, 0xF9), // links/tags
        Color32::from_gray(140),             // marker (dim)
    )
}

/// Converte Markdown leve -> Galley para TextEdit::layouter preservando TODO o texto
pub fn markdown_galley(ui: &Ui, text: &str, wrap_width: f32) -> Arc<egui::Galley> {
    use regex::Regex;

    let (col_h, col_b, col_i, col_code_bg, col_link, col_marker) = colors();

    // formatos base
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

    let mut fmt_marker = fmt_body.clone();
    fmt_marker.color = col_marker;

    // regex
    let re_heading = Regex::new(r"^(#{1,6})(\s*)(.*)$").unwrap();
    let re_bold    = Regex::new(r"\*\*([^*\n]+)\*\*").unwrap();
    let re_italic  = Regex::new(r"\*([^*\n]+)\*").unwrap(); // sem lookaround
    let re_code    = Regex::new(r"`([^`\n]+)`").unwrap();
    let re_wiki    = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    let re_tag     = Regex::new(r"(^|\s)#([A-Za-z0-9_\-/]+)").unwrap();

    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;

    let mut in_fence = false;

    for line in text.split_inclusive('\n') {
        let line_no_nl = line.strip_suffix('\n').unwrap_or(line);

        // cercas ```
        if line_no_nl.starts_with("```") {
            in_fence = !in_fence;
            // mostra a linha inteira como code (inclui os backticks!)
            job.append(line, 0.0, fmt_code.clone());
            continue;
        }

        if in_fence {
            job.append(line, 0.0, fmt_code.clone());
            continue;
        }

        // headings preservando marcadores
        if let Some(cap) = re_heading.captures(line_no_nl) {
            let hashes = cap.get(1).unwrap().as_str();
            let spaces = cap.get(2).map(|m| m.as_str()).unwrap_or("");
            let text   = cap.get(3).map(|m| m.as_str()).unwrap_or("");

            // marcadores "## "
            job.append(hashes, 0.0, fmt_marker.clone());
            job.append(spaces, 0.0, fmt_marker.clone());

            // texto do título
            let size = match hashes.len() {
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

            // quebra (se houver)
            if line.ends_with('\n') { job.append("\n", 0.0, fmt_body.clone()); }
            continue;
        }

        // processamento inline preservando marcadores
        let mut idx = 0usize;
        while idx < line.len() {
            // escolha o primeiro match à direita
            let slice = &line[idx..];
            let mut best = None::<(usize, usize, u8, Vec<(usize, usize)>)>; // (start,end,kind,inner_ranges)
            // kind: 0=code,1=bold,2=italic,3=wiki,4=tag
            for (kind, re) in [
                (0u8, &re_code),
                (1, &re_bold),
                (2, &re_italic),
                (3, &re_wiki),
                (4, &re_tag),
            ] {
                if let Some(m) = re.find(slice) {
                    let (s, e) = (m.start(), m.end());
                    let inner = match kind {
                        0 => vec![(s+1, e-1)],          // `...`
                        1 => vec![(s+2, e-2)],          // **...**
                        2 => vec![(s+1, e-1)],          // *...*
                        3 => vec![(s+2, e-2)],          // [[...]]
                        4 => vec![(s, e)],              // #tag (tudo colorido)
                        _ => vec![],
                    };
                    let cand = (s, e, kind, inner);
                    if best.as_ref().map(|b| s < b.0).unwrap_or(true) {
                        best = Some(cand);
                    }

                }
            }

            if let Some((s, e, kind, inner)) = best {
                // texto antes do token
                if s > 0 {
                    job.append(&slice[..s], 0.0, fmt_body.clone());
                }
                let token = &slice[s..e];

                match kind {
                    0 => {
                        // `code` -> preserva backticks, colore interior com bg
                        job.append(&token[0..1], 0.0, fmt_marker.clone());          // `
                        job.append(&token[1..token.len()-1], 0.0, fmt_code.clone()); // conteúdo
                        job.append(&token[token.len()-1..], 0.0, fmt_marker.clone()); // `
                    }
                    1 => {
                        // **bold** -> preserva **
                        job.append(&token[0..2], 0.0, fmt_marker.clone());            // **
                        let mut f = fmt_body.clone(); f.color = col_b;// f.strong = true;
                        job.append(&token[2..token.len()-2], 0.0, f);                 // conteúdo
                        job.append(&token[token.len()-2..], 0.0, fmt_marker.clone()); // **
                    }
                    2 => {
                        // *italic* -> preserva *
                        job.append(&token[0..1], 0.0, fmt_marker.clone());            // *
                        let mut f = fmt_body.clone(); f.color = col_i; f.italics = true;
                        job.append(&token[1..token.len()-1], 0.0, f);                 // conteúdo
                        job.append(&token[token.len()-1..], 0.0, fmt_marker.clone()); // *
                    }
                    3 => {
                        // [[wikilink]] -> preserva [[ ]]
                        job.append(&token[0..2], 0.0, fmt_marker.clone());            // [[
                        let mut f = fmt_body.clone(); f.color = col_link;
                        job.append(&token[2..token.len()-2], 0.0, f);                 // conteúdo
                        job.append(&token[token.len()-2..], 0.0, fmt_marker.clone()); // ]]
                    }
                    _ => {
                        // #tag -> tudo em destaque
                        let mut f = fmt_body.clone(); f.color = col_link;
                        job.append(token, 0.0, f);
                    }
                }

                idx += e;
            } else {
                // resto da linha
                job.append(slice, 0.0, fmt_body.clone());
                break;
            }
        }
    }

    ui.fonts(|f| f.layout_job(job))
}
