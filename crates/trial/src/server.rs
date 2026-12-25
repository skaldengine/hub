use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trick {
    CutAt(usize),
    Spoil,
    IgnoreRange,
    WrongRange,
    Status(u16),
    Slow(Duration),
    TooMany,
}

#[derive(Default)]
struct Inside {
    files: HashMap<String, Vec<u8>>,
    leads: HashMap<String, String>,
    tricks: HashMap<String, Vec<(Trick, usize)>>,
    asked: Vec<(String, Option<String>)>,
}

#[derive(Clone)]
pub struct Server {
    pub url: String,
    inside: Arc<Mutex<Inside>>,
}

impl Server {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = Self { url, inside: Arc::default() };
        let inside = server.inside.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let inside = inside.clone();
                std::thread::spawn(move || drop(answer(stream, &inside)));
            }
        });
        server
    }
    pub fn put(&self, path: &str, bytes: impl Into<Vec<u8>>) -> String {
        self.inside.lock().unwrap().files.insert(path.into(), bytes.into());
        format!("{}{path}", self.url)
    }
    pub fn lead(&self, path: &str, to: &str) -> String {
        self.inside.lock().unwrap().leads.insert(path.into(), to.into());
        format!("{}{path}", self.url)
    }
    pub fn take(&self, path: &str) {
        self.inside.lock().unwrap().files.remove(path);
    }
    pub fn trick(&self, path: &str, trick: Trick, times: usize) {
        self.inside.lock().unwrap().tricks.entry(path.into()).or_default().push((trick, times));
    }
    pub fn calm(&self) {
        self.inside.lock().unwrap().tricks.clear();
    }
    pub fn asked(&self, path: &str) -> Vec<Option<String>> {
        let inside = self.inside.lock().unwrap();
        inside.asked.iter().filter(|a| a.0 == path).map(|a| a.1.clone()).collect()
    }
}

impl Inside {
    fn next(&mut self, path: &str) -> Option<Trick> {
        let all = self.tricks.get_mut(path)?;
        let (trick, times) = all.first_mut()?;
        let trick = *trick;
        *times = times.saturating_sub(1);
        if *times == 0 {
            all.remove(0);
        }
        Some(trick)
    }
}

fn answer(stream: TcpStream, inside: &Mutex<Inside>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let path = line.split_whitespace().nth(1).unwrap_or("/").split('?').next().unwrap_or("/").to_string();
    let mut head = HashMap::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            head.insert(name.trim().to_lowercase(), value.trim().to_string());
        }
    }
    let range = head.get("range").cloned();
    let (file, lead, trick) = {
        let mut i = inside.lock().unwrap();
        i.asked.push((path.clone(), range.clone()));
        (i.files.get(&path).cloned(), i.leads.get(&path).cloned(), i.next(&path))
    };
    let start = range.and_then(|r| r.strip_prefix("bytes=")?.trim_end_matches('-').parse::<usize>().ok());
    let mut out = Out(stream);
    if let Some(to) = lead {
        return out.say("302 Found", &format!("Location: {to}\r\n"), b"");
    }
    let Some(file) = file else { return out.say("404 Not Found", "", b"{}") };
    out.file(file, start, trick, head.get("if-none-match"))
}

struct Out(TcpStream);

impl Out {
    fn say(&mut self, status: &str, head: &str, body: &[u8]) -> std::io::Result<()> {
        let length = body.len();
        self.begin(status, head, length)?;
        self.0.write_all(body)
    }
    fn begin(&mut self, status: &str, head: &str, length: usize) -> std::io::Result<()> {
        write!(self.0, "HTTP/1.1 {status}\r\n{head}Content-Length: {length}\r\nConnection: close\r\n\r\n")
    }
    fn file(
        &mut self,
        mut file: Vec<u8>,
        start: Option<usize>,
        trick: Option<Trick>,
        tag: Option<&String>,
    ) -> std::io::Result<()> {
        match trick {
            Some(Trick::Status(s)) => return self.say(&format!("{s} Trouble"), "", b"trouble"),
            Some(Trick::TooMany) => return self.say("403 Forbidden", "X-RateLimit-Remaining: 0\r\n", b"{}"),
            _ => {}
        }
        let etag = format!("\"{}\"", &crate::hex(&file)[..12]);
        if tag == Some(&etag) {
            return self.say("304 Not Modified", "", b"");
        }
        let total = file.len();
        if trick == Some(Trick::Spoil) {
            file[total / 2] ^= 0xff;
        }
        let start = start.filter(|_| trick != Some(Trick::IgnoreRange));
        if start.is_some_and(|s| s >= total) {
            return self.say("416 Range Not Satisfiable", &format!("Content-Range: bytes */{total}\r\n"), b"");
        }
        let from = start.unwrap_or(0);
        let status = if start.is_some() { "206 Partial Content" } else { "200 OK" };
        let mut head = format!("ETag: {etag}\r\n");
        if start.is_some() {
            let told = if trick == Some(Trick::WrongRange) { 0 } else { from };
            head += &format!("Content-Range: bytes {told}-{}/{total}\r\n", total - 1);
        }
        self.begin(status, &head, total - from)?;
        let body = &file[from..];
        match trick {
            Some(Trick::CutAt(n)) => {
                self.0.write_all(&body[..n.min(body.len())])?;
                self.0.flush()
            }
            Some(Trick::Slow(pause)) => {
                for part in body.chunks(body.len().div_ceil(20).max(1)) {
                    self.0.write_all(part)?;
                    self.0.flush()?;
                    std::thread::sleep(pause);
                }
                Ok(())
            }
            _ => self.0.write_all(body),
        }
    }
}
