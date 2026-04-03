// src/storage/page.rs

use super::itemid::ItemId;
use super::offset::{OffsetNumber, OffsetNumberExt};
use crate::access::transam::INVALID_TRANSACTION_ID;
use crate::access::xlog::{XLogRecPtr, XLogRecPtrExt};
use crate::include::c::*;
use crate::storage::itemid::ItemIdExt;

use std::mem::size_of;

use bytemuck::{Pod, Zeroable};

/// A ghost disk page is an abstraction layered on top of a ghost
/// disk block (which is simply a unit of i/o, see block.rs).
///
/// specifically, which a disk block can be unformatted, a ghost
/// disk pace is always a slotted page of the form:
/// https://github.com/postgres/postgres/blob/master/src/include/storage/bufpage.h#L31:L44
///
/// a page is full when nothing can be added between lower and upper
///
/// all blocks written out by an access method much be disk pages.
///
/// EXCEPTIONS:
///
/// obviously, a page is not formatted before it is initialized by
/// a call to PageInit.
///
/// NOTES:
///
/// line1..N form an ItemId (line pointer) array. ItemPointers point
/// to a physical block number and a logical offset (line pointer
/// number) within that block/page. Note that OffserNumbers
/// conventionally start at 1, not 0.
///
/// tuple1..N are added "backwards" on the page.  Since an ItemPointer
/// offset is used to access an ItemId entry rather than an actual
/// byte-offset position, tuples can be physically shuffled on a page
/// whenever the need arises.  This indirection also keeps crash recovery
/// relatively simple, because the low-level details of page space
/// management can be controlled by standard buffer page code during
/// logging, and during recovery.
///
/// AM-generic per-page information is kept in PageHeaderData.
///
/// AM-specific per-page data (if any) is kept in the area marked "special
/// space"; each AM has an "opaque" structure defined somewhere that is
/// stored as the page trailer. An access method should always
/// initialized its page with PageInit and then set its own opaque
/// fields.
#[repr(align(8))]
pub struct Page {
    pub data: [u8; PAGE_SIZE],
}

/// location (byte offset) within a page.
///
/// note that this is actually limited to 2^15 because we have limited
/// ItemId.offset and ItemId.length to 15 bits (see itemid.rs)
type LocationIndex = u16;

pub const PAGE_SIZE: usize = 8192;

/// Store the LSN as a single 64-bit value, to allow atomic loads/stores.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct PageXLogRecPtr {
    pub lsn: u64,
}

impl PageXLogRecPtr {
    #[inline]
    pub fn get(&self) -> XLogRecPtr {
        #[cfg(target_endian = "big")]
        {
            self.lsn
        }

        #[cfg(target_endian = "little")]
        {
            self.lsn.rotate_right(32)
        }
    }

    #[inline]
    pub fn set(&mut self, lsn: XLogRecPtr) {
        #[cfg(target_endian = "big")]
        {
            self.lsn = lsn;
        }

        #[cfg(target_endian = "little")]
        {
            self.lsn = lsn.rotate_right(32)
        }
    }
}

/// disk page organization
///
/// space management information generic to any page
///
///     lsn      - identifies xlog record for last change to this page.
///     checksum - page checksum, if set.
///     flags    - flag bits.
///     lower    - offset to start of free space.
///     upper    - offset to end of free space.
///     special  - offset to start of special space.
///     pagesize_version - size in bytes and page layout version number.
///     prune_xid - oldest XID among potentially prunable tuples on page.
///
/// Minimum possible page size is perhaps 64B to fix page header, opqque space
/// and a minimal tuple; of course, in reality you want it much bigger, so
/// the constraint on pagesize mod 256 is not an important restriction.
/// On the high end, we can only support pages upto 32KB because line pointer
/// offset and length are 15-bits.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PageHeaderData {
    /// The LSN is used by the buffer manager to enforce the basic rule of WAL:
    /// "xlog shall be written before data". A dirty buffer cannot be dumped
    /// to disk until xlog has been flushed at least as far as the page's LSN.
    lsn: PageXLogRecPtr,

    /// checksum stores the page checksum, if it has been set for this page;
    /// zero is a valid value for a checksum. If a checksum if not in use then
    /// we leave the field unset.
    checksum: u16,

    /// flags contains the following flag bits.  Undefined bits are initialized
    /// to zero and may be used in the future.
    ///
    /// PD_HAS_FREE_LINES is set if there are any LP_UNUSED line pointers before
    /// lower.  This sould be considered a hint rather than the truth, since
    /// changes to it are not WAL-logged.
    ///
    /// PD_PAGE_FULL is set if an UPDATE doesn't find enough free space in the
    /// page for its new tuple version; this suggests that prune is needed.
    /// Againt, this is jsut a hint.
    flags: u16,

    /// offset to start of free space.
    lower: LocationIndex,

    /// offset to end of free space.
    upper: LocationIndex,

    /// offset to start of special space.
    special: LocationIndex,
    pagesize_version: u16,

    /// prune_xid is a hint field that helpds determine wheather pruning will be
    /// useful.  It is currently unused in index pages.
    prune_xid: TransactionId,
}

/// PD_HAS_FREE_LINES is set if there are any LP_UNUSED line pointers before
/// lower.  This sould be considered a hint rather than the truth, since
/// changes to it are not WAL-logged.
pub const PD_HAS_FREE_LINES: u16 = 0x0001;

/// PD_PAGE_FULL is set if an UPDATE doesn't find enough free space in the
/// page for its new tuple version; this suggests that prune is needed.
/// Againt, this is jsut a hint.
pub const PD_PAGE_FULL: u16 = 0x0002;

/// All tuples on pag are visible to everyone.
pub const PD_ALL_VISIBLE: u16 = 0x0004;

/// OR of all valid flag bits
pub const PD_VALID_FLAG_BITS: u16 = 0x0007;

pub const PD_PAGE_LAYOUT_VERSION: u16 = 4;
pub const PD_DATA_CHECKSUM_VERSION: u16 = 1;

/*
* ----------------------------------------------
*            page support functions
* ----------------------------------------------
*/

pub const PAGE_HEADER_DATA_SIZE: usize = size_of::<PageHeaderData>();

impl Page {
    /// Create a new page (with all 0s)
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
    pub fn linep(&self) -> &[ItemId] {
        let header = self.header();
        let count = (header.lower as usize - PAGE_HEADER_DATA_SIZE) / size_of::<ItemId>();
        bytemuck::cast_slice(&self.data[PAGE_HEADER_DATA_SIZE..PAGE_HEADER_DATA_SIZE + count * 4])
    }

    #[inline]
    pub fn linep_mut(&mut self) -> &mut [ItemId] {
        let header = self.header();
        let count = (header.lower as usize - PAGE_HEADER_DATA_SIZE) / size_of::<ItemId>();
        bytemuck::cast_slice_mut(
            &mut self.data[PAGE_HEADER_DATA_SIZE..PAGE_HEADER_DATA_SIZE + count * 4],
        )
    }

    /*
     * ---------------------------------------------------
     *                page support functions
     * ---------------------------------------------------
     */

    /// returns type iff no itemid has been allocated on the page
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.header().lower <= PAGE_HEADER_DATA_SIZE as u16
    }

    /// returns true iff page has not been initialized (by init)
    #[inline]
    pub fn is_new(&self) -> bool {
        self.header().upper == 0
    }

    /// Return an item identifier of a page
    #[inline]
    pub fn get_item_id(&self, offset_number: OffsetNumber) -> ItemId {
        self.linep()[(offset_number - 1) as usize]
    }

    /// To be used in cases where the page does not contain line pointers.
    #[inline]
    pub fn get_contents(&self) -> &[u8] {
        &self.data[PAGE_HEADER_DATA_SIZE..]
    }

    /*
     * ---------------------------------------------------
     *        functions to access page size info
     * ---------------------------------------------------
     */

    /// Returns the page size of a page.
    ///
    /// this can only be called on a formatted page (unlike
    /// Buffer::page_size, which can be called on an unformatted page).
    /// however, it can be called on a page that is not stored in a buffer.
    #[inline]
    pub fn get_size(&self) -> usize {
        (self.header().pagesize_version & 0xFF00) as usize
    }

    /// Returns the page layout version of a page.
    #[inline]
    pub fn get_layout_version(&self) -> u8 {
        (self.header().pagesize_version & 0x00FF) as u8
    }

    /// Sets the page size and page layout version of a page.
    #[inline]
    pub fn set_size_and_version(&mut self, size: usize, version: u8) {
        assert_eq!(size & 0xFF00, size);
        // assert_eq!(version & 0x00FF, version); // this operation has no effect
        self.header_mut().pagesize_version = size as u16 | version as u16;
    }

    /*
     * ---------------------------------------------------
     *            page special data functions
     * ---------------------------------------------------
     */

    /// Returns size of special space on a page.
    #[inline]
    pub fn get_special_size(&self) -> u16 {
        self.get_size() as u16 - self.header().special
    }

    /// Using assertions, validate that the page special pointer is OK.
    ///
    /// This is intended to catch use of the pointer before page initialization.
    #[inline]
    pub fn validate_special_pointer(&self) {
        let header = self.header();
        assert!(header.special <= PAGE_SIZE as u16);
        assert!(header.special >= PAGE_HEADER_DATA_SIZE as u16);
    }

    /// Returns pointer to special space on a page
    #[inline]
    pub fn get_special_pointer(&self) -> &[u8] {
        self.validate_special_pointer();
        &self.data[self.header().special as usize..]
    }

    /// Retrives an item on the given page.
    ///
    /// Note:
    ///     This does not change the status of any of the resource passed.
    ///     The semantics may change in the future.
    #[inline]
    pub fn get_item(&self, item_id: ItemId) -> &[u8] {
        assert!(item_id.has_storage());
        &self.data[item_id.get_offset() as usize..]
    }

    /// Returns the maximum offset number used by the given page.
    /// Since offset numbers are 1-based, this is also the number
    /// of items on the page.
    ///
    /// NOTE: if the page is not initialized (lower == 0), we much
    /// return zero to ensure sane behaviour
    #[inline]
    pub fn get_max_offset_number(&self) -> OffsetNumber {
        let header = self.header();
        if header.lower <= PAGE_HEADER_DATA_SIZE as u16 {
            0
        } else {
            (header.lower - PAGE_HEADER_DATA_SIZE as u16) / size_of::<ItemId>() as u16
        }
    }

    /*
     * Additional function for access to page headers.
     */

    #[inline]
    pub fn get_lsn(&self) -> XLogRecPtr {
        self.header().lsn.get()
    }

    #[inline]
    pub fn set_lsn(&mut self, lsn: XLogRecPtr) {
        self.header_mut().lsn.set(lsn);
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

    #[inline]
    pub fn get_prune_xid(&self) -> TransactionId {
        self.header().prune_xid
    }

    pub fn set_prunable(&self, xid: TransactionId) {}

    #[inline]
    pub fn clear_prunable(&mut self) {
        self.header_mut().prune_xid = INVALID_TRANSACTION_ID
    }
}
