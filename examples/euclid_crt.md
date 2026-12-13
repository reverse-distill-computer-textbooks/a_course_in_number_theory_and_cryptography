# Euclid and CRT lab

Use Bézout coefficients to merge two periodic clocks. For residues 5 mod 12 and 11 mod 18, the next common time is 29 and repeats every 36 time units; shifting the second phase to 10 makes the pair inconsistent.

Write the merged time as a+mk and substitute into the second congruence. Let g=gcd(m,n). If g does not divide b−a, no solution exists. Otherwise, a Bézout coefficient of m gives an inverse of m/g modulo n/g. The solution is unique modulo lcm(m,n). The test compares every normalized residue pair for periods 1 through 12 with brute time enumeration over one joint cycle. Python integers are unbounded; the Rust lab uses small classroom i64 values without production overflow or timing guarantees.

[Python source](euclid_crt.py) · [Rust source](euclid_crt.rs)

From the repository root:

```sh
python3 examples/euclid_crt.py
rustc --edition=2021 examples/euclid_crt.rs -o /tmp/euclid_crt
/tmp/euclid_crt
rustc --edition=2021 --test examples/euclid_crt.rs -o /tmp/euclid_crt-test
/tmp/euclid_crt-test
```

Both commands print:

```text
Bézout certificates: 1640; CRT fixtures: 6084
synchronized: 29 36
incompatible: True
```
