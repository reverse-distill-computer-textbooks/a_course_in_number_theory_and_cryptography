"""Bézout certificates and merging two possibly noncoprime clocks."""
from math import gcd


def egcd(a, b):
    if a < 0 or b <= 0:
        raise ValueError("require a >= 0 and b > 0")
    r, s, x, y, u, v = a, b, 1, 0, 0, 1
    while s:
        q, tail = divmod(r, s)
        r, s, x, u, y, v = s, tail, u, x-q*u, v, y-q*v
    return r, x, y


def merge(a, m, b, n):
    if m <= 0 or n <= 0:
        raise ValueError("periods must be positive")
    g, u, _ = egcd(m, n)
    delta = b-a
    if delta % g:
        return None
    k = (delta//g * u) % (n//g)
    span = m*(n//g)
    return (a+m*k) % span, span


def check():
    pairs = 0
    for a in range(41):
        for b in range(1, 41):
            g, u, v = egcd(a, b)
            assert g == gcd(a, b) == u*a + v*b
            pairs += 1
    fixtures = 0
    for m in range(1, 13):
        for n in range(1, 13):
            span = m*n//gcd(m, n)
            for a in range(m):
                for b in range(n):
                    witness = next((x for x in range(span) if x % m == a and x % n == b), None)
                    assert merge(a, m, b, n) == (None if witness is None else (witness, span))
                    fixtures += 1
    assert merge(-1, 3, 9, 5) == (14, 15)
    return pairs, fixtures


if __name__ == "__main__":
    a, b = check()
    print(f"Bézout certificates: {a}; CRT fixtures: {b}")
    print("synchronized:" , *merge(5, 12, 11, 18))
    print("incompatible:", merge(5, 12, 10, 18) is None)
