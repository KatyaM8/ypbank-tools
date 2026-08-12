use std::env;
use std::fs::File;
use std::process;
use ypbank_tools::{compare_transactions, read_transactions, Format};

fn main() {
    match run() {
        Ok(true) => {}
        Ok(false) => process::exit(1),
        Err(message) => {
            eprintln!("Ошибка: {message}");
            process::exit(1);
        }
    }
}

fn run() -> Result<bool, String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        return Err(format!(
            "Использование: {} <первый файл> <формат> <второй файл> <формат>",
            args[0]
        ));
    }

    let first_format = Format::from_name(&args[2]).map_err(|error| error.to_string())?;
    let second_format = Format::from_name(&args[4]).map_err(|error| error.to_string())?;

    let first_file = File::open(&args[1])
        .map_err(|error| format!("не удалось открыть файл '{}': {error}", args[1]))?;
    let second_file = File::open(&args[3])
        .map_err(|error| format!("не удалось открыть файл '{}': {error}", args[3]))?;

    let first = read_transactions(first_file, first_format).map_err(|error| error.to_string())?;
    let second =
        read_transactions(second_file, second_format).map_err(|error| error.to_string())?;

    match compare_transactions(&first, &second) {
        Ok(()) => {
            println!("Транзакции совпадают");
            Ok(true)
        }
        Err(difference) => {
            println!("{difference}");
            Ok(false)
        }
    }
}
