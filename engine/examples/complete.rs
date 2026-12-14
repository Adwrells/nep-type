//! Show the completions for unfinished Roman words, or score them on typed words.
//!     cargo run --release --example complete -- namas bidy
//!     cargo run --release --example complete -- --score words.tsv   (roman<TAB>nepali[/nepali])
use neptype_engine::completions::completions;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("--score") {
        for word in &args {
            println!("{word}\t{}", completions(word, 0).join("  "));
        }
        return;
    }
    let text = std::fs::read_to_string(&args[1]).expect("Readable word file");
    let plain = |w: &str| w.replace(['\u{200c}', '\u{200d}'], "");
    let (mut words, mut helped, mut typed, mut saved) = (0, 0, 0, 0);
    let (mut inputs, mut offered, mut right, mut slowest, mut time) = (0, 0, 0, 0.0f64, 0.0);
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let Some((roman, nepali)) = line.split_once('\t') else { continue };
        let accepted: Vec<String> = nepali.split('/').map(plain).collect();
        words += 1;
        typed += roman.len();
        let mut first = None;
        for n in 3..roman.len() {
            let start = Instant::now();
            let list = completions(&roman[..n], 0);
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            time += ms;
            slowest = slowest.max(ms);
            inputs += 1;
            offered += usize::from(!list.is_empty());
            let hit = list.iter().any(|w| accepted.contains(&plain(w)));
            right += usize::from(hit);
            if hit && first.is_none() {
                first = Some((n, list));
            }
        }
        match first {
            Some((n, list)) => {
                helped += 1;
                // The tap costs one; the typed letters after it are saved.
                saved += roman.len() - n - 1;
                println!("{roman}\t{}\t{}", &roman[..n], list.join("  "));
            }
            None => println!("{roman}\t-\t{nepali}  ({})", completions(&roman[..roman.len().min(4)], 0).join("  ")),
        }
    }
    println!(
        "\n{words} words: {helped} offered before fully typed; {saved} of {typed} letters saved; offered at {offered} of {inputs} steps, right at {right}; average {:.2} ms, slowest {slowest:.2} ms",
        time / inputs as f64
    );
}
