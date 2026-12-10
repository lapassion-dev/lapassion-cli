use serde_json::{Value, json};

const MAX_LCS_CELLS: usize = 2_500_000;
const CONTEXT_LINES: usize = 3;

#[derive(Clone, Copy)]
enum Op {
    Eq(usize, usize),
    Del(usize),
    Add(usize),
}

pub fn build_local_file_diff(path: &str, status: &str, old_b: &[u8], new_b: &[u8]) -> Value {
    let is_bin = old_b.iter().take(4096).any(|&b| b == 0) || new_b.iter().take(4096).any(|&b| b == 0);
    if is_bin {
        return json!({
            "path": path,
            "status": status,
            "additions": 0,
            "deletions": 0,
            "is_binary": true,
            "truncated": false,
            "hunks": []
        });
    }
    let old_s = String::from_utf8_lossy(old_b);
    let new_s = String::from_utf8_lossy(new_b);
    let old_lines: Vec<&str> = if old_s.is_empty() { vec![] } else { old_s.lines().collect() };
    let new_lines: Vec<&str> = if new_s.is_empty() { vec![] } else { new_s.lines().collect() };

    let ops = diff_ops(&old_lines, &new_lines);
    let additions = ops.iter().filter(|op| matches!(op, Op::Add(_))).count();
    let deletions = ops.iter().filter(|op| matches!(op, Op::Del(_))).count();
    let hunks = build_hunks(&ops, &old_lines, &new_lines);

    json!({
        "path": path,
        "status": status,
        "additions": additions,
        "deletions": deletions,
        "is_binary": false,
        "truncated": false,
        "hunks": hunks
    })
}

fn diff_ops(old: &[&str], new: &[&str]) -> Vec<Op> {
    let mut prefix = 0usize;
    while prefix < old.len() && prefix < new.len() && old[prefix] == new[prefix] {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix + prefix < old.len()
        && suffix + prefix < new.len()
        && old[old.len() - 1 - suffix] == new[new.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let mid_old = &old[prefix..old.len() - suffix];
    let mid_new = &new[prefix..new.len() - suffix];

    let mut ops = Vec::with_capacity(old.len() + new.len());
    for i in 0..prefix {
        ops.push(Op::Eq(i, i));
    }

    if !mid_old.is_empty() || !mid_new.is_empty() {
        let m = mid_old.len();
        let n = mid_new.len();
        if m == 0 {
            for j in 0..n {
                ops.push(Op::Add(prefix + j));
            }
        } else if n == 0 {
            for i in 0..m {
                ops.push(Op::Del(prefix + i));
            }
        } else if m.saturating_mul(n) <= MAX_LCS_CELLS {
            let cols = n + 1;
            let mut dp = vec![0u32; (m + 1) * cols];
            for i in (0..m).rev() {
                for j in (0..n).rev() {
                    dp[i * cols + j] = if mid_old[i] == mid_new[j] {
                        dp[(i + 1) * cols + (j + 1)] + 1
                    } else {
                        dp[(i + 1) * cols + j].max(dp[i * cols + (j + 1)])
                    };
                }
            }
            let (mut i, mut j) = (0usize, 0usize);
            while i < m && j < n {
                if mid_old[i] == mid_new[j] {
                    ops.push(Op::Eq(prefix + i, prefix + j));
                    i += 1;
                    j += 1;
                } else if dp[(i + 1) * cols + j] >= dp[i * cols + (j + 1)] {
                    ops.push(Op::Del(prefix + i));
                    i += 1;
                } else {
                    ops.push(Op::Add(prefix + j));
                    j += 1;
                }
            }
            while i < m {
                ops.push(Op::Del(prefix + i));
                i += 1;
            }
            while j < n {
                ops.push(Op::Add(prefix + j));
                j += 1;
            }
        } else {
            for i in 0..m {
                ops.push(Op::Del(prefix + i));
            }
            for j in 0..n {
                ops.push(Op::Add(prefix + j));
            }
        }
    }

    let old_tail = old.len() - suffix;
    let new_tail = new.len() - suffix;
    for k in 0..suffix {
        ops.push(Op::Eq(old_tail + k, new_tail + k));
    }
    ops
}

fn build_hunks(ops: &[Op], old: &[&str], new: &[&str]) -> Vec<Value> {
    let changed: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter_map(|(idx, op)| (!matches!(op, Op::Eq(_, _))).then_some(idx))
        .collect();
    if changed.is_empty() {
        return vec![];
    }

    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for idx in changed {
        let start = idx.saturating_sub(CONTEXT_LINES);
        let end = (idx + CONTEXT_LINES + 1).min(ops.len());
        if let Some(last) = ranges.last_mut()
            && start <= last.1
        {
            last.1 = last.1.max(end);
            continue;
        }
        ranges.push((start, end));
    }

    ranges
        .into_iter()
        .map(|(start, end)| {
            let mut old_start: Option<usize> = None;
            let mut new_start: Option<usize> = None;
            let mut old_count = 0usize;
            let mut new_count = 0usize;
            let mut lines = Vec::new();
            for op in &ops[start..end] {
                match *op {
                    Op::Eq(oi, ni) => {
                        old_start.get_or_insert(oi + 1);
                        new_start.get_or_insert(ni + 1);
                        old_count += 1;
                        new_count += 1;
                        lines.push(json!({ "kind": "context", "content": old[oi] }));
                    }
                    Op::Del(oi) => {
                        old_start.get_or_insert(oi + 1);
                        old_count += 1;
                        lines.push(json!({ "kind": "del", "content": old[oi] }));
                    }
                    Op::Add(ni) => {
                        new_start.get_or_insert(ni + 1);
                        new_count += 1;
                        lines.push(json!({ "kind": "add", "content": new[ni] }));
                    }
                }
            }
            let os = old_start.unwrap_or(0);
            let ns = new_start.unwrap_or(0);
            json!({
                "header": format!("@@ -{os},{old_count} +{ns},{new_count} @@"),
                "lines": lines
            })
        })
        .collect()
}
