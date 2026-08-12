use std::io::Cursor;
use ypbank_tools::{
    compare_transactions, convert, read_transactions, write_transactions, Format, Transaction,
    TransactionKind,
};

fn sample_transactions() -> Vec<Transaction> {
    vec![
        Transaction::new(
            "2026-04-01".to_string(),
            "salary".to_string(),
            TransactionKind::Income,
            120_000,
        ),
        Transaction::new(
            "2026-04-02".to_string(),
            "rent".to_string(),
            TransactionKind::Expense,
            40_000,
        ),
    ]
}

#[test]
fn reads_csv_from_cursor() {
    let data = b"date,category,kind,amount\n2026-04-01,salary,income,120000\n";
    let cursor = Cursor::new(&data[..]);

    let result = read_transactions(cursor, Format::Csv).expect("CSV должен читаться");

    assert_eq!(result.len(), 1);
    assert_eq!(result[0].category, "salary");
    assert_eq!(result[0].amount, 120_000);
}

#[test]
fn reads_text() {
    let data = b"2026-04-01;salary;income;120000\n2026-04-02;rent;expense;40000\n";

    let result = read_transactions(&data[..], Format::Text).expect("text должен читаться");

    assert_eq!(result, sample_transactions());
}

#[test]
fn writes_and_reads_bin() {
    let expected = sample_transactions();
    let mut data = Cursor::new(Vec::new());
    write_transactions(&mut data, &expected, Format::Bin).expect("bin должен записываться");
    data.set_position(0);

    let actual = read_transactions(data, Format::Bin).expect("bin должен читаться");

    assert_eq!(actual, expected);
}

#[test]
fn reports_csv_error() {
    let data = b"date,category,kind,amount\n2026-04-01,salary,income,not-a-number\n";

    let error = read_transactions(&data[..], Format::Csv).expect_err("ожидалась ошибка CSV");

    assert!(error.to_string().contains("строка 2"));
    assert!(error.to_string().contains("не является целым числом"));
}

#[test]
fn reports_text_error() {
    let data = b"2026-04-01;salary;income\n";

    let error = read_transactions(&data[..], Format::Text).expect_err("ожидалась ошибка text");

    assert!(error.to_string().contains("ожидалось 4 поля"));
}

#[test]
fn reports_bin_error() {
    let data = b"BAD!\x01\x00\x00\x00\x00";

    let error = read_transactions(&data[..], Format::Bin).expect_err("ожидалась ошибка bin");

    assert!(error.to_string().contains("неверная сигнатура"));
}

#[test]
fn converts_csv_to_text() {
    let input = b"date,category,kind,amount\n2026-04-01,salary,income,120000\n";
    let mut output = Vec::new();

    convert(&input[..], &mut output, Format::Csv, Format::Text)
        .expect("конвертация должна пройти успешно");

    assert_eq!(
        String::from_utf8(output).expect("результат должен быть UTF-8"),
        "2026-04-01;salary;income;120000\n"
    );
}

#[test]
fn comparer_accepts_equal_lists() {
    let first = sample_transactions();
    let second = sample_transactions();

    assert_eq!(compare_transactions(&first, &second), Ok(()));
}

#[test]
fn comparer_reports_field_and_position() {
    let first = sample_transactions();
    let mut second = sample_transactions();
    second[1].amount = 41_000;

    let difference = compare_transactions(&first, &second).expect_err("списки должны различаться");

    assert_eq!(difference.position, 2);
    assert_eq!(difference.field, "amount");
    assert_eq!(difference.left_value, "40000");
    assert_eq!(difference.right_value, "41000");
}

#[test]
fn comparer_reports_different_count() {
    let first = sample_transactions();
    let mut second = sample_transactions();
    second.pop();

    let difference =
        compare_transactions(&first, &second).expect_err("длина списков должна различаться");

    assert_eq!(difference.position, 2);
    assert_eq!(difference.field, "count");
}
