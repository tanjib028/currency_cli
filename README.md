![Build](https://github.com/tanjib028/currency_cli/actions/workflows/release.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)
![GitHub release](https://img.shields.io/github/v/release/tanjib028/currency_cli)
[![Release](https://img.shields.io/github/v/release/tanjib028/currency_cli)](https://github.com/tanjib028/currency_cli/releases)

**Contributions welcome:** See [CONTRIBUTING.md](CONTRIBUTING.md).

# Currency CLI 💱

A fast and flexible currency converter built in Rust using the [apilayer Exchange Rates Data API](https://apilayer.com/marketplace/exchangerates_data-api).

🌐 **Website**: [currency-cli homepage](https://tanjib028.github.io/currency_cli/)  
📦 **Download binaries**: [GitHub Releases](https://github.com/tanjib028/currency_cli/releases)

---

## ✨ Features
- Convert between any two currencies
- Historical conversions by date
- Multi-currency conversions
- Output formats: plain text, JSON, CSV
- Lightweight, fast, and cross-platform (macOS, Linux, Windows)

---

## 🚀 Installation

Download the binary for your platform from the [Releases](https://github.com/tanjib028/currency_cli/releases) page and run it directly.

Or build from source:
```bash
git clone https://github.com/tanjib028/currency_cli.git
cd currency_cli
cargo build --release
```

## 🔑 API key

Create your own key at [apilayer](https://apilayer.com/marketplace/exchangerates_data-api) and set it before running the tool:

```bash
export APILAYER_API_KEY="your-key"
```

Never commit your key to Git.

## 💻 Usage

```bash
currency-cli convert 100 USD EUR
currency-cli convert 100 USD EUR --date 2024-01-15
currency-cli multi 100 USD EUR GBP JPY
currency-cli list
currency-cli -O json convert 100 USD EUR
```

CSV conversion rows are `from,to,amount,result,date`. Add `-v` to print the rate used.

## 📥 Prebuilt Binaries

| Platform | Architecture | File |
|----------|--------------|------|
| Linux    | x86_64       | [Download](https://github.com/tanjib028/currency_cli/releases/latest/download/currency_cli-x86_64-unknown-linux-musl.tar.gz) |
| Linux    | aarch64      | [Download](https://github.com/tanjib028/currency_cli/releases/latest/download/currency_cli-aarch64-unknown-linux-musl.tar.gz) |
| macOS    | x86_64       | [Download](https://github.com/tanjib028/currency_cli/releases/latest/download/currency-cli-x86_64-apple-darwin) |
| macOS    | aarch64      | [Download](https://github.com/tanjib028/currency_cli/releases/latest/download/currency-cli-aarch64-apple-darwin) |
| Windows  | x86_64       | [Releases](https://github.com/tanjib028/currency_cli/releases) (v1.1.0 and later) |
