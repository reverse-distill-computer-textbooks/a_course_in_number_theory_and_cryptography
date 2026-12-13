//! Bounded classroom arithmetic. Not a constant-time primitive.
fn egcd(a: i64, b: i64) -> (i64,i64,i64) {
    assert!(a >= 0 && b > 0);
    let (mut r,mut s,mut x,mut y,mut u,mut v)=(a,b,1,0,0,1);
    while s != 0 {
        let q=r/s;
        (r,s,x,u,y,v)=(s,r-q*s,u,x-q*u,v,y-q*v);
    }
    (r,x,y)
}

fn merge(a:i64,m:i64,b:i64,n:i64)->Option<(i64,i64)> {
    assert!(m > 0 && n > 0);
    let (g,u,_)=egcd(m,n);
    if (b-a)%g != 0 { return None; }
    let k=((b-a)/g*u).rem_euclid(n/g);
    let span=m*(n/g);
    Some(((a+m*k).rem_euclid(span),span))
}

fn check()->(usize,usize) {
    let (mut count,mut fixtures)=(0,0);
    for a in 0..=40 { for b in 1..=40 {
        let gcd=(1..=b).rev().find(|d| a%d==0 && b%d==0).unwrap();
        let (g,u,v)=egcd(a,b);
        assert_eq!(g,gcd); assert_eq!(u*a+v*b,g);
        count+=1;
    }}
    for m in 1..=12 { for n in 1..=12 {
        let span=(1..=m*n).find(|s| s%m==0 && s%n==0).unwrap();
        for a in 0..m { for b in 0..n {
            let witness=(0..span).find(|x| x%m==a && x%n==b);
            assert_eq!(merge(a,m,b,n),witness.map(|x|(x,span)));
            fixtures+=1;
        }}
    }}
    assert_eq!(merge(-1,3,9,5),Some((14,15)));
    (count,fixtures)
}

fn main() {
    let (a,b)=check();
    let (x,span)=merge(5,12,11,18).unwrap();
    println!("Bézout certificates: {a}; CRT fixtures: {b}");
    println!("synchronized: {x} {span}");
    println!("incompatible: {}",if merge(5,12,10,18).is_none() {"True"} else {"False"});
}

#[test]
fn exhaustive_bounded_check() { assert_eq!(check(),(1640,6084)); }
