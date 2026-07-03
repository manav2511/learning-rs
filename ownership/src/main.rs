fn read(y: bool) {
    if y {
        println!("y is true!");
    }
}

fn main() {
    let x = true;
    read(x);
    let a = Box::new([0; 1_000_000]);
    let b = a;
}
