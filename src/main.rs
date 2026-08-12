use std::env;
use std::fs::File;
use std::io;
use std::process;
use ypbank_tools::{convert, Format};

fn main() {
    if let Err(message) = run() {
        eprintln!("Ошибка: {message}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        return Err(format!(
            "Использование: {} <файл или -> <входной формат> <выходной формат>",
            args[0]
        ));
    }

    let input_format = Format::from_name(&args[2]).map_err(|error| error.to_string())?;
    let output_format = Format::from_name(&args[3]).map_err(|error| error.to_string())?;
    let stdout = io::stdout();
    let output = stdout.lock();

    if args[1] == "-" {
        let stdin = io::stdin();
        let input = stdin.lock();
        convert(input, output, input_format, output_format).map_err(|error| error.to_string())
    } else {
        let input = File::open(&args[1])
            .map_err(|error| format!("не удалось открыть файл '{}': {error}", args[1]))?;
        convert(input, output, input_format, output_format).map_err(|error| error.to_string())
    }
}
