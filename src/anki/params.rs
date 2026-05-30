use serde::de::DeserializeOwned;
use serde::Serialize;

pub trait Params: Serialize {
    type ResponseResult : DeserializeOwned;

    const ACTION: &'static str;
    const VERSION: i32;
}
