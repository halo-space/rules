//! Time a concurrent public request during final plan release.
#[path = "cache/watch.rs"]
mod watch;

use std::sync::Barrier;
use std::thread;
use std::time::{Duration, Instant};

use rules::{Cache, Compiler};
use serde_json::json;

const ITEMS: usize = 32_768;
const SAMPLES: usize = 21;
const PROBE: &str = r#"{"id":"hot","rules":[],"schemaVersion":"1.0"}"#;
const NEW: &str = r#"{"id":"new","rules":[],"schemaVersion":"1.0"}"#;

#[derive(Clone, Copy, Debug)]
enum Writer {
    Clear,
    Capacity,
    Bytes,
}

#[derive(Clone, Copy, Debug)]
enum Reader {
    Len,
    Compile,
}

fn definition(id: &str, value: &str) -> String {
    format!(
        r#"{{"id":"{id}","payloads":[{{"name":"items","value":{value}}}],"rules":[],"schemaVersion":"1.0"}}"#
    )
}

struct Case {
    writer: Writer,
    old: String,
    second: String,
    new: String,
    charge: usize,
    retained: usize,
}

impl Case {
    fn new(writer: Writer) -> Self {
        let items = json!(vec!["item"; ITEMS]).to_string();
        let old = definition("old", &items);
        let charge = old.len() + items.len();
        let (new, retained) = match writer {
            Writer::Clear => (String::new(), 0),
            Writer::Capacity => (NEW.to_owned(), NEW.len() + PROBE.len()),
            Writer::Bytes => {
                let payload = json!("x".repeat(old.len())).to_string();
                let new = definition("new", &payload);
                let bytes = new.len() + payload.len();
                assert!(charge < bytes && bytes <= 2 * charge);
                (new, bytes + PROBE.len())
            }
        };
        Self {
            writer,
            old,
            second: definition("two", &items),
            new,
            charge,
            retained,
        }
    }

    fn prepare(&self, compiler: &Compiler) -> Cache {
        let cache = match self.writer {
            Writer::Clear | Writer::Capacity => Cache::new(2),
            Writer::Bytes => Cache::with_bytes(4, 2 * self.charge + PROBE.len()),
        }
        .expect("positive cache limits");
        let victim = compiler
            .compile_cached(&self.old, &cache)
            .expect("valid victim");
        assert_eq!(cache.bytes(), self.charge);
        if matches!(self.writer, Writer::Bytes) {
            compiler
                .compile_cached(&self.second, &cache)
                .expect("second victim");
        }
        if !matches!(self.writer, Writer::Clear) {
            compiler.compile_cached(PROBE, &cache).expect("hot probe");
        }
        watch::arm(victim.inspect().id);
        drop(victim);
        assert!(!watch::released(), "the cache must own the victim");
        cache
    }

    fn sample(&self, reader: Reader) -> Option<(u128, u128, bool)> {
        let compiler = Compiler::new();
        let cache = self.prepare(&compiler);
        let ready = Barrier::new(2);
        let empty = matches!(self.writer, Writer::Clear);
        let sample = thread::scope(|scope| {
            let request = scope.spawn(|| {
                let client = Compiler::new();
                ready.wait();
                let deadline = Instant::now() + Duration::from_secs(5);
                while !watch::released() {
                    assert!(Instant::now() < deadline, "no release signal");
                    std::hint::spin_loop();
                }
                let start = Instant::now();
                match reader {
                    Reader::Len => assert_eq!(cache.len(), if empty { 0 } else { 2 }),
                    Reader::Compile => {
                        drop(client.compile_cached(PROBE, &cache).expect("valid probe"))
                    }
                }
                (start, Instant::now())
            });
            ready.wait();
            let start = Instant::now();
            match self.writer {
                Writer::Clear => cache.clear(),
                Writer::Capacity | Writer::Bytes => {
                    drop(
                        compiler
                            .compile_cached(&self.new, &cache)
                            .expect("valid replacement"),
                    );
                }
            }
            let end = Instant::now();
            let (from, to) = request.join().expect("reader finished");
            assert!(from >= start);
            (from < end).then_some(((to - from).as_nanos(), (end - start).as_nanos(), to < end))
        });
        let added = if empty && matches!(reader, Reader::Compile) {
            PROBE.len()
        } else {
            0
        };
        assert_eq!(cache.bytes(), self.retained + added);
        sample
    }

    fn report(&self, reader: Reader) {
        for _ in 0..2 {
            self.sample(reader);
        }
        let mut reads = Vec::new();
        let mut writes = Vec::new();
        let mut early = 0;
        for _ in 0..SAMPLES {
            if let Some((read, write, finished)) = self.sample(reader) {
                reads.push(read);
                writes.push(write);
                early += usize::from(finished);
            }
        }
        assert!(!reads.is_empty(), "no overlapping samples");
        reads.sort_unstable();
        writes.sort_unstable();
        let n = reads.len();
        println!(
            "{:?}\t{reader:?}\t{n}\t{early}\t{}\t{}",
            self.writer,
            reads[n / 2],
            writes[n / 2]
        );
    }
}

fn main() {
    println!("writer\treader\toverlap\tearly\treader_ns\twriter_ns");
    for writer in [Writer::Clear, Writer::Capacity, Writer::Bytes] {
        let case = Case::new(writer);
        for reader in [Reader::Len, Reader::Compile] {
            case.report(reader);
        }
    }
}
