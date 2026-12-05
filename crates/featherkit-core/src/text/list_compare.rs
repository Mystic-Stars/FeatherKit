//! Set operations on two line-delimited lists (Only A, Only B, Intersection, Union).

use std::collections::HashSet;

/// Comparison options for [`compare_lists`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListCompareOptions {
    pub ignore_case: bool,
    pub trim_whitespace: bool,
    pub deduplicate: bool,
}

impl Default for ListCompareOptions {
    fn default() -> Self {
        Self {
            ignore_case: false,
            trim_whitespace: true,
            deduplicate: true,
        }
    }
}

/// Computed set comparison results.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListCompareResult {
    pub only_a: Vec<String>,
    pub only_b: Vec<String>,
    pub intersection: Vec<String>,
    pub union: Vec<String>,
}

/// Compares line lists `a` and `b` according to `opts`.
pub fn compare_lists(a: &str, b: &str, opts: ListCompareOptions) -> ListCompareResult {
    let items_a = extract_items(a, opts);
    let items_b = extract_items(b, opts);

    let key_of = |s: &str| -> String {
        if opts.ignore_case {
            s.to_lowercase()
        } else {
            s.to_owned()
        }
    };

    let set_a: HashSet<String> = items_a.iter().map(|s| key_of(s)).collect();
    let set_b: HashSet<String> = items_b.iter().map(|s| key_of(s)).collect();

    let only_a: Vec<String> = items_a
        .iter()
        .filter(|item| !set_b.contains(&key_of(item)))
        .cloned()
        .collect();

    let only_b: Vec<String> = items_b
        .iter()
        .filter(|item| !set_a.contains(&key_of(item)))
        .cloned()
        .collect();

    let intersection: Vec<String> = items_a
        .iter()
        .filter(|item| set_b.contains(&key_of(item)))
        .cloned()
        .collect();

    let mut union = Vec::new();
    let mut union_seen = HashSet::new();
    for item in items_a.into_iter().chain(items_b) {
        let k = key_of(&item);
        if !opts.deduplicate || union_seen.insert(k) {
            union.push(item);
        }
    }

    ListCompareResult {
        only_a,
        only_b,
        intersection,
        union,
    }
}

fn extract_items(raw: &str, opts: ListCompareOptions) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for line in raw.lines() {
        let val = if opts.trim_whitespace {
            line.trim()
        } else {
            line
        };
        if val.is_empty() {
            continue;
        }
        let key = if opts.ignore_case {
            val.to_lowercase()
        } else {
            val.to_owned()
        };
        if !opts.deduplicate || seen.insert(key) {
            out.push(val.to_owned());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_set_operations() {
        let res = compare_lists(
            "apple\nbanana\ncherry\napple",
            "BANANA\ndate",
            ListCompareOptions {
                ignore_case: true,
                trim_whitespace: true,
                deduplicate: true,
            },
        );
        assert_eq!(res.only_a, vec!["apple", "cherry"]);
        assert_eq!(res.only_b, vec!["date"]);
        assert_eq!(res.intersection, vec!["banana"]);
        assert_eq!(res.union, vec!["apple", "banana", "cherry", "date"]);
    }
}
