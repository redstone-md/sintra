//! A person's structured preferences.

use crate::domain::sensitive::refuse_sensitive;
use serde::{Deserialize, Serialize};
use sintra_shared::{DomainError, Locale};

/// How to address the person; matters in Russian (ты / вы).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressForm {
    /// Informal: «ты», first names.
    Informal,
    /// Formal: «вы», polite wording.
    Formal,
}

/// How long replies to the person should be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyLength {
    /// One sentence when possible.
    Short,
    /// The default: one to three sentences.
    Normal,
    /// Fuller answers with details.
    Detailed,
}

/// Preferences of one person. Every field is optional; an unset field falls
/// back to the assistant-wide setting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    /// Home city or place: the default for weather and local time.
    pub home_city: Option<String>,
    /// IANA time zone, such as `Europe/Moscow`.
    pub timezone: Option<String>,
    /// The name to call the person by.
    pub call_me: Option<String>,
    /// Informal or formal address.
    pub address: Option<AddressForm>,
    /// Reply language; unset follows each message.
    pub language: Option<Locale>,
    /// Reply tone, such as "friendly, with humour" or "formal".
    pub tone: Option<String>,
    /// Reply length.
    pub length: Option<ReplyLength>,
}

/// One field of the [`Profile`], as tools and keys name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileField {
    /// `home_city`.
    HomeCity,
    /// `timezone`.
    Timezone,
    /// `call_me`.
    CallMe,
    /// `address`.
    Address,
    /// `language`.
    Language,
    /// `tone`.
    Tone,
    /// `length`.
    Length,
}

impl ProfileField {
    /// Every field, in display order.
    pub const ALL: [Self; 7] = [
        Self::CallMe,
        Self::HomeCity,
        Self::Timezone,
        Self::Language,
        Self::Address,
        Self::Tone,
        Self::Length,
    ];

    /// The field's name.
    pub fn name(self) -> &'static str {
        match self {
            Self::HomeCity => "home_city",
            Self::Timezone => "timezone",
            Self::CallMe => "call_me",
            Self::Address => "address",
            Self::Language => "language",
            Self::Tone => "tone",
            Self::Length => "length",
        }
    }

    /// The field a name or a fact key stands for, with common synonyms.
    pub fn parse(name: &str) -> Option<Self> {
        let field = match name.trim().to_lowercase().as_str() {
            "home_city" | "city" | "home" | "location" => Self::HomeCity,
            "timezone" | "time_zone" | "tz" => Self::Timezone,
            "call_me" | "preferred_name" | "nickname" => Self::CallMe,
            "address" | "address_form" => Self::Address,
            "language" | "lang" => Self::Language,
            "tone" | "persona" | "style" => Self::Tone,
            "length" | "reply_length" => Self::Length,
            _ => return None,
        };
        Some(field)
    }
}

impl Profile {
    /// Longest text value, in characters.
    pub const MAX_TEXT: usize = 100;

    /// Whether no field is set.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Sets `field` from text; `None` or blank clears it.
    pub fn set(&mut self, field: ProfileField, value: Option<&str>) -> Result<(), DomainError> {
        let value = value.map(str::trim).filter(|v| !v.is_empty());
        match field {
            ProfileField::HomeCity => self.home_city = value.map(text).transpose()?,
            ProfileField::CallMe => self.call_me = value.map(text).transpose()?,
            ProfileField::Tone => self.tone = value.map(text).transpose()?,
            ProfileField::Timezone => self.timezone = value.map(timezone).transpose()?,
            ProfileField::Address => self.address = value.map(address).transpose()?,
            ProfileField::Language => self.language = value.map(language).transpose()?,
            ProfileField::Length => self.length = value.map(length).transpose()?,
        }
        Ok(())
    }

    /// Checks every field, for a profile that arrives whole.
    pub fn validate(&self) -> Result<(), DomainError> {
        let mut checked = Self::default();
        for (field, value) in [
            (ProfileField::HomeCity, &self.home_city),
            (ProfileField::CallMe, &self.call_me),
            (ProfileField::Tone, &self.tone),
            (ProfileField::Timezone, &self.timezone),
        ] {
            checked.set(field, value.as_deref())?;
        }
        Ok(())
    }

    /// The field as text, for display; `None` when unset.
    pub fn get(&self, field: ProfileField) -> Option<String> {
        match field {
            ProfileField::HomeCity => self.home_city.clone(),
            ProfileField::Timezone => self.timezone.clone(),
            ProfileField::CallMe => self.call_me.clone(),
            ProfileField::Tone => self.tone.clone(),
            ProfileField::Address => self.address.map(|a| match a {
                AddressForm::Informal => "informal".into(),
                AddressForm::Formal => "formal".into(),
            }),
            ProfileField::Language => self.language.map(|l| match l {
                Locale::Ru => "ru".into(),
                Locale::En => "en".into(),
            }),
            ProfileField::Length => self.length.map(|l| match l {
                ReplyLength::Short => "short".into(),
                ReplyLength::Normal => "normal".into(),
                ReplyLength::Detailed => "detailed".into(),
            }),
        }
    }
}

fn text(value: &str) -> Result<String, DomainError> {
    if value.chars().count() > Profile::MAX_TEXT {
        return Err(DomainError::invalid(format!(
            "the value is longer than {} characters",
            Profile::MAX_TEXT
        )));
    }
    refuse_sensitive(value)?;
    Ok(value.to_owned())
}

fn timezone(value: &str) -> Result<String, DomainError> {
    jiff::tz::TimeZone::get(value)
        .map(|_| value.to_owned())
        .map_err(|_| {
            DomainError::invalid(format!(
                "unknown time zone {value}: use an IANA name such as Europe/Moscow"
            ))
        })
}

fn address(value: &str) -> Result<AddressForm, DomainError> {
    match value.to_lowercase().as_str() {
        "informal" | "ты" | "на ты" | "casual" => Ok(AddressForm::Informal),
        "formal" | "вы" | "на вы" | "polite" => Ok(AddressForm::Formal),
        _ => Err(DomainError::invalid("address is informal or formal")),
    }
}

fn language(value: &str) -> Result<Locale, DomainError> {
    match value.to_lowercase().as_str() {
        "ru" | "russian" | "русский" => Ok(Locale::Ru),
        "en" | "english" | "английский" => Ok(Locale::En),
        _ => Err(DomainError::invalid("language is ru or en")),
    }
}

fn length(value: &str) -> Result<ReplyLength, DomainError> {
    match value.to_lowercase().as_str() {
        "short" | "brief" | "коротко" | "кратко" => Ok(ReplyLength::Short),
        "normal" | "default" | "обычно" => Ok(ReplyLength::Normal),
        "detailed" | "long" | "подробно" => Ok(ReplyLength::Detailed),
        _ => Err(DomainError::invalid("length is short, normal or detailed")),
    }
}
