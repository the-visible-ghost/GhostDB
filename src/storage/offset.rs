use super::itemid::ItemId;
use super::page::PAGE_SIZE;

pub type OffsetNumber = u16;
pub const INVALID_OFFSET_NUMBER: OffsetNumber = 0;
pub const FIRST_OFFSET_NUMBER: OffsetNumber = 1;
pub const MAX_OFFSET_NUMBER: OffsetNumber = (PAGE_SIZE / size_of::<ItemId>()) as u16;

pub trait OffsetNumberExt {
    #[allow(clippy::wrong_self_convention)]
    fn is_valid(self) -> bool;
    fn next(self) -> OffsetNumber;
    fn prev(self) -> OffsetNumber;
}

impl OffsetNumberExt for OffsetNumber {
    fn is_valid(self) -> bool {
        self != INVALID_OFFSET_NUMBER && self <= MAX_OFFSET_NUMBER
    }

    fn next(self) -> OffsetNumber {
        1 + self
    }

    fn prev(self) -> OffsetNumber {
        self - 1
    }
}

