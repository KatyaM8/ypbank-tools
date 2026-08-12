use crate::model::{parse_line, validate_text_transaction};
use crate::{FinanceError, Transaction};
use std::io::{BufRead, BufReader, BufWriter, Read, Write};

pub(crate) fn read<R: Read>(reader: R) -> Result<Vec<Transaction>, FinanceError> {
    let lines = BufReader::new(reader).lines();
    let mut transactions = Vec::new();

    for (index, line) in lines.enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        transactions.push(parse_line(&line, ';', "text", index + 1)?);
    }

    Ok(transactions)
}

pub(crate) fn write<W: Write>(writer: W, transactions: &[Transaction]) -> Result<(), FinanceError> {
    let mut writer = BufWriter::new(writer);

    for (index, transaction) in transactions.iter().enumerate() {
        validate_text_transaction(transaction, ';', "text", index + 1)?;
        writeln!(
            writer,
            "{};{};{};{}",
            transaction.date, transaction.category, transaction.kind, transaction.amount
        )?;
    }

    writer.flush()?;
    Ok(())
}
