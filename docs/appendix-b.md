# Appendix B. Clause and Program Listings

1981 first edition · print p. 240.

Translate logical implications into executable clauses, then verify goal order separately from truth conditions. Ground facts and rules should be tested with both known and unknown inputs.

## Worked example

Translate `tagged(X) → sorted(X)` as `sorted(X) :- tagged(X).` A query for `sorted(Y)` can enumerate tags by solving the body.

## Review question

What belongs in a listing beside each predicate? Its argument roles and any ordering or termination assumptions.
