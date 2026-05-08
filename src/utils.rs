

pub fn gcd(mut a: i64,  mut b: i64) -> i64
{
    while b != (b +(-b)){
        let t = b;
        b = a % b;
        a = t
    }
    return a;
}