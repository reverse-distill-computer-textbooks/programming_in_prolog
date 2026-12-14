//! Finite first-order unification. No rational trees or Prolog runtime.
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq, Eq)]
enum Term { Name(&'static str), Var(&'static str), App(&'static str, Vec<Term>) }
use Term::{App, Name, Var};
type Bindings = BTreeMap<&'static str, Term>;

fn apply(t: &Term, s: &Bindings) -> Term {
    match t {
        Var(v) if s.contains_key(v) => apply(&s[v], s),
        App(f, args) => App(f, args.iter().map(|x| apply(x, s)).collect()),
        _ => t.clone(),
    }
}
fn occurs(v: &str, t: &Term) -> bool {
    match t {
        Var(w) => v == *w,
        App(_, args) => args.iter().any(|a| occurs(v, a)),
        _ => false,
    }
}
fn unify(left: Term, right: Term) -> Option<Bindings> {
    let mut bindings = Bindings::new();
    let mut work = vec![(left, right)];
    while let Some((a, b)) = work.pop() {
        let (a, b) = (apply(&a, &bindings), apply(&b, &bindings));
        if a == b { continue; }
        match (a, b) {
            (Var(v), t) | (t, Var(v)) => {
                if occurs(v, &t) { return None; }
                bindings.insert(v, t);
            }
            (App(f, xs), App(g, ys)) if f == g && xs.len() == ys.len() =>
                work.extend(xs.into_iter().zip(ys)),
            _ => return None,
        }
    }
    Some(bindings)
}
fn main() {
    let s = unify(App("tag", vec![Var("X"), Var("X")]), App("tag", vec![Name("blue"); 2])).unwrap();
    let Term::Name(value) = apply(&Var("X"), &s) else { unreachable!() };
    println!("X={value}; cyclic equation rejected={}", unify(Var("X"), App("box", vec![Var("X")])).is_none());
}
#[test]
fn finite_assignments() {
    let atoms = [Var("X"), Name("a"), Name("b")];
    let terms: Vec<_> = atoms.iter().flat_map(|a| atoms.iter().map(move |b| App("p", vec![a.clone(), b.clone()]))).collect();
    for l in &terms {
        for r in &terms {
            let expect = [Name("a"), Name("b")].into_iter().any(|a| {
                let s = Bindings::from([("X", a)]);
                apply(l, &s) == apply(r, &s)
            });
            let got = unify(l.clone(), r.clone());
            assert_eq!(got.is_some(), expect);
            if let Some(s) = got { assert_eq!(apply(l, &s), apply(r, &s)); }
        }
    }
    assert!(unify(Var("X"), App("f", vec![Var("X")])).is_none());
    assert!(unify(App("p", vec![Var("X"), Var("Y")]), App("p", vec![App("f", vec![Var("Y")]), Var("X")])).is_none());
    assert!(unify(App("p", vec![Name("a")]), App("q", vec![Name("a")])).is_none());
    assert!(unify(App("p", vec![Name("a")]), App("p", vec![Name("a"), Name("b")])).is_none());
    let s = unify(App("p", vec![Var("X"), Var("Y")]), App("p", vec![Var("Y"), Name("a")])).unwrap();
    assert_eq!(apply(&Var("X"), &s), Name("a"));
}
