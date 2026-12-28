use std::io::Write;

use super::{Mode, Report, buffer::Buffer};
use crate::Result;

#[test]
fn escaped_rows_include_both_brackets_and_the_separator() -> Result<()> {
    let names = ["ok", "界\n\"\\\u{0000}"];
    let body = serde_json::to_string(&names)?;
    let exact = body.len() as u64;
    for limit in [exact, exact - 1] {
        let mut report = Report::with_limit(limit);
        for name in names {
            report.push(name, |out| {
                serde_json::to_writer(out, name)?;
                Ok(false)
            })?;
        }
        let mut out = Vec::new();
        let result = report.finish(Mode::Check, &mut out);
        if limit == exact {
            assert!(result?);
            assert_eq!(
                out,
                format!("{{\"passed\":2,\"failed\":0,\"cases\":{body}}}\n").as_bytes()
            );
        } else {
            let error = result.unwrap_err().to_string();
            assert_eq!(out.len(), 0);
            assert!(error.contains(&format!("exceeds {limit} bytes at cases[1]")));
            assert!(error.contains(&format!("actual {exact} bytes, failed=0, total=2")));
            assert_eq!(error.lines().count(), 1);
        }
    }
    Ok(())
}

#[test]
fn overflow_keeps_only_the_first_location_but_counts_later_differences() -> Result<()> {
    let mut report = Report::with_limit(6);
    let long = "界".repeat(4000);
    for name in ["first", &long, "last"] {
        report.push(name, |out| {
            out.write_all(b"null")?;
            Ok(name == "last")
        })?;
    }
    let mut out = Vec::new();
    let error = report
        .finish(Mode::Compare, &mut out)
        .unwrap_err()
        .to_string();
    assert_eq!(out.len(), 0);
    assert!(error.contains("cases[1]"));
    assert!(error.contains("actual 16 bytes, changed=1, total=3"));
    assert!(error.len() < 400);
    Ok(())
}

#[test]
fn spill_is_lazy_and_preserves_every_byte() -> Result<()> {
    let data = vec![b'a'; 1024 * 1024];
    for extra in [false, true] {
        let mut buffer = Buffer::new(super::LIMIT);
        buffer.write_all(&data)?;
        if extra {
            buffer.write_all(b"b")?;
        }
        let (mut reader, bytes) = buffer.reader()?;
        assert_eq!(bytes, data.len() as u64 + u64::from(extra));
        assert_eq!(reader.get_ref().is_rolled(), extra);
        let mut result = Vec::new();
        std::io::copy(&mut reader, &mut result)?;
        assert_eq!(result[..data.len()], data);
        assert_eq!(&result[data.len()..], if extra { &b"b"[..] } else { b"" });
    }
    Ok(())
}

#[test]
fn encoding_failure_is_distinct_from_overflow() {
    let mut report = Report::new();
    let error = report
        .push("bad\nname", |_| Err("failed write".into()))
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        r#"report cases[0] ("bad\nname"): failed write"#
    );
}
