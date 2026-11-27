use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

const CATS: &str = include_str!("cats.txt");
const MAGIC: &str = "VROOM ";

fn cats() -> Vec<&'static str> {
    CATS.split(&format!("\n{MAGIC}"))
        .map(|c| c.strip_prefix(MAGIC).unwrap_or(c).trim_matches('\n'))
        .filter(|c| !c.is_empty())
        .collect()
}

fn random_below(n: usize) -> usize {
    let mut h = RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
    );
    (h.finish() % n as u64) as usize
}

fn main() {
    let cats = cats();
    let cat = cats[random_below(cats.len())];
    let (name, art) = cat.split_once('\n').unwrap_or((cat, ""));
    println!("{art}\n\n  ~ {name} ~");
}
