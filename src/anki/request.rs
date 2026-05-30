use crate::anki::params::Params;
use serde::Serialize;

#[derive(Serialize)]
pub struct Request<P: Params> {
    action: String,
    version: i32,
    params: P,
}

impl<P: Params> Request<P> {
    pub fn new(params: P) -> Self {
        Self {
            action: P::ACTION.to_string(),
            version: P::VERSION,
            params,
        }
    }
}
