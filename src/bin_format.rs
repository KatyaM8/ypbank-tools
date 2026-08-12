use crate::{FinanceError, Transaction, TransactionKind};
use std::convert::TryFrom;
use std::io::{Read, Write};

const MAGIC: &[u8; 4] = b"YPBK";
const VERSION: u8 = 1;
const MAX_STRING_LENGTH: u32 = 1_000_000;
const MAX_TRANSACTION_COUNT: u32 = 1_000_000;

pub(crate) fn read<R: Read>(mut reader: R) -> Result<Vec<Transaction>, FinanceError> {
    let mut magic = [0_u8; 4];
    reader.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(FinanceError::InvalidBinary(
            "неверная сигнатура файла".to_string(),
        ));
    }

    let version = read_u8(&mut reader)?;
    if version != VERSION {
        return Err(FinanceError::InvalidBinary(format!(
            "неподдерживаемая версия {version}"
        )));
    }

    let count = read_u32(&mut reader)?;
    if count > MAX_TRANSACTION_COUNT {
        return Err(FinanceError::InvalidBinary(
            "слишком большое количество транзакций".to_string(),
        ));
    }

    let mut transactions = Vec::new();
    for position in 1..=count {
        let date = read_string(&mut reader)?;
        let category = read_string(&mut reader)?;

        if date.trim().is_empty() {
            return Err(FinanceError::InvalidBinary(format!(
                "пустая дата в транзакции {position}"
            )));
        }
        if category.trim().is_empty() {
            return Err(FinanceError::InvalidBinary(format!(
                "пустая категория в транзакции {position}"
            )));
        }

        let kind = match read_u8(&mut reader)? {
            0 => TransactionKind::Income,
            1 => TransactionKind::Expense,
            value => {
                return Err(FinanceError::InvalidBinary(format!(
                    "неизвестный код типа операции {value} в транзакции {position}"
                )))
            }
        };
        let amount = read_i64(&mut reader)?;

        transactions.push(Transaction::new(date, category, kind, amount));
    }

    let mut extra = [0_u8; 1];
    if reader.read(&mut extra)? != 0 {
        return Err(FinanceError::InvalidBinary(
            "после последней транзакции остались лишние байты".to_string(),
        ));
    }

    Ok(transactions)
}

pub(crate) fn write<W: Write>(
    mut writer: W,
    transactions: &[Transaction],
) -> Result<(), FinanceError> {
    let count = u32::try_from(transactions.len()).map_err(|_| {
        FinanceError::InvalidBinary("слишком большое количество транзакций".to_string())
    })?;

    writer.write_all(MAGIC)?;
    writer.write_all(&[VERSION])?;
    writer.write_all(&count.to_le_bytes())?;

    for (index, transaction) in transactions.iter().enumerate() {
        if transaction.date.trim().is_empty() {
            return Err(FinanceError::InvalidBinary(format!(
                "пустая дата в транзакции {}",
                index + 1
            )));
        }
        if transaction.category.trim().is_empty() {
            return Err(FinanceError::InvalidBinary(format!(
                "пустая категория в транзакции {}",
                index + 1
            )));
        }

        write_string(&mut writer, &transaction.date)?;
        write_string(&mut writer, &transaction.category)?;
        let kind = match transaction.kind {
            TransactionKind::Income => 0,
            TransactionKind::Expense => 1,
        };
        writer.write_all(&[kind])?;
        writer.write_all(&transaction.amount.to_le_bytes())?;
    }

    writer.flush()?;
    Ok(())
}

fn read_u8<R: Read>(reader: &mut R) -> Result<u8, FinanceError> {
    let mut bytes = [0_u8; 1];
    reader.read_exact(&mut bytes)?;
    Ok(bytes[0])
}

fn read_u32<R: Read>(reader: &mut R) -> Result<u32, FinanceError> {
    let mut bytes = [0_u8; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_i64<R: Read>(reader: &mut R) -> Result<i64, FinanceError> {
    let mut bytes = [0_u8; 8];
    reader.read_exact(&mut bytes)?;
    Ok(i64::from_le_bytes(bytes))
}

fn read_string<R: Read>(reader: &mut R) -> Result<String, FinanceError> {
    let length = read_u32(reader)?;
    if length > MAX_STRING_LENGTH {
        return Err(FinanceError::InvalidBinary(
            "слишком длинное строковое поле".to_string(),
        ));
    }

    let mut bytes = vec![0_u8; length as usize];
    reader.read_exact(&mut bytes)?;
    String::from_utf8(bytes)
        .map_err(|_| FinanceError::InvalidBinary("строка содержит неверный UTF-8".to_string()))
}

fn write_string<W: Write>(writer: &mut W, value: &str) -> Result<(), FinanceError> {
    let length = u32::try_from(value.len())
        .map_err(|_| FinanceError::InvalidBinary("слишком длинное строковое поле".to_string()))?;
    writer.write_all(&length.to_le_bytes())?;
    writer.write_all(value.as_bytes())?;
    Ok(())
}
