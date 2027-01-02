//! Local transforms: run any program/script on this machine (Windows or Linux).

use super::{Out, Snap};
use crate::settings::LocalTransform;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Split an argument string on whitespace, honouring double quotes.
fn split_args(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut q = false;
    let mut has = false;
    for c in s.chars() {
        match c {
            '"' => {
                q = !q;
                has = true;
            }
            c if c.is_whitespace() && !q => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            c => cur.push(c),
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn run(l: &LocalTransform, e: &Snap) -> Result<Vec<Out>, String> {
    let props = serde_json::to_string(&e.props).unwrap_or_default();
    let args: Vec<String> = split_args(&l.args)
        .into_iter()
        .map(|a| {
            a.replace("{value}", &e.value)
                .replace("{type}", &e.etype)
                .replace("{props}", &props)
        })
        .collect();
    let mut cmd = Command::new(l.command.trim());
    cmd.args(&args)
        .env("MTHREADS_VALUE", &e.value)
        .env("MTHREADS_TYPE", &e.etype)
        .env("MTHREADS_PROPS", &props)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd
        .spawn()
        .map_err(|er| format!("cannot start '{}': {}", l.command, er))?;
    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    let t_out = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = so.read_to_string(&mut s);
        s
    });
    let t_err = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = se.read_to_string(&mut s);
        s
    });
    let limit = Duration::from_secs(if l.timeout_secs == 0 {
        60
    } else {
        l.timeout_secs
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if start.elapsed() > limit => {
                let _ = child.kill();
                return Err(format!("timed out after {}s", limit.as_secs()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(er) => return Err(er.to_string()),
        }
    };
    let stdout = t_out.join().unwrap_or_default();
    let stderr = t_err.join().unwrap_or_default();
    if !status.success() && stdout.trim().is_empty() {
        return Err(format!(
            "exit {}: {}",
            status,
            stderr.trim().chars().take(300).collect::<String>()
        ));
    }
    Ok(parse_output(&stdout))
}

pub fn parse_output(stdout: &str) -> Vec<Out> {
    let mut out = vec![];
    for line in stdout.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if line.starts_with('{') {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                let mut o = Out::new(
                    v["type"].as_str().unwrap_or("Phrase"),
                    v["value"].as_str().unwrap_or(""),
                    v["label"].as_str().unwrap_or(""),
                )
                .via(v["source"].as_str().unwrap_or(""))
                .dated(v["date"].as_str().unwrap_or(""));
                if let Some(m) = v["props"].as_object() {
                    for (k, val) in m {
                        o = o.p(
                            k,
                            val.as_str()
                                .map(String::from)
                                .unwrap_or_else(|| val.to_string()),
                        );
                    }
                }
                out.push(o);
                continue;
            }
        }
        let parts: Vec<&str> = line.splitn(3, '|').collect();
        match parts.len() {
            1 => out.push(Out::new(crate::extract::detect(parts[0]), parts[0], "")),
            2 => out.push(Out::new(parts[0].trim(), parts[1], "")),
            _ => out.push(Out::new(parts[0].trim(), parts[1], parts[2].trim())),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_quoted_arguments() {
        assert_eq!(split_args(r#"-c "echo hi" x"#), vec!["-c", "echo hi", "x"]);
        assert_eq!(split_args(r#"a "" b"#), vec!["a", "", "b"]);
    }

    #[test]
    fn parses_pipe_and_json_output() {
        let out = parse_output("EmailAddress|a@b.com|Found\n{\"type\":\"Person\",\"value\":\"Jane\",\"label\":\"Owner\",\"source\":\"my-db\",\"date\":\"2021-05\",\"props\":{\"k\":\"v\",\"n\":3}}\nexample.com\n");
        assert_eq!(out.len(), 3);
        assert_eq!(
            (
                out[0].etype.as_str(),
                out[0].value.as_str(),
                out[0].label.as_str()
            ),
            ("EmailAddress", "a@b.com", "Found")
        );
        assert_eq!(out[1].etype, "Person");
        assert_eq!(
            (out[1].via.as_str(), out[1].observed.as_str()),
            ("my-db", "2021-05")
        );
        assert!(out[1].props.contains(&("n".to_string(), "3".to_string())));
        assert_eq!(out[2].etype, "Domain"); // auto-detected
    }
}
