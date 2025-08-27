use anyhow::Result;

pub struct SearchIndex;

impl SearchIndex {
    pub fn new() -> Result<Self> { Ok(Self) }
    pub fn rebuild(&mut self) -> Result<()> { Ok(()) }
    pub fn query(&self, _q: &str) -> Vec<String> { vec![] }
}