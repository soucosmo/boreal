use anyhow::{Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet}, fs, path::{Path, PathBuf}};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FrontMatter {
    pub title: Option<String>,
    pub tags: Option<Vec<String>>, // #tag -> armazenadas sem '#'
}

#[derive(Debug, Clone)]
pub struct NoteMeta {
    pub path: PathBuf,
    pub title: String,
    pub tags: BTreeSet<String>,
    pub links_to: BTreeSet<String>, // títulos/nomes de destino de [[wikilinks]]
}

#[derive(Debug)]
pub struct Vault {
    pub root: PathBuf,
    pub notes: BTreeMap<String, NoteMeta>, // chave: slug/nome base sem extensão
}

impl Vault {
    pub fn open<P: AsRef<Path>>(root: P) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        anyhow::ensure!(root.is_dir(), "Vault precisa ser uma pasta");
        let mut v = Self { root, notes: BTreeMap::new() };
        v.rescan()?;
        Ok(v)
    }

    pub fn rescan(&mut self) -> Result<()> {
        self.notes.clear();
        for entry in WalkDir::new(&self.root).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let path = entry.into_path();
                if path.extension().and_then(|s| s.to_str()) == Some("md") {
                    let content = fs::read_to_string(&path)?;
                    let (fm, body) = split_front_matter(&content);
                    let title = fm.title.clone().unwrap_or_else(|| infer_title(&path, &body));
                    let tags = extract_tags(&body);
                    let links_to = extract_wikilinks(&body);
                    let key = slug_from_path(&path);
                    self.notes.insert(key, NoteMeta { path, title, tags, links_to });
                }
            }
        }
        Ok(())
    }

    pub fn read(&self, key: &str) -> Result<String> {
        let note = self.notes.get(key).context("nota não encontrada")?;
        Ok(std::fs::read_to_string(&note.path)?)
    }

    pub fn write(&mut self, key: &str, content: &str) -> Result<()> {
        let note = self.notes.get(key).context("nota não encontrada")?;
        std::fs::write(&note.path, content)?;
        Ok(())
    }

    pub fn create(&mut self, rel: &str, content: &str) -> Result<String> {
        let mut path = self.root.join(rel);
        if path.extension().is_none() { path.set_extension("md"); }
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
        std::fs::write(&path, content)?;
        let key = slug_from_path(&path);
        self.rescan()?;
        Ok(key)
    }

    pub fn delete(&mut self, key: &str) -> Result<()> {
        let note = self.notes.get(key).context("nota não encontrada")?;
        fs::remove_file(&note.path)?;
        self.rescan()?;
        Ok(())
    }

    pub fn backlinks_of(&self, key: &str) -> Vec<String> {
        let mut res = vec![];
        for (k, meta) in &self.notes {
            if meta.links_to.contains(key) { res.push(k.clone()); }
        }
        res
    }
}

fn slug_from_path(path: &Path) -> String {
    path.strip_prefix(path.ancestors().last().unwrap_or(Path::new("/"))).unwrap_or(path)
        .file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string()
}

fn split_front_matter(content: &str) -> (FrontMatter, String) {
    let triple = "---";
    let mut fm = FrontMatter::default();
    if content.starts_with(triple) {
        if let Some(end) = content[3..].find(triple) {
            let end_idx = 3 + end;
            let yaml = &content[3..end_idx];
            if let Ok(parsed) = serde_yaml::from_str::<FrontMatter>(yaml) { fm = parsed; }
            let body = content[end_idx + 3..].trim_start().to_string();
            return (fm, body);
        }
    }
    (fm, content.to_string())
}

fn infer_title(path: &Path, body: &str) -> String {
    for line in body.lines() {
        let t = line.trim();
        if t.starts_with('#') { return t.trim_start_matches('#').trim().to_string(); }
    }
    path.file_stem().and_then(|s| s.to_str()).unwrap_or("sem-titulo").to_string()
}

fn extract_tags(body: &str) -> BTreeSet<String> {
    let re = Regex::new(r"(^|\s)#([A-Za-z0-9_\-/]+)").unwrap();
    re.captures_iter(body).map(|c| c[2].to_string()).collect()
}

fn extract_wikilinks(body: &str) -> BTreeSet<String> {
    let re = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    re.captures_iter(body).map(|c| c[1].trim().to_string()).collect()
}