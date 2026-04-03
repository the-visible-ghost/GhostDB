pub type Size = usize;

pub type Index = u32;

pub type Offset = i32;

// Object ID
pub type Oid = u32;
pub const INVALID_OID: Oid = 0;
pub const OID_MAX: Oid = u32::MAX;

// RegProcedure
#[allow(non_camel_case_types)]
pub type regproc = Oid;
pub type RegProcedure = regproc;

// Transaction IDs
pub type TransactionId = u32;
pub type LocalTransactionId = u32;
pub type SubTransactionId = u32;
pub const INVALID_SUB_TRANSACTION_ID: SubTransactionId = 0;
pub const TOP_SUB_TRANSACTION_ID: SubTransactionId = 1;

// MultiXact
pub type MultiXactId = TransactionId;
pub type MultiXactOffset = u64;

// Command ID
pub type CommandId = u32;
pub const FIRST_COMMAND_ID: CommandId = 0;
pub const INVALID_COMMAND_ID: CommandId = !0;

// Object ID 8-bytes
pub type Oid8 = u64;
pub const INVALID_OID8: Oid8 = 0;
pub const OID8_MAX: Oid8 = u64::MAX;

// Vectors
pub struct Int2Vector {
    pub vl_len_: i32,
    pub ndim: i32,
    pub dataoffset: i32,
    pub elemtype: Oid,
    pub dim1: i32,
    pub lbound1: i32,
    pub values: i16, // flexible member
}

pub struct OidVector {
    pub vl_len_: i32,
    pub ndim: i32,
    pub dataoffset: i32,
    pub elemtype: Oid,
    pub dim1: i32,
    pub lbound1: i32,
    pub values: Oid, // flexible member
}

// Validation Functions

pub trait OidExt {
    fn is_valid(self) -> bool;
}

impl OidExt for Oid {
    #[inline]
    fn is_valid(self) -> bool {
        self != INVALID_OID
    }
}

pub trait Oid8Ext {
    fn is_valid(self) -> bool;
}

impl OidExt for Oid8 {
    #[inline]
    fn is_valid(self) -> bool {
        self != INVALID_OID8
    }
}

pub trait RegProcedureExt {
    fn is_valid(self) -> bool;
}
