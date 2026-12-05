use crate::parse::Entry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub address: String,
    pub transactions: usize,
    pub unique: usize,
    pub min: Option<u64>,
    pub max: Option<u64>,
    pub gaps: Vec<(u64, u64)>,
    pub duplicates: Vec<u64>,
}

pub fn summarize(entries: &[Entry], address: &str) -> Summary {
    let target = address.to_ascii_lowercase();
    let mut nonces: Vec<u64> = entries
        .iter()
        .filter(|entry| entry.address == target)
        .map(|entry| entry.nonce)
        .collect();
    let transactions = nonces.len();
    nonces.sort_unstable();

    let mut unique = Vec::new();
    let mut duplicates = Vec::new();
    for nonce in nonces {
        match unique.last() {
            Some(last) if *last == nonce => {
                if duplicates.last() != Some(&nonce) {
                    duplicates.push(nonce);
                }
            }
            _ => unique.push(nonce),
        }
    }

    let min = unique.first().copied();
    let max = unique.last().copied();
    let mut gaps = Vec::new();
    let mut expected = 0u64;
    for nonce in &unique {
        if *nonce > expected {
            gaps.push((expected, *nonce - 1));
        }
        expected = (*nonce).saturating_add(1);
    }

    Summary {
        address: target,
        transactions,
        unique: unique.len(),
        min,
        max,
        gaps,
        duplicates,
    }
}

pub fn format_summary(summary: &Summary) -> String {
    let mut out = String::new();
    out.push_str(&format!("address: {}\n", summary.address));
    out.push_str(&format!(
        "transactions: {} (unique: {})\n",
        summary.transactions, summary.unique
    ));
    match (summary.min, summary.max) {
        (Some(min), Some(max)) => out.push_str(&format!("range: {min}..={max}\n")),
        _ => out.push_str("range: none\n"),
    }
    if summary.gaps.is_empty() {
        out.push_str("gaps: none\n");
    } else {
        for (start, end) in &summary.gaps {
            let count = *end - *start + 1;
            out.push_str(&format!("gap: {start}..={end} ({count} nonce(s))\n"));
        }
    }
    if summary.duplicates.is_empty() {
        out.push_str("duplicates: none\n");
    } else {
        for nonce in &summary.duplicates {
            out.push_str(&format!("duplicate nonce: {nonce}\n"));
        }
    }
    out
}
