"""Thread the remaining token position; the input itself never changes."""
import itertools
import sys


def token(xs, i, want):
    return i + 1 if i < len(xs) and xs[i] == want else None


def item(xs, i):
    for word in ('oak', 'ash'):
        j = token(xs, i, word)
        if j is not None:
            return j
    return None


def phrase(xs, i=0):
    """ITEM ('and' ITEM)*, returning the offset of the unconsumed suffix."""
    j = item(xs, i)
    while j is not None:
        k = token(xs, j, 'and')
        if k is None:
            return j
        j = item(xs, k)
    return None


def accepts(xs):
    return phrase(xs) == len(xs)


def test():
    for n in range(7):
        for xs in itertools.product(('oak', 'ash', 'and', '?'), repeat=n):
            expected = n % 2 == 1 and all(x in ('oak', 'ash') if i % 2 == 0 else x == 'and' for i, x in enumerate(xs))
            assert accepts(xs) == expected
    assert phrase(('?', 'oak', 'and', 'ash', '?'), 1) == 4
    print('5461 whole-input cases and one suffix case passed.')


if __name__ == '__main__':
    if '--test' in sys.argv:
        test()
    else:
        print(f"accepted={str(accepts(('oak', 'and', 'ash'))).lower()}; stop={phrase(('oak', 'and', 'ash', '?'))}")
