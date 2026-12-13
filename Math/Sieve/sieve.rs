/// # Sieve of Eratosthenes ([source](https://github.com/SarthakMathur2182/CompetitiveProgramming/blob/main/Math/Sieve/sieve.rs))
pub mod sieve {
    use std::convert::TryInto;
    use std::fmt::Debug;

    pub struct Sieve<const N: usize> {
        primes: Vec<u32>,
        spf: Vec<u32>,
    }

    impl<const N: usize> Sieve<N> {
        pub fn new() -> Self {
            let mut primes = Vec::with_capacity(N + 1);
            let mut spf: Vec<u32> = (0..N as u32 + 1).collect();
            for i in 2..=N {
                let i_u32 = i as u32;
                if spf[i] != i_u32 {
                    continue;
                }

                primes.push(i_u32);
                for j in (i * i..=N).step_by(i) {
                    spf[j] = spf[j].min(i_u32);
                }
            }
            primes.shrink_to_fit();

            Self { primes, spf }
        }

        pub fn is_prime<T>(&self, n: T) -> bool
        where
            T: TryInto<usize>,
            <T as TryInto<usize>>::Error: Debug,
        {
            let n = n.try_into().unwrap();
            assert!(
                n <= N,
                "Number {} is too big for the precomputation of size {}. Use is_prime_big instead!",
                n,
                N
            );
            n >= 2 && self.spf[n] == n as u32
        }

        pub fn is_prime_big<T>(&self, n: T) -> bool
        where
            T: TryInto<u64>,
            <T as TryInto<u64>>::Error: Debug,
        {
            let n = n.try_into().unwrap();
            let mx_u64 = N as u64;
            if n <= mx_u64 {
                return n >= 2 && self.spf[n as usize] as u64 == n;
            }

            assert!(
                (mx_u64 * mx_u64) >= n,
                "Number {} is too big to check! Maximum number allowed: {}",
                n,
                mx_u64 * mx_u64
            );
            let rt = n.isqrt();
            for p in &self.primes {
                let p = *p as u64;
                if n % p == 0 {
                    return false;
                }
                if p >= rt {
                    break;
                }
            }
            true
        }

        pub fn smallest_prime_factor<T>(&self, n: T) -> u32
        where
            T: TryInto<usize>,
            <T as TryInto<usize>>::Error: Debug,
        {
            let n = n.try_into().unwrap();
            assert!(
                n <= N,
                "Number {} is too big for precomputation of size {}. Use smallest_prime_factor_big instead!",
                n,
                N
            );
            self.spf[n]
        }

        pub fn smallest_prime_factor_big<T>(&self, n: T) -> u64
        where
            T: TryInto<u64>,
            <T as TryInto<u64>>::Error: Debug,
        {
            let n = n.try_into().unwrap();
            let mx_u64 = N as u64;
            if n <= mx_u64 {
                return self.spf[n as usize] as u64;
            }

            assert!(
                mx_u64 >= n,
                "Number {} is too big to check! Maximum number allowed: {}",
                n,
                mx_u64
            );
            let rt = n.isqrt();
            for &p in &self.primes {
                let p = p as u64;
                if n % p == 0 {
                    return p;
                }
                if p >= rt {
                    break;
                }
            }
            n
        }

        pub fn primes(&self) -> &Vec<u32> {
            &self.primes
        }
    }
}
use sieve::*;
// static SIEVE:LazyLock<Sieve<N>> = LazyLock::new(|| Sieve::new());
