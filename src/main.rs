// function to add the elements of two arrays
fn add(x: &[f32], y: &mut [f32]) {
    for i in 0..x.len() {
        y[i] = x[i] + y[i];
    }
}

fn main() {
    let n = 1 << 20; // 1M elements

    let x = vec![1.0f32; n];
    let mut y = vec![2.0f32; n];

    // Run kernel on 1M elements on the CPU
    add(&x, &mut y);

    // Check for errors (all values should be 3.0f)
    let mut max_error = 0.0f32;
    for i in 0..n {
        max_error = max_error.max((y[i] - 3.0f32).abs());
    }
    println!("Max error: {}", max_error);
}
