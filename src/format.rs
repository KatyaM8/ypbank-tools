use crate::FinanceError;
use std::fmt;

/// Поддерживаемый формат финансовых данных.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// CSV с заголовком и разделителем-запятой.
    Csv,
    /// Текстовый формат с разделителем-точкой с запятой.
    Text,
    /// Бинарный формат проекта.
    Bin,
}

impl Format {
    /// Создаёт формат из имени `csv`, `text` или `bin` без учёта регистра.
    pub fn from_name(name: &str) -> Result<Self, FinanceError> {
        match name.to_ascii_lowercase().as_str() {
            "csv" => Ok(Format::Csv),
            "text" => Ok(Format::Text),
            "bin" => Ok(Format::Bin),
            _ => Err(FinanceError::UnknownFormat(name.to_string())),
        }
    }

    /// Возвращает короткое имя формата.
    pub fn name(self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Text => "text",
            Format::Bin => "bin",
        }
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}
