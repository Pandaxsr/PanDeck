//! Panelin ihtiyacı kadar HTTP/1.1. Eşleşmemiş bir cihaz da bağlanabildiği için her şey sınırlıdır: süre, boyut, bağlantı sayısı.
//! İstek bütünüyle okunmadan işçiye verilmez; yavaş veya kötü niyetli bir bağlantı diğer cihazları bekletemez.
use crate::Lock;
use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const HEAD: usize = 8 * 1024;
const FIRST: Duration = Duration::from_secs(10); // bağlanıp susan
const IDLE: Duration = Duration::from_secs(75); // istekler arasında
const WHOLE: Duration = Duration::from_secs(15); // başlayan isteğin tamamı
const TOTAL: usize = 128;
const PER_IP: usize = 24;

pub struct Request { pub method: String, pub url: String, headers: Vec<(String, String)>, pub body: Vec<u8>, pub ip: IpAddr, length: usize, keep: bool }
pub struct Reply { pub status: u16, pub kind: &'static str, pub cache: &'static str, pub policy: &'static str, pub body: Vec<u8>, pub file: Option<Download> }
/// Belleğe alınmadan, okundukça yollanan dosya. `name` doluysa tarayıcı açmaz, bu adla indirir.
pub struct Download { pub file: std::fs::File, pub size: u64, pub name: Option<String> }

impl Request {
    pub fn header(&self, name: &str) -> &str { self.headers.iter().find(|h| h.0 == name).map_or("", |h| &h.1) }
    pub fn length(&self) -> usize { self.length }
}

#[cfg(test)]
pub fn sample(head: &str, body: &str, ip: &str) -> Request {
    let mut r = parse(head, ip.parse().unwrap()).unwrap();
    r.body = body.into();
    r
}

/// Gövdenin nerede bittiği tartışmalı olan istek kabul edilmez.
fn parse(head: &str, ip: IpAddr) -> Option<Request> {
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let (method, url, version) = (first.next()?, first.next()?, first.next()?);
    if first.next().is_some() || !url.starts_with('/') || !["HTTP/1.1", "HTTP/1.0"].contains(&version) { return None; }
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line.split_once(':')?;
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)) || value.contains(['\r', '\n', '\0']) { return None; }
        headers.push((name.to_ascii_lowercase(), value.trim().to_string()));
    }
    let all = |n: &str| headers.iter().filter(|h| h.0 == n).map(|h| h.1.as_str()).collect::<Vec<_>>();
    if !all("transfer-encoding").is_empty() || all("host").len() > 1 { return None; }
    let length = match all("content-length")[..] {
        [] => 0,
        [n] if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => n.parse().ok()?,
        _ => return None,
    };
    let keep = version == "HTTP/1.1" && !all("connection").iter().any(|c| c.to_ascii_lowercase().contains("close"));
    Some(Request { method: method.into(), url: url.into(), headers, body: vec![], ip, length, keep })
}

fn send(stream: &mut TcpStream, r: &Reply, keep: bool) -> bool {
    let name = r.file.as_ref().and_then(|f| f.name.as_ref()).map(|n| format!("Content-Disposition: attachment; filename*=UTF-8''{n}\r\n")).unwrap_or_default();
    let mut out = format!("HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: {}\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nCross-Origin-Resource-Policy: same-origin\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: {}\r\n{name}Connection: {}\r\n\r\n",
        r.status, if r.status == 200 { "OK" } else { "Hata" }, r.kind, r.file.as_ref().map_or(r.body.len() as u64, |f| f.size), r.cache, r.policy, if keep { "keep-alive" } else { "close" }).into_bytes();
    out.extend_from_slice(&r.body);
    if stream.write_all(&out).is_err() { return false; }
    let Some(f) = &r.file else { return true };
    let _ = stream.set_write_timeout(Some(IDLE)); // telefon indirirken kısa süre uyuyabilir
    let (mut from, mut left, mut part) = (&f.file, f.size, vec![0u8; 64 * 1024]);
    while left > 0 {
        let most = part.len().min(left as usize);
        let n = match from.read(&mut part[..most]) { Ok(n) if n > 0 => n, _ => return false };
        if stream.write_all(&part[..n]).is_err() { return false; }
        left -= n as u64;
    }
    let _ = stream.set_write_timeout(Some(FIRST));
    true
}

/// Yanıtı yolla ve kapat. Okunmamış veri varken kapatılırsa Windows yanıtı da düşürür; o yüzden kısa süre boşaltılır.
fn refuse(stream: &mut TcpStream, r: &Reply) {
    if !send(stream, r, false) { return; }
    let _ = stream.shutdown(Shutdown::Write);
    let end = Instant::now() + Duration::from_millis(500);
    while more(stream, &mut Vec::new(), end) {}
}

fn more(stream: &mut TcpStream, buf: &mut Vec<u8>, end: Instant) -> bool {
    let left = end.saturating_duration_since(Instant::now());
    if left < Duration::from_millis(1) || stream.set_read_timeout(Some(left)).is_err() { return false; }
    let mut part = [0u8; 4096];
    loop {
        match stream.read(&mut part) {
            Ok(0) => return false,
            Ok(n) => { buf.extend_from_slice(&part[..n]); return true; }
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return false,
        }
    }
}

/// `gate` yalnızca başlığa bakar ve gövde okunmadan reddedebilir; `answer` isteği yanıtlar.
fn talk(mut stream: TcpStream, ip: IpAddr, gate: &dyn Fn(&Request) -> Result<(), Reply>, answer: &dyn Fn(Request) -> Option<Reply>) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_write_timeout(Some(FIRST));
    let mut buf: Vec<u8> = Vec::new();
    let mut wait = FIRST;
    loop {
        if buf.is_empty() && !more(&mut stream, &mut buf, Instant::now() + wait) { return; }
        wait = IDLE;
        let end = Instant::now() + WHOLE;
        let bad = |status, text: &str| crate::server::error(status, text);
        let at = loop {
            if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") { break i; }
            if buf.len() > HEAD { return refuse(&mut stream, &bad(431, "İstek çok uzun")); }
            if !more(&mut stream, &mut buf, end) { return; }
        };
        let request = if at > HEAD { None } else { std::str::from_utf8(&buf[..at]).ok().and_then(|h| parse(h, ip)) };
        let Some(mut request) = request else { return refuse(&mut stream, &bad(400, "Geçersiz istek")) };
        if let Err(r) = gate(&request) { return refuse(&mut stream, &r); }
        buf.drain(..at + 4);
        while buf.len() < request.length { if !more(&mut stream, &mut buf, end) { return; } }
        request.body = buf.drain(..request.length).collect();
        let keep = request.keep;
        let Some(r) = answer(request) else { return };
        if !send(&mut stream, &r, keep) || !keep { return; }
    }
}

type Counts = Arc<Mutex<HashMap<IpAddr, usize>>>;
struct Place { counts: Counts, ip: IpAddr }
impl Place {
    fn take(counts: &Counts, ip: IpAddr) -> Option<Place> {
        let mut c = counts.held();
        if c.values().sum::<usize>() >= TOTAL || c.get(&ip).is_some_and(|n| *n >= PER_IP) { return None; }
        *c.entry(ip).or_default() += 1;
        Some(Place { counts: counts.clone(), ip })
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        let mut c = self.counts.held();
        if let Some(n) = c.get_mut(&self.ip) { *n -= 1; if *n == 0 { c.remove(&self.ip); } }
    }
}

pub fn accept(listener: TcpListener, allowed: impl Fn(IpAddr) -> bool, gate: impl Fn(&Request) -> Result<(), Reply> + Send + Sync + 'static, answer: impl Fn(Request) -> Option<Reply> + Send + Sync + 'static) {
    let (counts, shared): (Counts, _) = (Default::default(), Arc::new((gate, answer)));
    loop {
        let Ok((stream, peer)) = listener.accept() else { std::thread::sleep(Duration::from_millis(100)); continue };
        if !allowed(peer.ip()) { continue; }
        let Some(place) = Place::take(&counts, peer.ip()) else { continue };
        let shared = shared.clone();
        let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || {
            let place = place;
            talk(stream, place.ip, &shared.0, &shared.1);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ME: IpAddr = IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);
    #[test]
    fn parses_requests() {
        let r = parse("POST /api/x?a=1 HTTP/1.1\r\nHost: a:1\r\nCONTENT-length: 12", ME).unwrap();
        assert_eq!((r.method.as_str(), r.url.as_str(), r.header("host"), r.length, r.keep), ("POST", "/api/x?a=1", "a:1", 12, true));
        assert!(!parse("GET / HTTP/1.0", ME).unwrap().keep && !parse("GET / HTTP/1.1\r\nConnection: Close", ME).unwrap().keep);
        for bad in ["", "GET /", "GET  / HTTP/1.1", "GET x HTTP/1.1", "GET / HTTP/2.0", "GET / HTTP/1.1\r\nHost", "GET / HTTP/1.1\r\nHost : a", "GET / HTTP/1.1\r\n a: b",
            "GET / HTTP/1.1\r\nA: b\nC: d", "GET / HTTP/1.1\r\nHost: a\r\nHost: b", "POST / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 1",
            "POST / HTTP/1.1\r\nContent-Length: +1", "POST / HTTP/1.1\r\nContent-Length: 99999999999999999999999", "POST / HTTP/1.1\r\nTransfer-Encoding: chunked"] {
            assert!(parse(bad, ME).is_none(), "{bad:?}");
        }
    }
    #[test]
    fn counts_places() {
        let c = Counts::default();
        let mut held: Vec<Place> = (0..PER_IP).map(|_| Place::take(&c, ME).unwrap()).collect();
        assert!(Place::take(&c, ME).is_none());
        assert!(Place::take(&c, "10.0.0.2".parse().unwrap()).is_some());
        held.pop();
        assert!(Place::take(&c, ME).is_some());
        drop(held);
        assert!(c.held().is_empty());
    }
}
