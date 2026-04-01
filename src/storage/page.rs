// src/storage/page.rs

use std::mem::size_of;

use bytemuck::{Pod, Zeroable};

pub const PAGE_SIZE: usize = 8192;

pub const PD_HAS_FREE_LINES: u16 = 0x0001;
pub const PD_PAGE_FULL: u16 = 0x0002;
pub const PD_ALL_VISIBLE: u16 = 0x0004;

pub const PD_VALID_FLAG_BITS: u16 = 0x0007;

pub const PD_PAGE_LAYOUT_VERSION: u16 = 4;
pub const PD_DATA_CHECKSUM_VERSION: u16 = 1;

type OffsetNumber = u16;
type LocationIndex = u16;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PageHeaderData {
    lsn: u64,               // Log Sequence Number
    checksum: u16,          // Page Checksum
    flags: u16,             // Flag Bits
    lower: LocationIndex,   // Start of free space
    upper: LocationIndex,   // End of free space
    special: LocationIndex, // Start of Special Space
    pagesize_version: u16,  // Packed Size + Version
    prune_xid: u32,         // Oldest Prunable XID
}
pub const PAGE_HEADER_DATA_SIZE: usize = size_of::<PageHeaderData>();

pub struct LinePointer {
    // Just an abstraction ...
    pub offset: u16, // Byte offset from start of the page to tuple's data
    pub flags: u8,   // State of this LP, 0 = Unused, 1 = Normal, 2 = Redirect, 3 = Dead
    pub length: u16, // Byte length of the tuple
}

#[repr(align(8))]
pub struct Page {
    pub data: [u8; PAGE_SIZE],
}

impl Page {
    pub fn new() -> Self {
        Self {
            data: [0u8; PAGE_SIZE],
        }
    }

    pub fn init(&mut self, page_size: usize, special_size: usize) {
        assert_eq!(page_size, PAGE_SIZE);
        assert!(page_size > special_size + PAGE_HEADER_DATA_SIZE);
        let header = self.header_mut();
        header.flags = 0;
        header.lower = PAGE_HEADER_DATA_SIZE as u16;
        header.upper = (page_size - special_size) as u16;
        header.special = header.upper;
    }

    #[inline]
    pub fn header(&self) -> &PageHeaderData {
        bytemuck::from_bytes(&self.data[..size_of::<PageHeaderData>()])
    }

    #[inline]
    pub fn header_mut(&mut self) -> &mut PageHeaderData {
        bytemuck::from_bytes_mut(&mut self.data[..size_of::<PageHeaderData>()])
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.header().lower <= PAGE_HEADER_DATA_SIZE as u16
    }

    #[inline]
    pub fn is_new(&self) -> bool {
        self.header().upper == 0
    }

    #[inline]
    pub fn size(&self) -> usize {
        (self.header().pagesize_version & 0xFF00) as usize
    }

    #[inline]
    pub fn layout_version(&self) -> u8 {
        (self.header().pagesize_version & 0x00FF) as u8
    }

    #[inline]
    pub fn set_size_and_version(&mut self, size: usize, version: u8) {
        assert_eq!(size & 0xFF00, size);
        assert_eq!(version & 0x00FF, version); // this operation has no effect ?
        self.header_mut().pagesize_version = size as u16 | version as u16;
    }

    #[inline]
    pub fn special_size(&self) -> u16 {
        self.size() as u16 - self.header().special
    }

    #[inline]
    pub fn validate_special_pointer(&self) {
        let header = self.header();
        assert!(header.special <= PAGE_SIZE as u16);
        assert!(header.special >= PAGE_HEADER_DATA_SIZE as u16);
    }

    #[inline]
    pub fn has_free_line_pointers(&self) -> bool {
        self.header().flags & PD_HAS_FREE_LINES != 0
    }

    #[inline]
    pub fn set_has_free_line_pointers(&mut self) {
        self.header_mut().flags |= PD_HAS_FREE_LINES;
    }

    #[inline]
    pub fn clear_has_free_line_pointers(&mut self) {
        self.header_mut().flags &= !PD_HAS_FREE_LINES;
    }

    #[inline]
    pub fn is_full(&self) -> bool {
        self.header().flags & PD_PAGE_FULL != 0
    }

    #[inline]
    pub fn set_full(&mut self) {
        self.header_mut().flags |= PD_PAGE_FULL
    }

    #[inline]
    pub fn clear_full(&mut self) {
        self.header_mut().flags &= !PD_PAGE_FULL
    }

    #[inline]
    pub fn is_all_visible(&self) -> bool {
        self.header().flags & PD_ALL_VISIBLE != 0
    }

    #[inline]
    pub fn set_all_visible(&mut self) {
        self.header_mut().flags |= PD_ALL_VISIBLE
    }

    #[inline]
    pub fn clear_all_visible(&mut self) {
        self.header_mut().flags &= !PD_ALL_VISIBLE
    }
}
