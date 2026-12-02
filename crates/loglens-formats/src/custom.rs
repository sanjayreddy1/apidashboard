use crate::timestamp::parse_timestamp_ms;
use crate::{LogFormatKind, LogLevel, ParsedLogLine};
use chrono::{NaiveDateTime, TimeZone, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CustomFormatError {
    #[error("failed to parse TOML format definition: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("invalid regex in custom format '{name}': {source}")]
    Regex { name: String, source: regex::Error },
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CustomFormatConfig {
    pub name: String,
    pub pattern: String,
    #[serde(default)]
    pub timestamp_field: Option<String>,
    #[serde(default)]
    pub timestamp_format: Option<String>,
    #[serde(default)]
    pub level_field: Option<String>,
    #[serde(default)]
    pub message_field: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CompiledCustomFormat {
    pub config: CustomFormatConfig,
    regex: Regex,
    capture_names: Vec<String>,
}

impl CompiledCustomFormat {
    pub fn compile(config: CustomFormatConfig) -> Result<Self, CustomFormatError> {
        let regex = Regex::new(&config.pattern).map_err(|source| CustomFormatError::Regex {
            name: config.name.clone(),
            source,
        })?;
        let capture_names = regex
            .capture_names()
            .flatten()
            .map(ToString::to_string)
            .collect();
        Ok(Self {
            config,
            regex,
            capture_names,
        })
    }

    pub fn parse(&self, line: &str) -> Option<ParsedLogLine> {
        let caps = self.regex.captures(line)?;
        let mut fields = BTreeMap::new();
        for name in &self.capture_names {
            if let Some(m) = caps.name(name) {
                fields.insert(name.clone(), m.as_str().to_string());
            }
        }

        let timestamp_ms = self
            .config
            .timestamp_field
            .as_deref()
            .and_then(|f| fields.get(f))
            .and_then(|raw| {
                if let Some(fmt) = self.config.timestamp_format.as_deref() {
                    NaiveDateTime::parse_from_str(raw, fmt)
                        .ok()
                        .map(|ndt| Utc.from_utc_datetime(&ndt).timestamp_millis())
                        .or_else(|| parse_timestamp_ms(raw))
                } else {
                    parse_timestamp_ms(raw)
                }
            });

        let level = self
            .config
            .level_field
            .as_deref()
            .and_then(|f| fields.get(f))
            .map(|s| LogLevel::from_str_loose(s))
            .unwrap_or(LogLevel::Unknown);

        let message = self
            .config
            .message_field
            .as_deref()
            .and_then(|f| fields.get(f))
            .cloned()
            .unwrap_or_else(|| line.to_string());

        Some(ParsedLogLine {
            format: LogFormatKind::Custom(self.config.name.clone()),
            timestamp_ms,
            level,
            message,
            fields,
        })
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
struct CustomFormatFile {
    #[serde(default)]
    format: Vec<CustomFormatConfig>,
}

/// Registry of user-defined TOML log formats.
#[derive(Debug, Clone, Default)]
pub struct CustomFormatRegistry {
    formats: Vec<CompiledCustomFormat>,
}

impl CustomFormatRegistry {
    pub fn from_toml(toml_str: &str) -> Result<Self, CustomFormatError> {
        let file: CustomFormatFile = toml::from_str(toml_str)?;
        let mut formats = Vec::with_capacity(file.format.len());
        for cfg in file.format {
            formats.push(CompiledCustomFormat::compile(cfg)?);
        }
        Ok(Self { formats })
    }

    pub fn add_format(&mut self, cfg: CustomFormatConfig) -> Result<(), CustomFormatError> {
        self.formats.push(CompiledCustomFormat::compile(cfg)?);
        Ok(())
    }

    pub fn formats(&self) -> &[CompiledCustomFormat] {
        &self.formats
    }

    pub fn parse(&self, line: &str) -> Option<ParsedLogLine> {
        self.formats.iter().find_map(|f| f.parse(line))
    }
}
