use termanim::{Canvas, effects, fx};

/// Every effect must survive odd sizes, long runs and non-ASCII text without panicking.
#[test]
fn every_effect_draws_on_any_size() {
    // Audio effects open real sound devices; they are covered by unit tests instead.
    for e in effects().into_iter().filter(|e| e.kind != termanim::Kind::Audio) {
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
                assert!(out.starts_with("\x1b[0m\x1b[1;1H"), "{}", e.name);
            }
        }
    }
}

#[test]
fn themes_recolour_without_touching_text() {
    let mut f = (termanim::find("fire").unwrap().make)("");
    let mut c = Canvas::new(40, 12);
    f(&mut c, 3.0, 0.1);
    let chars: Vec<char> = c.cells().iter().map(|x| x.ch).collect();
    for t in termanim::Theme::ALL {
        let mut d = Canvas::new(40, 12);
        d.overlay(&c);
        t.apply(&mut d);
        assert_eq!(chars, d.cells().iter().map(|x| x.ch).collect::<Vec<_>>(), "{t:?}");
    }
}

#[test]
fn bundled_examples_load() {
    let s = termanim::script::Script::parse(include_str!("../examples/intro.tm")).unwrap();
    assert!(s.looped && s.duration() > 10.0);
    termanim::mesh::Mesh::parse_obj(include_str!("../examples/pyramid.obj")).unwrap();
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
