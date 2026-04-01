// src/storage/relation.rs

use super::disk;
use super::page::Page;

pub struct Relation {
    pub name: String,
    pub path: String,
}

impl Relation {
    pub fn new(name: &str, path: &str) -> Self {
        Self {
            name: name.to_string(),
            path: path.to_string(),
        }
    }

    pub fn read_page(&self, page_id: u64) -> std::io::Result<Page> {
        disk::read_page(&self.path, page_id)
    }

    pub fn write_page(&self, page_id: u64, page: &Page) -> std::io::Result<()> {
        disk::write_page(&self.path, page_id, page)
    }
}
