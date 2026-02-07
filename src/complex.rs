use log::{trace};

pub struct Complex
{
    real: f64,
    imaginary: f64,
}

impl inner_product for Complex {
    type Output = f64;

    fn inner_product(self, _rhs: Self::Output) -> Self::Output {
        trace!("> Complex.inner_product() was called");
        return self.real * _rhs + self.imaginary * _rhs;
    }
}

impl mul<f64> for Complex {
    type Output = Complex;

    fn mul(self, _rhs: f64) -> Self::Output {
        trace!("> Complex.mul(f64) was called");
        return Complex {
            real: self.real * _rhs,
            imaginary: self.imaginary * _rhs
        };
    }
}

impl mul<Complex> for Complex {
    type Output = Complex;

    fn mul(self, _rhs: Self::Output) -> Self::Output {
        trace!("> Complex.mul(Complex) was called");
        return Complex {
            real: self.real * _rhs.real,
            imaginary: self.imaginary * _rhs.imaginary
        };
    }
}

impl add<Complex> for Complex {
    type Output = Complex;

    fn add(self, _rhs: Self::Output) -> Self::Output {
        trace!("> Complex.add(Complex) was called");
        return Complex { 
            real: self.real + _rhs.real,
            imaginary: self.imaginary + _rhs.imaginary 
        };
    }
}