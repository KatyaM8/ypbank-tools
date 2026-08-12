use crate::model::{parse_line, validate_text_transaction};
use crate::{FinanceError, Transaction};
use std::io::{BufRead, BufReader, BufWriter, Read, Write};

const HEADER: &str = "date,category,kind,amount";

pub(crate) fn read<R: Read>(reader: R) -> Result<Vec<Transaction>, FinanceError> {
    let mut lines = BufReader::new(reader).lines();
    let header = match lines.next() {
        Some(line) => line?,
        None => return Err(FinanceError::InvalidHeader(String::new())),
    };

    if header.trim() != HEADER {
        return Err(FinanceError::InvalidHeader(header));
    }

    let mut transactions = Vec::new();

    for (index, line) in lines.enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        transactions.push(parse_line(&line, ',', "csv", index + 2)?);
    }

    Ok(transactions)
}

pub(crate) fn write<W: Write>(writer: W, transactions: &[Transaction]) -> Result<(), FinanceError> {
    let mut writer = BufWriter::new(writer);
    writeln!(writer, "{HEADER}")?;

    for (index, transaction) in transactions.iter().enumerate() {
        validate_text_transaction(transaction, ',', "csv", index + 2)?;
        writeln!(
            writer,
            "{},{},{},{}",
            transaction.date, transaction.category, transaction.kind, transaction.amount
        )?;
    }

    writer.flush()?;
    Ok(())
}
