# Start here

Read this guide alongside W. F. Clocksin and C. S. Mellish's *Programming in Prolog*, first edition (Springer-Verlag, 1981). The [original front matter](https://link.springer.com/content/pdf/bfm:978-3-642-96661-3/1) identifies ISBN 978-3-540-11046-0 and the 1981 Edinburgh-family dialect. The publisher's web catalog retroactively displays an ISO subtitle that is not on this edition's title page.

![Grammar rules thread a position through tokens](../images/grammar.svg)

## Study the order of execution

Use the [chapter index](../CHAPTERS.md). Write down the facts that make a relation true, then separately trace which clause is tried first and what state is restored on backtracking. If a program loops, distinguish absence of a proof from the search never reaching one.

## Unification lab

The finite-term unifier uses an **occurs check** before binding a variable to a term. A variable cannot equal a structure containing itself in this model. Some Prolog implementations omit this check in ordinary unification and can support cyclic terms; these ports neither implement those terms nor claim to emulate a Prolog engine.

- [Python source](../examples/python/unify.py)
- [Rust source](../examples/rust/unify.rs)

## Grammar lab

The toy recognizer passes along the **unconsumed suffix** of its input. An index represents that suffix without copying a list. Inspect the difference between recognizing a prefix and consuming the entire input.

- [Python source](../examples/python/grammar.py)
- [Rust source](../examples/rust/grammar.rs)
