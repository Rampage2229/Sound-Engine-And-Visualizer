use std::{f32::consts::PI};

#[derive(Clone, Copy)]
struct Complex {
    Re: f32,
    Im: f32,
}

impl Complex {
    fn exponential(arg: f32) -> Self{
        Self{Re: arg.cos(), Im: arg.sin()}
    }
}

impl std::ops::Mul for Complex {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self{
        let a: f32 = self.Re * rhs.Re - self.Im * rhs.Im;
        let b: f32 = self.Re * rhs.Im + self.Im * rhs.Re;
        Complex{Re: a, Im: b}
    }
}

impl std::ops::Add for Complex {
    type Output = Self;

    fn add(self, rhs: Self) -> Self{
        let a: f32 = self.Re + rhs.Re;
        let b: f32 = self.Im + rhs.Im;
        Complex{Re:a, Im: b}
    }
}
impl std::ops::Sub for Complex {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self{
        let a: f32 = self.Re - rhs.Re;
        let b: f32 = self.Im - rhs.Im;
        Complex{Re:a, Im: b}
    }
}




fn fft_recursive(data: Vec<Complex>) -> Vec<Complex>{
    let n = data.len();
    if n <=1 {
        return data;
    }

    let mut even = Vec::new();
    let mut odd = Vec::new();
    
    for (i, value) in data.iter().enumerate(){
        if i % 2 == 0 {
            even.push(*value);
        }
        else{
            odd.push(*value);
        }
    }
    let solved_even = fft_recursive(even);
    let solved_odd = fft_recursive(odd);

    let mut results = vec![Complex { Re: 0.0, Im: 0.0 }; n];
    for k in 0..n / 2 {
        // Calculate the "twiddle factor"
        let t = Complex::exponential(-2.0 * PI * k as f32 / n as f32) * solved_odd[k];
        
        results[k] = (solved_even[k] + t);  
        results[k + n / 2] = solved_even[k] - t;
    }
    results
}
fn ifft_recursive(data: Vec<Complex>) -> Vec<Complex>{
    let n = data.len();
    if n <=1 {
        return data;
    }

    let mut even = Vec::new();
    let mut odd = Vec::new();
    
    for (i, value) in data.iter().enumerate(){
        if i % 2 == 0 {
            even.push(*value);
        }
        else{
            odd.push(*value);
        }
    }
    let solved_even = ifft_recursive(even);
    let solved_odd = ifft_recursive(odd);

    let mut results = vec![Complex { Re: 0.0, Im: 0.0 }; n];
    for k in 0..n / 2 {
        // Calculate the "twiddle factor"
        let t = Complex::exponential(2.0 * PI * k as f32 / n as f32) * solved_odd[k];
        
        results[k] = (solved_even[k] + t);  
        results[k + n / 2] = solved_even[k] - t;
    }
    results
}



pub fn create_fft(data: Vec<i32>) -> Vec<f32> {
    let n = data.len();
    let complex:Vec<Complex> = data.into_iter().map(|sample| Complex{Re: sample as f32, Im: 0.0}).collect();
    let output = fft_recursive(complex);
    output.iter().map(|val| {
        (val.Re.powi(2) + val.Im.powi(2)).sqrt() / n as f32
    }).collect()   
}

pub fn interpolate_sample_linear(data: Vec<i32>, source_rate : i64, target_rate : i64) -> Vec<i32>{
    if source_rate == target_rate {
        return data;
    }
    let ratio = target_rate as f32 / source_rate as f32;

    let target_len = (data.len() as f32 / ratio) as usize;
    let mut output = Vec::with_capacity(target_len);

    for i in 0..target_len {
        // Find the "exact" position in the source data
        let pos = i as f32 * ratio;
        let index = pos.floor() as usize;
        let fraction = pos - index as f32;

        if index + 1 < data.len() {
            let sample1 = data[index] as f32;
            let sample2 = data[index + 1] as f32;
            let interpolated = (1.0 - fraction) * sample1 + fraction * sample2;
            output.push(interpolated as i32);
        } else {
            output.push(data[index]);
        }
    }
    output

}