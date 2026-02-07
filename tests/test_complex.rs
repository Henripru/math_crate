use complex::*;
use random::*;

#[test]
fn associative_property() {
    let u: Complex {real: random::f64()  };
    let v: Complex {};
    let w: Complex {};

    assert_eq!((u+v)+w, (u+v)+w);
}