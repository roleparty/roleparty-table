#[derive(Debug, Clone, PartialEq)]
pub struct TableIdentity {
    pub certificate: Vec<u8>,
    pub key: Vec<u8>,
    pub fingerprint: String,
}
