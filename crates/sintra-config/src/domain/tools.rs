//! The `[tools]` section: which built-in tool groups are on and their settings.

use crate::domain::web_tools::WebToolsConfig;
use serde::{Deserialize, Serialize};

/// A group of built-in tools that is switched on or off as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolGroup {
    /// `web.search` and `web.fetch`.
    Web,
    /// `weather.now` and `weather.forecast`.
    Weather,
    /// `calc` and `currency.convert`.
    Calc,
    /// `note.*` and `list.*`.
    Notes,
    /// `time.world`.
    Clock,
}

impl ToolGroup {
    /// Every group, in the order the dashboard lists them.
    pub const ALL: [Self; 5] = [
        Self::Web,
        Self::Weather,
        Self::Calc,
        Self::Notes,
        Self::Clock,
    ];
}

/// The `[tools]` section. Read at start; a restart applies a change of
/// `groups`, while the other settings are read on every call.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ToolsConfig {
    /// Tool groups the agent gets.
    pub groups: Vec<ToolGroup>,
    /// `[tools.web]`.
    pub web: WebToolsConfig,
    /// `[tools.weather]`.
    pub weather: WeatherToolsConfig,
}

impl ToolsConfig {
    /// Whether `group` is switched on.
    pub fn enabled(&self, group: ToolGroup) -> bool {
        self.groups.contains(&group)
    }

    /// Checks every subsection.
    pub fn validate(&self) -> Result<(), String> {
        for (i, group) in self.groups.iter().enumerate() {
            if self.groups[..i].contains(group) {
                return Err(format!("tools.groups repeats {group:?}"));
            }
        }
        self.web.validate()?;
        self.weather.validate()
    }
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            groups: ToolGroup::ALL.to_vec(),
            web: WebToolsConfig::default(),
            weather: WeatherToolsConfig::default(),
        }
    }
}

/// The `[tools.weather]` section.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct WeatherToolsConfig {
    /// Place used when a question names none, such as `Moscow` or
    /// `Berlin, Germany`. Also the "here" of `time.world`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_location: Option<String>,
}

impl WeatherToolsConfig {
    /// Longest accepted place name.
    pub const MAX_LOCATION_LEN: usize = 100;

    /// Checks the place name.
    pub fn validate(&self) -> Result<(), String> {
        match &self.default_location {
            Some(place) if place.trim().is_empty() => {
                Err("tools.weather.default_location is empty".into())
            }
            Some(place) if place.chars().count() > Self::MAX_LOCATION_LEN => Err(format!(
                "tools.weather.default_location is longer than {} characters",
                Self::MAX_LOCATION_LEN
            )),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ToolGroup, ToolsConfig, WeatherToolsConfig};

    #[test]
    fn repeated_groups_and_blank_places_are_rejected() {
        assert!(ToolsConfig::default().validate().is_ok());
        let repeated = ToolsConfig {
            groups: vec![ToolGroup::Web, ToolGroup::Web],
            ..ToolsConfig::default()
        };
        assert!(repeated.validate().is_err());
        let blank = WeatherToolsConfig {
            default_location: Some("  ".into()),
        };
        assert!(blank.validate().is_err());
    }
}
