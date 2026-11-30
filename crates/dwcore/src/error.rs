use napi_derive::napi;

pub type NAPIResult<T> = napi::Result<T>;
pub type NAPIError<S> = napi::Error<S>;
