use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub path: PathBuf,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub address: String,
    pub nonce: u64,
}

pub fn usage() -> &'static str {
    "usage: nonces <txs.jsonl> --address <0x...>"
}

pub fn parse_args(args: Vec<String>) -> Result<Config, String> {
    if args.is_empty() {
        return Err(usage().to_string());
    }

    let mut path: Option<PathBuf> = None;
    let mut address: Option<String> = None;
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "-h" | "--help" => return Err(usage().to_string()),
            "--address" => {
                index += 1;
                let value = args.get(index).ok_or("missing value for --address")?;
                address = Some(value.clone());
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            other => {
                if path.is_some() {
                    return Err(format!("unexpected argument: {other}"));
                }
                path = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }

    let path = path.ok_or("missing JSONL path")?;
    let address = address.ok_or("missing --address")?;
    let address = normalize_address(&address)?;
    Ok(Config { path, address })
}

pub fn normalize_address(raw: &str) -> Result<String, String> {
    let value = raw.trim();
    let body = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
        .ok_or("address must start with 0x")?;
    if body.len() < 2 || body.len() > 40 {
        return Err("address must have 1 to 40 hex digits".to_string());
    }
    if !body.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("address contains non-hex characters".to_string());
    }
    Ok(format!("0x{}", body.to_ascii_lowercase()))
}

pub fn load_entries(path: &PathBuf) -> Result<Vec<Entry>, String> {
    let text = fs::read_to_string(path)
        .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    let mut entries = Vec::new();
    for (offset, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let entry = parse_line(trimmed)
            .map_err(|err| format!("line {}: {err}", offset + 1))?;
        entries.push(entry);
    }
    Ok(entries)
}

pub fn parse_line(line: &str) -> Result<Entry, String> {
    let address = extract_field(line, "address").ok_or("missing address field")?;
    let nonce_raw = extract_field(line, "nonce").ok_or("missing nonce field")?;
    let nonce = parse_nonce(nonce_raw)?;
    let address = normalize_address(address)?;
    Ok(Entry { address, nonce })
}

fn extract_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{}{}{}", '"', key, '"');
    let start = line.find(&needle)?;
    let rest = line[start + needle.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    if let Some(inner) = rest.strip_prefix('"') {
        let end = inner.find('"')?;
        Some(&inner[..end])
    } else {
        let end = rest
            .find(|c: char| c == ',' || c == '}' || c.is_whitespace())
            .unwrap_or(rest.len());
        Some(&rest[..end])
    }
}

pub fn parse_nonce(raw: &str) -> Result<u64, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Err("empty nonce".to_string());
    }
    if let Some(hex) = value.strip_prefix("0x").or_else(|| value.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).map_err(|_| format!("invalid nonce: {value}"))
    } else {
        value
            .parse::<u64>()
            .map_err(|_| format!("invalid nonce: {value}"))
    }
}
