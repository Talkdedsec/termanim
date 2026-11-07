use termanim::{Canvas, effects, fx};

/// Every effect must survive odd sizes, long runs and non-ASCII text without panicking.
#[test]
fn every_effect_draws_on_any_size() {
    for e in effects() {
        for &(w, h) in &[(1, 1), (7, 3), (80, 24), (203, 61)] {
            for text in ["", "Çalış 42!"] {
                let mut c = Canvas::new(w, h);
                let mut f = (e.make)(text);
                for i in 0..40 {
                    c.clear();
                    f(&mut c, i as f64 * 0.37, 0.25);
                }
                c.clear();
                f(&mut c, 1000.0, 0.25);
                let mut out = String::new();
                c.render(&mut out);
                assert!(out.starts_with("\x1b[1;1H"), "{}", e.name);
            }
        }
    }
}

#[test]
fn names_are_unique() {
    let mut names: Vec<_> = effects().iter().map(|e| e.name).collect();
    let n = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), n);
}

#[test]
fn frames_split_on_dashes() {
    let mut f = fx::frames("A\n---\nB\r\n---\r\nC", 1.0);
    let mut c = Canvas::new(5, 3);
    let mut seen = String::new();
    for t in 0..3 {
        c.clear();
        f(&mut c, t as f64, 1.0);
        let mut out = String::new();
        c.render(&mut out);
        seen.extend(out.chars().filter(|ch| "ABC".contains(*ch)));
    }
    assert_eq!(seen, "ABC");
}
