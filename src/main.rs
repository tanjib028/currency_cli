mod api;
mod cli;

use anyhow::{bail, Result};
use api::{Conversion, RatesApi};
use clap::Parser;
use cli::{Cli, Commands, OutputFormat};
use serde_json::{json, Value};

/// Print a result: `text` for plain, `json` for JSON, `rows` for CSV.
fn print_output(format: OutputFormat, text: &str, json: &Value, rows: &[Vec<String>]) {
    match format {
        OutputFormat::Plain => println!("{text}"),
        OutputFormat::Json => println!("{json:#}"),
        OutputFormat::Csv => {
            for row in rows {
                let fields: Vec<_> = row.iter().map(|field| csv_field(field)).collect();
                println!("{}", fields.join(","));
            }
        }
    }
}

fn csv_field(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn conversion_text(amount: f64, from: &str, to: &str, conversion: &Conversion) -> String {
    format!("{amount:.4} {from} = {:.4} {to}", conversion.result)
}

fn conversion_row(amount: f64, from: &str, to: &str, conversion: &Conversion) -> Vec<String> {
    vec![
        from.to_string(),
        to.to_string(),
        amount.to_string(),
        conversion.result.to_string(),
        conversion.date.clone(),
    ]
}

fn log_rate(from: &str, to: &str, conversion: &Conversion) {
    if let Some(info) = &conversion.info {
        eprintln!("Rate {from} -> {to}: {} ({})", info.rate, conversion.date);
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let api = RatesApi::new()?;

    match cli.command {
        Commands::Convert { amount, from, to, date } => {
            let conversion = api.convert(amount, &from, &to, date).await?;
            if cli.verbose {
                log_rate(&from, &to, &conversion);
            }
            let text = conversion_text(amount, &from, &to, &conversion);
            let json = json!({
                "text": text,
                "amount": amount,
                "from": from,
                "to": to,
                "date": conversion.date,
                "result": conversion.result
            });
            let row = conversion_row(amount, &from, &to, &conversion);
            print_output(cli.output, &text, &json, &[row]);
        }
        Commands::Multi { amount, from, tos, date } => {
            let mut lines = Vec::new();
            let mut json_rows = Vec::new();
            let mut rows = Vec::new();
            for to in &tos {
                match api.convert(amount, &from, to, date).await {
                    Ok(conversion) => {
                        if cli.verbose {
                            log_rate(&from, to, &conversion);
                        }
                        lines.push(conversion_text(amount, &from, to, &conversion));
                        json_rows.push(json!([from, to, amount, conversion.result, conversion.date]));
                        rows.push(conversion_row(amount, &from, to, &conversion));
                    }
                    Err(err) => eprintln!("Skipping {to}: {err:#}"),
                }
            }
            if !rows.is_empty() {
                let text = lines.join("\n");
                let json = json!({ "text": text, "rows": json_rows });
                print_output(cli.output, &text, &json, &rows);
            }
            let failed = tos.len() - rows.len();
            if failed > 0 {
                bail!("{failed} of {} conversions failed", tos.len());
            }
        }
        Commands::List => {
            let symbols = api.symbols().await?;
            let text = symbols
                .iter()
                .map(|(code, name)| format!("{code}  {name}"))
                .collect::<Vec<_>>()
                .join("\n");
            let rows: Vec<_> = symbols
                .iter()
                .map(|(code, name)| vec![code.clone(), name.clone()])
                .collect();
            print_output(cli.output, &text, &json!({ "symbols": symbols }), &rows);
        }
    }

    Ok(())
}
