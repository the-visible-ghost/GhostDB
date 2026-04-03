// src/access/transam.rs

use super::xlog::XLogRecPtr;
use crate::include::c::*;

/*
* Sepcial transaction ID values
*
* Both BOOTSTRAP_TRANSACTION_ID and FROZEN_TRANSACTION_ID
* should always be considered valid.
*/
pub const INVALID_TRANSACTION_ID: TransactionId = 0;
/// XID for "bootstrap" operations.
pub const BOOTSTRAP_TRANSACTION_ID: TransactionId = 1;
/// used for very old tuples.
pub const FROZEN_TRANSACTION_ID: TransactionId = 2;
/// The first "normal" transaction id.
pub const FIRST_NORMAL_TRANSACTION_ID: TransactionId = 3;
pub const MAX_TRANSACTION_ID: TransactionId = 0xFFFFFFFF;

/*
* ---------------------------------------------
*        transaction ID manipulation
* ---------------------------------------------
*/

pub trait TransactionIdExt {
    fn is_valid(self) -> bool;
    fn is_normal(self) -> bool;
    fn euqals(self, other: TransactionId) -> bool;

    fn from_full_tid(full_tid: FullTransactionId) -> Self;
}

/// A 64-bit value that contains an epoch and a TransactionId.  This is
/// Not all values represent valid normal XIDs.
pub struct FullTransactionId {
    value: u64,
}

impl FullTransactionId {
    #[inline]
    pub fn from_epoch_and_xid(epoch: u32, xid: TransactionId) -> Self {
        Self {
            value: ((epoch as u64) << 32) | xid as u64,
        }
    }

    #[inline]
    pub fn from_u64(value: u64) -> Self {
        Self { value }
    }
}
