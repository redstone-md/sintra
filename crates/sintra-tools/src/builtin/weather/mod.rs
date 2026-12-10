//! The weather group: `weather.now` and `weather.forecast` through
//! Open-Meteo, which needs no key.

mod codes;
mod forecast;
mod summary;
mod tools;

pub(crate) use tools::{WeatherKind, WeatherTool};
