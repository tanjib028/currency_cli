use assert_cmd::{cargo::cargo_bin_cmd, Command};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;

/// Start a fake exchange rate API on a free port and return its URL.
/// It converts at a rate of 0.9 and rejects the currencies ZZZ (HTTP 200) and YYY (HTTP 400).
fn fake_api() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let request = lines.next().unwrap().unwrap();
            let headers: Vec<String> =
                lines.map(|l| l.unwrap()).take_while(|l| !l.is_empty()).collect();
            let (status, body) = if !headers.iter().any(|h| h == "apikey: test-key") {
                ("401 Unauthorized", r#"{"message":"Invalid authentication credentials"}"#)
            } else if request.contains("/symbols") {
                ("200 OK", r#"{"success":true,"symbols":{"USD":"US Dollar","EUR":"Euro, common"}}"#)
            } else if request.contains("to=ZZZ") {
                ("200 OK", r#"{"success":false,"error":{"code":"invalid_to_currency"}}"#)
            } else if request.contains("to=YYY") {
                ("400 Bad Request", r#"{"error":{"code":"x","message":"Bad currency"}}"#)
            } else if request.contains("date=2024-01-15") {
                ("200 OK", r#"{"success":true,"date":"2024-01-15","result":80.0,"info":{"rate":0.8}}"#)
            } else {
                ("200 OK", r#"{"success":true,"date":"2026-12-23","result":90.0,"info":{"rate":0.9}}"#)
            };
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    url
}

fn cli(args: &[&str]) -> Command {
    let mut cmd = cargo_bin_cmd!("currency-cli");
    cmd.env("CURRENCY_CLI_API_URL", fake_api())
        .env("APILAYER_API_KEY", "test-key")
        .env("NO_PROXY", "127.0.0.1")
        .args(args);
    cmd
}

/// Run the CLI and return (exit code, stdout, stderr).
fn run(mut cmd: Command) -> (i32, String, String) {
    let out = cmd.output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn convert_plain_json_and_csv() {
    let (code, out, err) = run(cli(&["convert", "100", "usd", "eur"]));
    assert_eq!((code, out.as_str(), err.as_str()), (0, "100.0000 USD = 90.0000 EUR\n", ""));

    let (_, out, _) = run(cli(&["-O", "json", "convert", "100", "USD", "EUR"]));
    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(json["result"], 90.0);
    assert_eq!(json["date"], "2026-12-23");

    let (_, out, _) = run(cli(&["-O", "csv", "convert", "100", "USD", "EUR"]));
    assert_eq!(out, "USD,EUR,100,90,2026-12-23\n");
}

#[test]
fn historical_date_is_sent() {
    let (_, out, _) = run(cli(&["convert", "100", "USD", "EUR", "--date", "2024-01-15"]));
    assert_eq!(out, "100.0000 USD = 80.0000 EUR\n");
}

#[test]
fn verbose_goes_to_stderr() {
    let (_, out, err) = run(cli(&["-v", "convert", "100", "USD", "EUR"]));
    assert_eq!(out, "100.0000 USD = 90.0000 EUR\n");
    assert_eq!(err, "Rate USD -> EUR: 0.9 (2026-12-23)\n");
}

#[test]
fn failed_conversion_is_an_error() {
    let (code, out, err) = run(cli(&["convert", "100", "USD", "ZZZ"]));
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("invalid_to_currency"), "{err}");

    let (code, _, err) = run(cli(&["convert", "100", "USD", "YYY"]));
    assert_eq!(code, 1);
    assert!(err.contains("Bad currency"), "{err}");
}

#[test]
fn multi_prints_results_and_reports_failures() {
    let (code, out, _) = run(cli(&["multi", "100", "USD", "EUR", "GBP"]));
    assert_eq!(code, 0);
    assert_eq!(out, "100.0000 USD = 90.0000 EUR\n100.0000 USD = 90.0000 GBP\n");

    let (code, out, err) = run(cli(&["multi", "100", "USD", "ZZZ", "EUR"]));
    assert_eq!((code, out.as_str()), (1, "100.0000 USD = 90.0000 EUR\n"));
    assert!(err.contains("Skipping ZZZ") && err.contains("1 of 2"), "{err}");
}

#[test]
fn list_shows_currencies() {
    let (_, out, _) = run(cli(&["list"]));
    assert_eq!(out, "EUR  Euro, common\nUSD  US Dollar\n");
    let (_, out, _) = run(cli(&["-O", "csv", "list"]));
    assert_eq!(out, "EUR,\"Euro, common\"\nUSD,US Dollar\n");
}

#[test]
fn api_key_is_required_and_checked() {
    let mut cmd = cli(&["list"]);
    cmd.env_remove("APILAYER_API_KEY");
    let (code, _, err) = run(cmd);
    assert_eq!(code, 1);
    assert!(err.contains("Set the APILAYER_API_KEY"), "{err}");

    let mut cmd = cli(&["list"]);
    cmd.env("APILAYER_API_KEY", "wrong");
    let (code, _, err) = run(cmd);
    assert_eq!(code, 1);
    assert!(err.contains("Invalid authentication credentials"), "{err}");
}

#[test]
fn bad_input_is_explained() {
    for (args, message) in [
        (&["convert", "-5", "USD", "EUR"][..], "greater than 0"),
        (&["convert", "NaN", "USD", "EUR"], "greater than 0"),
        (&["convert", "1", "USD", "E&R"], "3-letter code"),
        (&["convert", "1", "USD", "EUR", "--date", "15-01-2024"], "YYYY-MM-DD"),
        (&["multi", "1", "USD"], "required"),
    ] {
        let (code, _, err) = run(cli(args));
        assert_eq!(code, 2, "{args:?}");
        assert!(err.contains(message), "{args:?}: {err}");
    }
}
