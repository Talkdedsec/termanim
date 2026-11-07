//! Inline spinner and progress bars inside normal program output.
//! cargo run --example inline

use std::{thread, time::Duration};
use termanim::inline::{Progress, Spinner};

fn main() {
    println!("Building project...");
    let sp = Spinner::start("Resolving dependencies");
    thread::sleep(Duration::from_millis(1500));
    sp.set("Compiling 42 crates");
    thread::sleep(Duration::from_millis(1500));
    sp.finish("Build finished");

    let p = Progress::new();
    let jobs: Vec<_> = [("kernel.img", 120), ("assets.pak", 300), ("music.ogg", 80)]
        .into_iter()
        .map(|(name, total)| {
            let bar = p.add(name, total);
            thread::spawn(move || {
                for _ in 0..total {
                    bar.inc(1);
                    thread::sleep(Duration::from_millis(15));
                }
            })
        })
        .collect();
    for j in jobs {
        let _ = j.join();
    }
    p.finish();
    println!("All downloads complete.");
}
