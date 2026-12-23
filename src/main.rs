mod api;
mod cli;

use anyhow::{bail, Result};
use api::{Rate, RatesApi};
use chrono::NaiveDate;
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

/// A rate applied to an amount.
struct Conversion {
    amount: f64,
    from: String,
    to: String,
    result: f64,
    date: String,
}

impl Conversion {
    fn text(&self) -> String {
        // Show enough decimals that a small result, such as USD to BTC, isn't printed as zero.
        let decimals = if self.result < 0.01 {
            (3 - self.result.log10().floor() as i32).clamp(4, 20) as usize
        } else {
            4
        };
        format!("{:.4} {} = {:.decimals$} {}", self.amount, self.from, self.result, self.to)
    }

    fn row(&self) -> Vec<String> {
        vec![
            self.from.clone(),
            self.to.clone(),
            self.amount.to_string(),
            self.result.to_string(),
            self.date.clone(),
        ]
    }
}

async fn convert(
    api: &RatesApi,
    amount: f64,
    from: &str,
    to: &str,
    date: Option<NaiveDate>,
    verbose: bool,
) -> Result<Conversion> {
    let Rate { rate, date } = api.rate(from, to, date).await?;
    if verbose {
        eprintln!("Rate {from} -> {to}: {rate} ({date})");
    }
    // Round to 12 significant digits to hide floating-point noise such as 93.49600000000001.
    let result = format!("{:.11e}", amount * rate).parse()?;
    Ok(Conversion { amount, from: from.to_string(), to: to.to_string(), result, date })
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let api = RatesApi::new()?;

    match cli.command {
        Commands::Convert { amount, from, to, date } => {
            let c = convert(&api, amount, &from, &to, date, cli.verbose).await?;
            let text = c.text();
            let json = json!({
                "text": text,
                "amount": amount,
                "from": from,
                "to": to,
                "date": c.date,
                "result": c.result
            });
            print_output(cli.output, &text, &json, &[c.row()]);
        }
        Commands::Multi { amount, from, tos, date } => {
            let mut done = Vec::new();
            for to in &tos {
                match convert(&api, amount, &from, to, date, cli.verbose).await {
                    Ok(conversion) => done.push(conversion),
                    Err(err) => eprintln!("Skipping {to}: {err:#}"),
                }
            }
            if !done.is_empty() {
                let text = done.iter().map(Conversion::text).collect::<Vec<_>>().join("\n");
                let json_rows: Vec<_> = done
                    .iter()
                    .map(|c| json!([c.from, c.to, c.amount, c.result, c.date]))
                    .collect();
                let rows: Vec<_> = done.iter().map(Conversion::row).collect();
                print_output(cli.output, &text, &json!({ "text": text, "rows": json_rows }), &rows);
            }
            let failed = tos.len() - done.len();
            if failed > 0 {
                bail!("{failed} of {} conversions failed", tos.len());
            }
        }
        Commands::List => {
            let symbols = api.currencies().await?;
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
