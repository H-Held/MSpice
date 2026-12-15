// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#147: the endpoint sends `bye` and closes; the next send of the engine fails.
//! The test holds both ends of the connection: the endpoint is closed before the engine
//! sends, so no test depends on timing.
#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use lohuwika_cosim::config;
use lohuwika_cosim::session::Session;
use lohuwika_cosim::CosimError;

const HELLO: &str = r#"{"type":"hello","role":"endpoint","protocol":{"min":0,"max":0},"selected":0,"software":{"name":"t","version":"1"},"capabilities":["sample"],"targets":[{"id":"t","name":"T","resolution_ps":1,"pins":[{"name":"IN","modes":["in"]},{"name":"AN","modes":["adc"]}]}]}"#;
const STOPPED: &str = "{\"type\":\"stopped\",\"at\":1000,\"reason\":\"horizon\"}\n";
const SAMPLE: &str = "{\"type\":\"sample\",\"id\":1,\"t\":500,\"pin\":\"AN\"}\n";
const BYE_ERROR: &str = "{\"type\":\"bye\",\"reason\":\"error\",\"code\":\"P0014\",\"text\":\"endpoint error: EMU012: broken\"}\n";
const BYE_DONE: &str = "{\"type\":\"bye\",\"reason\":\"done\"}\n";
const STOPPED_BY_ERROR: &str = "endpoint e0 stopped: P0014 endpoint error: EMU012: broken";

fn open(address: &str) -> Session {
    let cfg = config::parse(&format!(
        "[[endpoint]]\nname = \"e0\"\naddress = '{address}'\nencoding = \"json\"\ntimeout_ms = 20000\n\
         [[endpoint.pin]]\npin = \"IN\"\nnet = \"a\"\nmode = \"in\"\nthreshold_low = 1.0\nthreshold_high = 2.0\n\
         [[endpoint.pin]]\npin = \"AN\"\nnet = \"a\"\nmode = \"adc\"\n"
    ))
    .unwrap();
    Session::open(&cfg.endpoints[0], "test").unwrap()
}

/// Endpoint end of the connection.
struct End<S: Read + Write>(BufReader<S>);

impl<S: Read + Write> End<S> {
    /// Answer `hello`.
    fn greet(s: S) -> Self {
        let mut end = Self(BufReader::new(s));
        end.read_until("hello");
        end.write(&format!("{HELLO}\n"));
        end
    }

    fn write(&mut self, text: &str) {
        self.0.get_mut().write_all(text.as_bytes()).unwrap();
    }

    /// Read the messages of the engine up to the first one of type `ty`.
    fn read_until(&mut self, ty: &str) {
        let want = format!("\"type\":\"{ty}\"");
        let mut line = String::new();
        while !line.contains(&want) {
            line.clear();
            assert_ne!(self.0.read_line(&mut line).unwrap(), 0, "no '{ty}'");
        }
    }
}

fn tcp() -> (Session, End<TcpStream>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("tcp:{}", l.local_addr().unwrap());
    let h = std::thread::spawn(move || End::greet(l.accept().unwrap().0));
    (open(&address), h.join().unwrap())
}

#[cfg(unix)]
fn unix() -> (Session, End<std::os::unix::net::UnixStream>) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let k = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("lohuwika-bye-{}-{k}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let l = std::os::unix::net::UnixListener::bind(&path).unwrap();
    let address = format!("unix:{}", path.display());
    let h = std::thread::spawn(move || End::greet(l.accept().unwrap().0));
    let pair = (open(&address), h.join().unwrap());
    let _ = std::fs::remove_file(&path);
    pair
}

/// Send input edges until one send fails. A closed Unix socket fails at once; TCP takes
/// the first one and fails after the reset of the other side has arrived.
fn send_until_error(s: &mut Session) -> CosimError {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if let Err(e) = s.input_edge(s.t_acc, "IN", true) {
            return e;
        }
    }
    panic!("no send failed within 20 s");
}

/// One `advance` is answered with `stopped` and `rest` in one write, then the endpoint
/// closes. `read_all`: the endpoint has read everything before (clean end of stream), else
/// the close resets the connection. Result: the error of the next failing send.
fn end_with<S: Read + Write>(
    (mut s, mut end): (Session, End<S>),
    rest: &str,
    read_all: bool,
) -> CosimError {
    end.write(&format!("{STOPPED}{rest}"));
    let stop = s.advance(1000, &mut |_, _| 0.0).unwrap();
    assert_eq!((stop.at, stop.event), (1000, false));
    if read_all {
        end.read_until("advance");
    }
    drop(end);
    send_until_error(&mut s)
}

fn assert_lost(e: &CosimError, what: &str) {
    assert_eq!(e.code, "E1028", "{what}: {e}");
    let reason = e.text.strip_prefix("endpoint e0: connection lost: ");
    assert!(reason.is_some_and(|r| !r.is_empty()), "{what}: {e}");
    #[cfg(target_os = "linux")]
    assert!(
        matches!(
            reason,
            Some("Broken pipe (os error 32)" | "Connection reset by peer (os error 104)")
        ),
        "{what}: {e}"
    );
}

/// E1023 with `text`. Windows drops received data on a TCP reset: there E1028 is allowed
/// (edge case in rd.md of 147).
fn assert_tcp_stopped(e: &CosimError, text: &str) {
    if cfg!(windows) && e.code == "E1028" {
        assert_lost(e, "windows");
    } else {
        assert_eq!((e.code, e.text.as_str()), ("E1023", text));
    }
}

// C1, C2 (R1).
#[test]
fn bye_before_a_failed_send_is_reported() {
    for _ in 0..20 {
        for read_all in [true, false] {
            for (bye, text) in [
                (BYE_ERROR, STOPPED_BY_ERROR),
                (BYE_DONE, "endpoint e0 stopped: done"),
            ] {
                assert_tcp_stopped(&end_with(tcp(), bye, read_all), text);
                #[cfg(unix)]
                {
                    let e = end_with(unix(), bye, read_all);
                    assert_eq!((e.code, e.text.as_str()), ("E1023", text));
                }
            }
        }
    }
}

// C3, C4 (R2, negative): nothing, no valid `bye`, or a message not allowed here.
#[test]
fn close_without_valid_bye_is_a_lost_connection() {
    let wrong_first = format!("{SAMPLE}{BYE_ERROR}");
    for rest in [
        "",
        "{\"type\":\"bye\",\"rea",
        "no json\n",
        "{\"type\":\"bye\"}\n",
        "{\"type\":\"bye\",\"reason\":\"error\",\"code\":\"P0014\",\"text\":\"broken\"}\n",
        wrong_first.as_str(),
    ] {
        for read_all in [true, false] {
            assert_lost(&end_with(tcp(), rest, read_all), rest);
            #[cfg(unix)]
            assert_lost(&end_with(unix(), rest, read_all), rest);
        }
    }
}

/// The endpoint closes while the engine works out the answer to `sample`.
fn end_in_sample<S: Read + Write>((mut s, mut end): (Session, End<S>), rest: &str) -> CosimError {
    end.write(&format!("{SAMPLE}{rest}"));
    let mut end = Some(end);
    s.advance(1000, &mut |_, _| {
        if let Some(mut e) = end.take() {
            e.read_until("advance");
        }
        1.5
    })
    .unwrap_err()
}

// R1 in state `running`: messages before the `bye` are skipped.
#[test]
fn bye_before_a_failed_value_is_reported() {
    let rest = format!("{SAMPLE}{BYE_ERROR}");
    assert_tcp_stopped(&end_in_sample(tcp(), &rest), STOPPED_BY_ERROR);
    #[cfg(unix)]
    {
        let e = end_in_sample(unix(), &rest);
        assert_eq!((e.code, e.text.as_str()), ("E1023", STOPPED_BY_ERROR));
        assert_lost(&end_in_sample(unix(), SAMPLE), "sample without bye");
    }
}

/// The endpoint sends `rest` and closes only its receiving half: the send fails, reading
/// would wait. timeout_ms is 20 s here.
#[cfg(unix)]
fn half_open(rest: &str) -> CosimError {
    let (mut s, mut end) = unix();
    end.write(rest);
    end.read_until("pinmap");
    end.0.get_ref().shutdown(std::net::Shutdown::Read).unwrap();
    let started = Instant::now();
    let e = s.input_edge(0, "IN", true).unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(5), "{rest}");
    e
}

#[cfg(unix)]
#[test]
fn half_open_connection_with_bye() {
    let e = half_open(BYE_ERROR);
    assert_eq!((e.code, e.text.as_str()), ("E1023", STOPPED_BY_ERROR));
}

// Edge case (negative): the engine stops reading after 1 s.
#[cfg(unix)]
#[test]
fn half_open_connection_without_bye_does_not_hang() {
    assert_lost(&half_open(""), "nothing");
}

#[cfg(unix)]
#[test]
fn half_open_connection_with_partial_bye_does_not_hang() {
    assert_lost(&half_open("{\"type\":"), "partial");
}
