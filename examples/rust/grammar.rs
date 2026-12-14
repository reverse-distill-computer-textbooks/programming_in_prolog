//! A suffix-threaded recognizer: ITEM ('and' ITEM)*.
fn token(xs: &[&str], i: usize, want: &str) -> Option<usize> {
    (xs.get(i) == Some(&want)).then(|| i + 1)
}
fn item(xs: &[&str], i: usize) -> Option<usize> {
    token(xs, i, "oak").or_else(|| token(xs, i, "ash"))
}
fn phrase(xs: &[&str], i: usize) -> Option<usize> {
    let mut j = item(xs, i)?;
    while let Some(k) = token(xs, j, "and") {
        j = item(xs, k)?;
    }
    Some(j)
}
fn accepts(xs: &[&str]) -> bool { phrase(xs, 0) == Some(xs.len()) }
fn main() {
    println!("accepted={}; stop={}", accepts(&["oak", "and", "ash"]), phrase(&["oak", "and", "ash", "?"], 0).unwrap());
}
#[test]
fn whole_input_oracle() {
    let alphabet = ["oak", "ash", "and", "?"];
    for n in 0..=6u32 {
        for mut k in 0..4usize.pow(n) {
            let mut xs = vec![""; n as usize];
            for x in &mut xs { *x = alphabet[k % 4]; k /= 4; }
            let want = n % 2 == 1 && xs.iter().enumerate().all(|(i, x)| {
                if i % 2 == 0 { matches!(*x, "oak" | "ash") } else { *x == "and" }
            });
            assert_eq!(accepts(&xs), want, "{xs:?}");
        }
    }
    assert_eq!(phrase(&["?", "oak", "and", "ash", "?"], 1), Some(4));
}
