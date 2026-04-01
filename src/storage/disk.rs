// src/storage/disk.rs

use super::page::{PAGE_SIZE, Page};
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};

#[inline]
pub fn page_offset(page_id: u64) -> u64 {
    page_id * PAGE_SIZE as u64
}

pub fn read_page(path: &str, page_id: u64) -> std::io::Result<Page> {
    let mut file = OpenOptions::new().read(true).open(path)?;

    let offset = page_offset(page_id);
    let file_len = file.metadata()?.len();

    let mut page = Page::new();

    if offset >= file_len {
        return Ok(page);
    }

    file.seek(SeekFrom::Start(offset))?;

    let mut bytes_read = 0;
    while bytes_read < PAGE_SIZE {
        let n = file.read(&mut page.data[bytes_read..])?;

        if n == 0 {
            break;
        }
        bytes_read += n;
    }

    Ok(page)
}

pub fn write_page(path: &str, page_id: u64, page: &Page) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;

    let offset = page_offset(page_id);

    file.seek(SeekFrom::Start(offset))?;
    file.write_all(&page.data)?;

    file.sync_data()?;

    Ok(())
}
