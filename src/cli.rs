use chrono::NaiveDate;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "currency-cli", version, about = "Currency converter CLI")]
pub struct Cli {
    /// Print the exchange rate and date used to stderr
    #[arg(short, long)]
    pub verbose: bool,

    /// Output format
    #[arg(short = 'O', long, value_enum, default_value_t = OutputFormat::Plain)]
    pub output: OutputFormat,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(ValueEnum, Copy, Clone, Debug)]
pub enum OutputFormat {
    Plain,
    Json,
    Csv,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Convert an amount: <amount> <from> <to>
    Convert {
        #[arg(value_parser = parse_amount, allow_negative_numbers = true)]
        amount: f64,
        #[arg(value_parser = parse_currency)]
        from: String,
        #[arg(value_parser = parse_currency)]
        to: String,
        /// Optional date (YYYY-MM-DD) for historical rates
        #[arg(short, long, value_parser = parse_date)]
        date: Option<NaiveDate>,
    },
    /// Convert amount to multiple targets: <amount> <from> <to1> <to2>...
    Multi {
        #[arg(value_parser = parse_amount, allow_negative_numbers = true)]
        amount: f64,
        #[arg(value_parser = parse_currency)]
        from: String,
        #[arg(required = true, value_parser = parse_currency)]
        tos: Vec<String>,
        /// Optional date (YYYY-MM-DD) for historical rates
        #[arg(short, long, value_parser = parse_date)]
        date: Option<NaiveDate>,
    },
    /// List available currency codes
    List,
}

fn parse_amount(s: &str) -> Result<f64, String> {
    match s.parse::<f64>() {
        Ok(n) if n.is_finite() && n > 0.0 => Ok(n),
        _ => Err("amount must be a number greater than 0".into()),
    }
}

fn parse_currency(s: &str) -> Result<String, String> {
    if (3..=4).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphabetic()) {
        Ok(s.to_ascii_uppercase())
    } else {
        Err("currency must be a code such as USD".into())
    }
}

fn parse_date(s: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|_| "date must be a valid date in YYYY-MM-DD format".into())
}
