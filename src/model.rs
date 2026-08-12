use crate::FinanceError;
use std::fmt;

/// Тип финансовой операции.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionKind {
    /// Поступление денег.
    Income,
    /// Расход денег.
    Expense,
}

impl TransactionKind {
    /// Разбирает значение `income` или `expense` без учёта регистра.
    pub fn from_name(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "income" => Some(TransactionKind::Income),
            "expense" => Some(TransactionKind::Expense),
            _ => None,
        }
    }

    /// Возвращает строковое представление типа операции.
    pub fn as_str(self) -> &'static str {
        match self {
            TransactionKind::Income => "income",
            TransactionKind::Expense => "expense",
        }
    }
}

impl fmt::Display for TransactionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Одна финансовая операция в общем внутреннем представлении.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    /// Дата операции.
    pub date: String,
    /// Категория операции.
    pub category: String,
    /// Тип операции.
    pub kind: TransactionKind,
    /// Сумма в целых денежных единицах.
    pub amount: i64,
}

impl Transaction {
    /// Создаёт транзакцию из её четырёх полей.
    pub fn new(date: String, category: String, kind: TransactionKind, amount: i64) -> Self {
        Transaction {
            date,
            category,
            kind,
            amount,
        }
    }
}

pub(crate) fn parse_line(
    line: &str,
    delimiter: char,
    format: &'static str,
    line_number: usize,
) -> Result<Transaction, FinanceError> {
    let parts: Vec<&str> = line.split(delimiter).map(str::trim).collect();

    if parts.len() != 4 {
        return Err(record_error(
            format,
            line_number,
            format!("ожидалось 4 поля, получено {}", parts.len()),
        ));
    }

    if parts[0].is_empty() {
        return Err(record_error(format, line_number, "пустая дата"));
    }

    if parts[1].is_empty() {
        return Err(record_error(format, line_number, "пустая категория"));
    }

    let kind = TransactionKind::from_name(parts[2]).ok_or_else(|| {
        record_error(
            format,
            line_number,
            format!("неизвестный тип операции '{}'", parts[2]),
        )
    })?;

    let amount = parts[3].parse::<i64>().map_err(|_| {
        record_error(
            format,
            line_number,
            format!("сумма '{}' не является целым числом", parts[3]),
        )
    })?;

    Ok(Transaction::new(
        parts[0].to_string(),
        parts[1].to_string(),
        kind,
        amount,
    ))
}

pub(crate) fn validate_text_transaction(
    transaction: &Transaction,
    delimiter: char,
    format: &'static str,
    line_number: usize,
) -> Result<(), FinanceError> {
    validate_field(&transaction.date, "date", delimiter, format, line_number)?;
    validate_field(
        &transaction.category,
        "category",
        delimiter,
        format,
        line_number,
    )
}

fn validate_field(
    value: &str,
    field: &str,
    delimiter: char,
    format: &'static str,
    line_number: usize,
) -> Result<(), FinanceError> {
    if value.trim().is_empty() {
        return Err(record_error(
            format,
            line_number,
            format!("поле {field} не должно быть пустым"),
        ));
    }

    if value.contains(delimiter) || value.contains('\n') || value.contains('\r') {
        return Err(record_error(
            format,
            line_number,
            format!("поле {field} содержит недопустимый разделитель или перенос строки"),
        ));
    }

    Ok(())
}

fn record_error(format: &'static str, line: usize, message: impl Into<String>) -> FinanceError {
    FinanceError::InvalidRecord {
        format,
        line,
        message: message.into(),
    }
}
