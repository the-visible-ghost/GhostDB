// src/main.rs

#![allow(dead_code)]

mod access;
mod include;
mod storage;

use crate::storage::{page::Page, relation::Relation};

fn main() -> std::io::Result<()> {
    let rel = Relation::new("users", "testing/data/users.tbl");

    let mut page = Page::new();
    page.data[0..4].copy_from_slice(&[1, 2, 3, 4]);

    rel.write_page(0, &page)?;

    let read_page = rel.read_page(0)?;
    assert_eq!(&read_page.data[0..4], &[1, 2, 3, 4]);

    Ok(())
}
