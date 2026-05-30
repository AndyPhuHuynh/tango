use crate::anki::params::Params;
use anyhow::anyhow;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Response<P: Params> {
    pub result: P::ResponseResult,
    pub error: Option<String>,
}

impl<P: Params> Response<P> {
    pub fn into_result(self) -> anyhow::Result<P::ResponseResult> {
        match self.error {
            None => Ok(self.result),
            Some(err) => Err(anyhow!(err)),
        }
    }
}
