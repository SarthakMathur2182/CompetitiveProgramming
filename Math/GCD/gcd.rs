pub mod gcd {
    use std::ops::{Div, Mul, Rem};

    pub fn gcd<T: Default + Rem<Output = T> + PartialEq + Copy>(a: T, b: T) -> T {
        if b == T::default() {
            return a;
        }
        gcd(b, a % b)
    }

    pub fn lcm<
        T: Default + Rem<Output = T> + PartialEq + Copy + Div<Output = T> + Mul<Output = T>,
    >(
        a: T,
        b: T,
    ) -> T {
        a / gcd(a, b) * b
    }

    // /// For the equation `ax + by = gcd(a, b)`
    // ///
    // /// We pass `a` and `b`, get a tuple having `(x, y, gcd).`
    // pub fn extended_gcd<
    //     T: Default + Rem<Output = T> + PartialEq + Copy + Div<Output = T> + Mul<Output = T>,
    // >(
    //     a: T,
    //     b: T,
    // ) -> (T, T, T) {
    //     if b == T::default() {
    //         return (1, 0, a);
    //     }
    //
    //     let (x1, y1, g) = extended_gcd(b, a % b);
    //     (y1, x1 - y1 * (a / b), g)
    // }
}
use gcd::*;
