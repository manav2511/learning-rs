fn main() {
    another_function(5);
}

fn another_function(x: i32) {
    let y = {
        let x = 3;
        x + 1
    };
    println!("The value of x is: {x}");
    println!("The value of y is: {y}");

    println!("32F = {}C", temp_f_to_c(32.)); // 0
    println!("95F = {}C", temp_f_to_c(95.)); // 35
    println!("78F = {}C", temp_f_to_c(78.)); // 25.556

    println!("{}", fib_n(0)); // 1
    println!("{}", fib_n(1)); // 1
    println!("{}", fib_n(5)); // 8
    println!("{}", fib_n(10)); // 89
}

fn temp_f_to_c(f: f32) -> f32 {
    let c: f32 = (f - 32.) * (5./9.); // F = 9/5 C + 32
    return c;
}

fn fib_n(n: u32) -> u32 {
    let res = match n {
        0 | 1 => 1,
        _ => fib_n(n - 1) + fib_n(n - 2),
    };
    return res;
}
