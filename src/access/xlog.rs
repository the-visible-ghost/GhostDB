// src/access/xlog.rs

/// Pointer ot a location in the XLOG.  These pointers are 64-bits wide,
/// because we don't want them ever to overflow.
pub type XLogRecPtr = u64;

/// Zero is used to indicate an invalid pointer. Bootstrap skips th first possible
/// WAL sgmnt, initializing the first WAL page at WAL segment size, so no XLOG
/// record can begin at zero.
pub const INVALID_XLOGRECPTR: XLogRecPtr = 0;

/// First LSN to use "fake" LSNs.
///
/// Values smaller than this cn be used for special per-AM purposes.
pub const FIRST_NROAML_UNLOGGED_LSN: XLogRecPtr = 1000;

pub trait XLogRecPtrExt {
    fn is_valid(self) -> bool;
    fn is_invalid(self) -> bool;
}

impl XLogRecPtrExt for XLogRecPtr {
    fn is_valid(self) -> bool {
        self != INVALID_XLOGRECPTR
    }

    fn is_invalid(self) -> bool {
        self == INVALID_XLOGRECPTR
    }
}

/// physical log file sequence number.
pub type XLogSegNo = u64;

/// TimeLineID (TLI) - indentifier different database histories to prevent
/// confusion after restoring a prior state of a database installtion.
/// TLI does not change in a normal stop/restart of the database (including
/// crash-and-recover cases); but we must assign a new TLI after doing
/// a recovery to a prior state, a/k/a point-in-time recovery.  This makes
/// the new WAL logfile sequence we generate distringuishable from the
/// sequence that was generated in the previous incarnation.
pub type TimeLineID = u32;

/// Replication origin id
pub type ReplOriginId = u16;
