
use rocket_http::{HeaderMap, Status};


#[derive(Debug)]
pub(crate) struct CacheResponse {
    pub(crate) status: Status,
    //pub(crate) headers: HeaderMap<'r>,
    pub(crate) body: Vec<u8>,
    pub(crate) expires: std::time::Instant,
}

impl Default for CacheResponse {
    fn default() -> Self {
        Self { status: Default::default(), body: Default::default(), expires: std::time::Instant::now() }
    }
}