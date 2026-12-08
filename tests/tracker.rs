#[path = "../src/parse.rs"]
mod parse;
#[path = "../src/report.rs"]
mod report;

use parse::{normalize_address, parse_args, parse_line, parse_nonce, Entry};
use report::{format_summary, summarize};

#[test]
fn address_is_normalized() {
    assert_eq!(normalize_address("0xAbC").unwrap(), "0xabc");
    assert!(normalize_address("abc").is_err());
}

#[test]
fn args_need_address() {
    let err = parse_args(vec!["txs.jsonl".to_string()]).unwrap_err();
    assert!(err.contains("missing --address"));
}

#[test]
fn parses_hex_nonce() {
    let entry = parse_line(r#"{"address":"0xAbC","nonce":"0x10"}"#).unwrap();
    assert_eq!(entry.address, "0xabc");
    assert_eq!(entry.nonce, 16);
    assert_eq!(parse_nonce("42").unwrap(), 42);
}

#[test]
fn reports_gap_from_zero() {
    let entries = vec![
        Entry { address: "0xabc".to_string(), nonce: 0 },
        Entry { address: "0xabc".to_string(), nonce: 2 },
        Entry { address: "0xabc".to_string(), nonce: 5 },
    ];
    let summary = summarize(&entries, "0xABC");
    assert_eq!(summary.transactions, 3);
    assert_eq!(summary.unique, 3);
    assert_eq!(summary.gaps, vec![(1, 1), (3, 4)]);
}

#[test]
fn reports_duplicates_once() {
    let entries = vec![
        Entry { address: "0xabc".to_string(), nonce: 1 },
        Entry { address: "0xabc".to_string(), nonce: 1 },
        Entry { address: "0xabc".to_string(), nonce: 0 },
    ];
    let summary = summarize(&entries, "0xabc");
    assert_eq!(summary.duplicates, vec![1]);
    let text = format_summary(&summary);
    assert!(text.contains("duplicate nonce: 1"));
    assert!(text.contains("gaps: none"));
}
