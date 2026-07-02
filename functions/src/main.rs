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
}
