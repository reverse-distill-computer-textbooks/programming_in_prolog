"""First-order finite terms: uppercase strings are variables; tuples are compounds."""
import sys


def variable(t):
    return isinstance(t, str) and t[:1].isupper()


def apply(t, bindings):
    if variable(t) and t in bindings:
        return apply(bindings[t], bindings)
    if isinstance(t, tuple):
        return (t[0], *(apply(a, bindings) for a in t[1:]))
    return t


def occurs(v, t):
    return t == v or isinstance(t, tuple) and any(occurs(v, a) for a in t[1:])


def unify(left, right):
    bindings = {}
    work = [(left, right)]
    while work:
        a, b = (apply(t, bindings) for t in work.pop())
        if a == b:
            continue
        if variable(b) and not variable(a):
            a, b = b, a
        if variable(a):
            if occurs(a, b):
                return None
            bindings[a] = b
        elif isinstance(a, tuple) and isinstance(b, tuple) and a[0] == b[0] and len(a) == len(b):
            work.extend(zip(a[1:], b[1:]))
        else:
            return None
    return bindings


def test():
    # With a single atom-valued variable, enumerate its two possible witnesses.
    pairs = [('p', a, b) for a in ('X', 'a', 'b') for b in ('X', 'a', 'b')]
    for left in pairs:
        for right in pairs:
            expected = any(apply(left, {'X': a}) == apply(right, {'X': a}) for a in ('a', 'b'))
            s = unify(left, right)
            assert (s is not None) == expected
            if s is not None:
                assert apply(left, s) == apply(right, s)
    assert unify('X', ('f', 'X')) is None
    assert unify(('p', 'X', 'Y'), ('p', ('f', 'Y'), 'X')) is None
    assert unify(('p', 'a'), ('q', 'a')) is None
    assert unify(('p', 'a'), ('p', 'a', 'b')) is None
    assert apply('X', unify(('p','X','Y'), ('p','Y','a'))) == 'a'
    print('81 finite assignment checks plus structural cases passed.')


if __name__ == '__main__':
    if '--test' in sys.argv:
        test()
    else:
        s = unify(('tag', 'X', 'X'), ('tag', 'blue', 'blue'))
        print(f"X={apply('X', s)}; cyclic equation rejected={unify('X', ('box', 'X')) is None!s}".lower().replace('x=', 'X=', 1))
