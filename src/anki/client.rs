use crate::anki::is_anki_running;
use crate::anki::params::Params;
use crate::anki::request::Request;
use crate::anki::response::Response;
use anyhow::{Result, bail};
use reqwest::blocking::{Client, RequestBuilder};

pub struct AnkiClient {
    client: Client,
}

impl AnkiClient {
    const URL: &'static str = "http:localhost:8765";

    fn connect_client(&self) -> Result<RequestBuilder> {
        if !is_anki_running() {
            bail!("Unable to connect to anki server. Please ensure that Anki is open");
        }
        Ok(self.client.post(AnkiClient::URL))
    }

    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub fn execute<P: Params>(&self, params: P) -> Result<P::ResponseResult> {
        self.connect_client()?
            .json(&Request::new(params))
            .send()?
            .json::<Response<P>>()?
            .into_result()
    }
}
