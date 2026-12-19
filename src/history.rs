//! Read-only projections for Activity and Snapshots. Do not change stored records.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::hash_map::DefaultHasher;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

const BLOCK: usize = 64 * 1024;
const MAX_LINE: usize = 1024 * 1024;
const RECENT: usize = 300;
const PAGE_SIZE: usize = 100;

pub fn logs(path: &Path) -> io::Result<Vec<Value>> {
    match File::open(path) {
        Ok(file) => tail(file),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

// Assemble a single record in reverse byte order. Decode after joining all
// blocks so a split UTF-8 code point, CRLF or missing final LF is harmless.
fn tail(mut input: impl Read + Seek) -> io::Result<Vec<Value>> {
    let mut offset = input.seek(SeekFrom::End(0))?;
    let mut block = vec![0; BLOCK];
    let mut line = Vec::new();
    let mut rows = Vec::new();
    let mut oversized = false;
    while offset > 0 {
        let length = offset.min(BLOCK as u64) as usize;
        offset -= length as u64;
        input.seek(SeekFrom::Start(offset))?;
        input.read_exact(&mut block[..length])?;
        for &byte in block[..length]
            .iter()
            .rev()
            .chain((offset == 0).then_some(&b'\n'))
        {
            if byte != b'\n' {
                if line.len() < MAX_LINE {
                    line.push(byte);
                } else {
                    // A corrupted log may have no newlines at all.
                    oversized = true;
                }
                continue;
            }
            if !oversized && !line.is_empty() {
                line.reverse();
                if let Ok(event @ Value::Object(_)) = serde_json::from_slice(&line) {
                    rows.push(event);
                    if rows.len() == RECENT {
                        return Ok(rows);
                    }
                }
            }
            line.clear();
            oversized = false;
        }
    }
    Ok(rows)
}

#[derive(Deserialize, Serialize)]
struct Summary {
    total_files_processed: Option<u64>,
    total_bytes_processed: Option<u64>,
}

// Restic identifiers, RFC 3339 timestamps and plain folder IDs are ASCII.
// Borrow them directly and skip unrelated fields (paths, tags, host, tree…).
#[derive(Deserialize, Serialize)]
struct Snapshot<'a> {
    id: &'a str,
    time: &'a str,
    short_id: Option<&'a str>,
    summary: Option<Summary>,
    #[serde(skip)]
    ordinal: usize,
    #[serde(skip)]
    instant: Option<(i64, u32)>,
}

pub fn page(input: &str, plain: bool, requested: u64) -> serde_json::Result<Value> {
    let mut records: Vec<Snapshot<'_>> = serde_json::from_str(input)?;
    // A per-list change hint. Never use it for authorization or persistence.
    // Raw order matters for plain folders and tied encrypted timestamps.
    let mut version = DefaultHasher::new();
    plain.hash(&mut version);
    for row in &records {
        row.id.hash(&mut version);
        row.time.hash(&mut version);
    }
    let revision = format!("{:016x}", version.finish());
    let total = records.len();
    let pages = total.div_ceil(PAGE_SIZE).max(1);
    let page = requested.clamp(1, pages as u64) as usize;
    let start = (page - 1) * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(total);
    if !plain {
        // Preserve Restic's order on ties. Partition around the page so only
        // the visible range needs sorting. Plain copies arrive preordered.
        for (i, row) in records.iter_mut().enumerate() {
            row.ordinal = i;
            row.instant = chrono::DateTime::parse_from_rfc3339(row.time)
                .ok()
                .map(|t| (t.timestamp(), t.timestamp_subsec_nanos()));
        }
        // Invalid dates sort last, in the previous lexical order.
        let order = |a: &Snapshot, b: &Snapshot| {
            let by_time = match (a.instant, b.instant) {
                (None, None) => b.time.cmp(a.time),
                (x, y) => y.cmp(&x),
            };
            by_time.then_with(|| a.ordinal.cmp(&b.ordinal))
        };
        if start > 0 {
            records.select_nth_unstable_by(start, order);
        }
        if end < total {
            records[start..].select_nth_unstable_by(end - start, order);
        }
        records[start..end].sort_unstable_by(order);
    }
    Ok(
        json!({"revision":revision,"page":page,"pages":pages,"total":total,"rows":&records[start..end]}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn skips_broken_records_without_losing_utf8_or_a_final_line() {
        let mut input = b"{\"id\":1}\r\n\xff\nfalse\n\n".to_vec();
        input.extend_from_slice("{\"id\":\"".as_bytes());
        // The division between reverse blocks falls within a Chinese character.
        let name = "备".repeat(BLOCK / 3 + 7);
        input.extend_from_slice(name.as_bytes());
        input.extend_from_slice(b"\"}\r\n{\"id\":3}\n{\"incomplete\":");
        let result = tail(Cursor::new(input)).unwrap();
        assert_eq!(
            result,
            vec![json!({"id":3}), json!({"id":name}), json!({"id":1})]
        );
        assert!(tail(Cursor::new(b"")).unwrap().is_empty());
        assert_eq!(tail(Cursor::new(b"{\"id\":1}")).unwrap()[0]["id"], 1);
    }

    #[test]
    fn overlong_record_does_not_leak_a_valid_suffix() {
        let input = format!("{{\"id\":1}}\n{}{{\"id\":2}}\n", " ".repeat(MAX_LINE + 1));
        assert_eq!(tail(Cursor::new(input)).unwrap(), vec![json!({"id":1})]);
    }

    #[test]
    fn stops_after_latest_three_hundred_objects() {
        let prefix = vec![b' '; BLOCK * 4];
        let history = (0..400)
            .map(|i| format!("{{\"id\":{i}}}\n!broken\n"))
            .collect::<String>();
        let mut stream = Cursor::new([prefix, history.into_bytes()].concat());
        let result = tail(&mut stream).unwrap();
        assert_eq!(result.len(), RECENT);
        assert_eq!(result[0]["id"], 399);
        assert_eq!(result[RECENT - 1]["id"], 100);
        assert_eq!(stream.position() as usize, stream.get_ref().len());
    }

    #[test]
    fn revisions_follow_visible_order_inputs() {
        let mut rows = (0..101)
            .map(|i| json!({"id":i.to_string(),"time":"x"}))
            .collect::<Vec<_>>();
        let before = serde_json::to_string(&rows).unwrap();
        let rev = |s: &str, p| page(s, false, p).unwrap()["revision"].clone();
        assert_eq!(rev(&before, 1), rev(&before, 2));
        rows[100]["id"] = json!("changed");
        assert_ne!(
            rev(&before, 1),
            rev(&serde_json::to_string(&rows).unwrap(), 2)
        );
        rows[100]["id"] = json!("100");
        rows.swap(99, 100);
        assert_ne!(
            rev(&before, 1),
            rev(&serde_json::to_string(&rows).unwrap(), 2)
        );
    }

    #[test]
    fn chronology_precedes_lexical_order() {
        let rows = json!([
            {"id":"a","time":"2026-01-02T00:30:00+08:00"},
            {"id":"b","time":"2026-01-01T23:00:00Z"},
            {"id":"c","time":"2026-01-01T23:00:00.500Z"},
            {"id":"d","time":"2026-01-02T07:00:00+08:00"},
            {"id":"bad","time":"unknown"}
        ]);
        let page = page(&rows.to_string(), false, 1).unwrap();
        let ids = page["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["id"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["c", "b", "d", "a", "bad"]);
    }

    #[test]
    fn pages_match_original_order_with_ties() {
        let mut all: Vec<_> = (0..1001)
            .map(|i| {
                json!({
                    "id":format!("{i:064x}"),"time":format!("{:02}",i*19%7),
                    "tree":"unused", "summary":{"total_bytes_processed":1234}
                })
            })
            .collect();
        let input = serde_json::to_string(&all).unwrap();
        all.sort_by(|a, b| b["time"].as_str().cmp(&a["time"].as_str()));
        for (index, expected) in all.chunks(PAGE_SIZE).enumerate() {
            let result = page(&input, false, index as u64 + 1).unwrap();
            let actual = result["rows"].as_array().unwrap();
            assert_eq!(result["total"], 1001);
            assert_eq!(result["pages"], 11);
            assert_eq!(actual.len(), expected.len());
            for (a, e) in actual.iter().zip(expected) {
                assert_eq!(a["id"], e["id"]);
                assert_eq!(a["summary"]["total_bytes_processed"], 1234);
                assert!(a.get("tree").is_none());
            }
        }
        assert_eq!(page(&input, false, u64::MAX).unwrap()["page"], 11);
    }

    #[test]
    fn plain_folders_keep_helper_order_and_empty_lists_are_valid() {
        let input = r#"[{"id":"first","time":"a","short_id":"one"},{"id":"second","time":"z"}]"#;
        let result = page(input, true, 0).unwrap();
        assert_eq!(result["rows"][0]["short_id"], "one");
        assert_eq!(result["page"], 1);
        assert_eq!(page("[]", false, 8).unwrap()["rows"], json!([]));
        assert!(page("[", false, 1).is_err());
    }
}
