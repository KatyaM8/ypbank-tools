//! Чтение, запись, конвертация и сравнение финансовых операций.

mod bin_format;
mod compare;
mod csv_format;
mod error;
mod format;
mod model;
mod text_format;

pub use compare::{compare_transactions, ComparisonDifference};
pub use error::FinanceError;
pub use format::Format;
pub use model::{Transaction, TransactionKind};

use std::io::{Read, Write};

/// Читает все транзакции из указанного формата.
///
/// Возвращает ошибку ввода-вывода или ошибку формата данных.
pub fn read_transactions<R: Read>(
    reader: R,
    format: Format,
) -> Result<Vec<Transaction>, FinanceError> {
    match format {
        Format::Csv => csv_format::read(reader),
        Format::Text => text_format::read(reader),
        Format::Bin => bin_format::read(reader),
    }
}

/// Записывает транзакции в указанном формате.
///
/// Возвращает ошибку, если данные нельзя записать или они не подходят формату.
pub fn write_transactions<W: Write>(
    writer: W,
    transactions: &[Transaction],
    format: Format,
) -> Result<(), FinanceError> {
    match format {
        Format::Csv => csv_format::write(writer, transactions),
        Format::Text => text_format::write(writer, transactions),
        Format::Bin => bin_format::write(writer, transactions),
    }
}

/// Читает транзакции в одном формате и записывает их в другом.
pub fn convert<R: Read, W: Write>(
    reader: R,
    writer: W,
    input_format: Format,
    output_format: Format,
) -> Result<(), FinanceError> {
    let transactions = read_transactions(reader, input_format)?;
    write_transactions(writer, &transactions, output_format)
}
