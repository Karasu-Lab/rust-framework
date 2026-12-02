#[cfg_attr(feature = "file-logging", path = "sink/appender.rs")]
#[cfg_attr(not(feature = "file-logging"), path = "sink/headless.rs")]
mod implementation;

pub(super) use implementation::*;
