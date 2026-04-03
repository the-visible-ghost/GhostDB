// src/storage/itemid.rs

/// A line pointer on a buffer page.  See buffer page (src/storage/page.rs)
/// definitions and comments for an explanation of how line pointers are used.
///
/// In some cases a line pointer is "in use" but does not have any associated
/// storage on the page.  By convention, length == 0 in every line pointer
/// that does not have storage, independently of its lp_flags state.
pub type ItemId = u32;

/*
* flags has these possible states.  An UNSUED line pointer is available
* for immediate re-use, the other stated are not.
*/

/// unused (should always have length = 0)
pub const LP_UNUSED: u8 = 0;

/// used (should always have length > 0)
pub const LP_NORMAL: u8 = 1;

/// HOT redirect (should have length = 0)
pub const LP_REDIRECT: u8 = 2;

/// dead, may or may not have storage
pub const LP_DEAD: u8 = 3;

/*
* Item offsets and lengths are represented by these types when
* they're not actually stored in an ItemId.
*/
pub type ItemOffset = i16;
pub type ItemLength = i16;

/*
 * ---------------------------------------------------
 *                support functions
 * ---------------------------------------------------
 */

pub trait ItemIdExt {
    fn get_length(self) -> i16;
    fn get_offset(self) -> i16;
    fn get_flags(self) -> u8;
    fn set_length(&mut self, length: ItemLength);
    fn set_offset(&mut self, offset: ItemOffset);
    fn set_flags(&mut self, flags: u8);

    fn get_redirect(self) -> i16;

    fn is_valid(self) -> bool;
    fn is_used(self) -> bool;
    fn is_normal(self) -> bool;
    fn is_redirected(self) -> bool;
    fn is_dead(self) -> bool;
    fn has_storage(self) -> bool;

    fn set_unused(&mut self);
    fn set_normal(&mut self, offset: ItemOffset, length: ItemLength);
    fn set_redirect(&mut self, link: ItemOffset);
    fn set_dead(&mut self);
    fn mark_dead(&mut self);
}

impl ItemIdExt for ItemId {
    fn get_length(self) -> ItemLength {
        self as i16 & i16::MAX
    }

    fn get_offset(self) -> ItemOffset {
        (self >> 17) as i16
    }

    fn get_flags(self) -> u8 {
        ((self >> 15) as u8) & 0b11
    }

    fn set_length(&mut self, length: ItemLength) {
        *self &= !(0x7FFF);
        *self |= (length as u32) & 0x7FFF;
    }

    fn set_offset(&mut self, offset: ItemOffset) {
        *self &= !(0x7FFF << 17);
        *self |= ((offset as u32) & 0x7FFF) << 17;
    }

    fn set_flags(&mut self, flags: u8) {
        *self &= !(0b11 << 15);
        *self |= ((flags as u32) & 0b11) << 15;
    }

    /// In a REDIRECT pointer, offset holds the offset number for the next line pointer
    fn get_redirect(self) -> i16 {
        self.get_offset()
    }

    fn is_valid(self) -> bool {
        todo!()
    }

    /// True iff item identifier is in use.
    fn is_used(self) -> bool {
        self.get_flags() != LP_UNUSED
    }

    /// True iff item identifier is in state NORMAL.
    fn is_normal(self) -> bool {
        self.get_flags() == LP_NORMAL
    }

    /// True iff item identifier is in state REDIRECT.
    fn is_redirected(self) -> bool {
        self.get_flags() == LP_REDIRECT
    }

    /// True iff item identifier is in state DEAD.
    fn is_dead(self) -> bool {
        self.get_flags() == LP_DEAD
    }

    /// True iff item identifier has associated storage.
    fn has_storage(self) -> bool {
        self.get_length() != 0
    }

    /// Set the item identifier to be UNUSED, with no storage.
    /// Beware of multiple evaluations of itemId!
    fn set_unused(&mut self) {
        self.set_flags(LP_UNUSED);
        self.set_offset(0);
        self.set_length(0);
    }

    /// Set the item identifier to be NORMAL, with the specified storage.
    /// Beware of multiple evaluations of itemId!
    fn set_normal(&mut self, offset: ItemOffset, length: ItemLength) {
        self.set_flags(LP_NORMAL);
        self.set_offset(offset);
        self.set_length(length);
    }

    /// Set the item identifier to be REDIRECT, with the specifier link.
    /// Beware of multiple evaluations of itemId!
    fn set_redirect(&mut self, link: ItemOffset) {
        self.set_flags(LP_REDIRECT);
        self.set_offset(link);
        self.set_length(0);
    }

    /// Set the item identifier to be DEAD, with no storage.
    /// Beware of multiple evaluations of itemId!
    fn set_dead(&mut self) {
        self.set_flags(LP_DEAD);
        self.set_offset(0);
        self.set_length(0);
    }

    /// Set the item identifier to be DEAD, keeping its existing storage.
    ///
    /// Note: in indexes, this is used as if it were a hint-bit mechanism;
    /// we trust that multiple processors can do this in parallel and get
    /// the same result.
    fn mark_dead(&mut self) {
        self.set_flags(LP_DEAD);
    }
}
