use std::error::Error;
use std::fmt;
use std::io;

/// Ошибка чтения, записи или разбора финансовых данных.
#[derive(Debug)]
pub enum FinanceError {
    /// Ошибка ввода-вывода.
    Io(io::Error),
    /// Неизвестное имя формата.
    UnknownFormat(String),
    /// Некорректный заголовок CSV.
    InvalidHeader(String),
    /// Некорректная строка CSV или text.
    InvalidRecord {
        /// Формат исходных данных.
        format: &'static str,
        /// Номер строки, начиная с единицы.
        line: usize,
        /// Описание найденной проблемы.
        message: String,
    },
    /// Некорректные бинарные данные.
    InvalidBinary(String),
}

impl fmt::Display for FinanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FinanceError::Io(error) => write!(f, "Ошибка ввода-вывода: {error}"),
            FinanceError::UnknownFormat(format) => {
                write!(f, "Неизвестный формат '{format}'. Доступны: csv, text, bin")
            }
            FinanceError::InvalidHeader(header) => {
                write!(f, "Некорректный заголовок CSV: '{header}'")
            }
            FinanceError::InvalidRecord {
                format,
                line,
                message,
            } => write!(f, "Ошибка в формате {format}, строка {line}: {message}"),
            FinanceError::InvalidBinary(message) => {
                write!(f, "Ошибка бинарного формата: {message}")
            }
        }
    }
}

impl Error for FinanceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FinanceError::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for FinanceError {
    fn from(error: io::Error) -> Self {
        FinanceError::Io(error)
    }
}
