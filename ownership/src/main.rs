fn read(y: bool) {
    if y {
        println!("y is true!");
    }
}

fn owner() {
    let first = String::from("Ferris");
    let first_clone = first.clone(); // deep clone
    let full = add_suffix(first_clone);
    println!("{full}, originally {first}");
}

fn references() {
    let m1 = String::from("Hello");
    let m2 = String::from("world");

    // greet(m1, m2); // ownership changes to greet and dies with it 
    greet(&m1, &m2); // references are non-owning pointers

    let s = format!("{} {}", m1, m2);
    println!("{}", s);
}

fn dereference() {
    let mut x: Box<i32> = Box::new(1); // x on the heap
    let a: i32 = *x; // a = 1
    *x += 1; // x = 2
    
    println!("x: {}, a: {}", *x, a);

    let r1: &Box<i32> = &x; // r1 = x on the stack
    let b: i32 = **r1; // double deref for &r1 -> &x -> value
    println!("r1: {}, b: {}", r1, b);

    let r2: &i32 = &*x; // heap value 
    let c: i32 = *r2; // single deref needed
    println!("r2: {}, c: {}", r2, c);

}

fn imp_exp_dereference() {
    let x: Box<i32> = Box::new(-1);
    let x_abs1 = i32::abs(*x); // explicit dereference
    let x_abs2 = x.abs();      // implicit dereference
    assert_eq!(x_abs1, x_abs2);

    let r: &Box<i32> = &x;
    let r_abs1 = i32::abs(**r); // explicit dereference (twice)
    let r_abs2 = r.abs();       // implicit dereference (twice)
    assert_eq!(r_abs1, r_abs2);

    let s = String::from("Hello");
    let s_len1 = str::len(&s); // explicit reference
    let s_len2 = s.len();      // implicit reference
    assert_eq!(s_len1, s_len2);
}

fn aliasing() {
    let mut v: Vec<i32> = vec![1, 2, 3];
    let num: &i32 = &v[2]; // immutable borrow
    // v.push(4); // mutable borrow fails because already immutably borrowed above
    println!("Third element is {}", *num);
    v.push(4); // works because ownership regained
}

fn permissions() {
    let mut v: Vec<i32> = vec![1, 2, 3];    // v init RWO
    let num: &i32 = &v[2];                  // v bor R | num init RO | *num init R

    println!("Third element is {}", *num);  // v exp RWO | num loss - | *num loss -
    // println!("Again, the third element is {}", *num); // num loss here instead of above
    v.push(4);                              // v loss -
}

fn mut_references() {
    let mut v: Vec<i32> = vec![1, 2, 3];    // v init RWO

    let num: &mut i32 = &mut v[2];          // v bor - | num init RO | *num init RW

    *num += 1;
    println!("Third element is {}", *num);  // v exp RWO | num loss - | *num loss -
                                            // num and *num dropped after usage ends (NLL)

    println!("Vector is now {:?}", v);      // v loss -
}

fn mut_references_downgrade() {
    let mut v: Vec<i32> = vec![1, 2, 3];

    let num: &mut i32 = &mut v[2];          // *num init rw

    let num2: &i32 = &*num;                 // *num bor r | *num2 init r (downgrade to read-only)

    // *num += 1;                           // not possible since W permission gone
 
    println!("{} {}", *num, *num2);         // voila! can access both together
}

fn ascii_capitalise(v: &mut Vec<char>) {
    let c = &v[0];

    if c.is_ascii_lowercase() {
        let up = c.to_ascii_uppercase();

        v[0] = up;
    } else {
        println!("Already capitalised: {:?}", v);
    }
}

// lifetime puzzle 'c is actually 'a or 'b
fn first_or<'a>(strings: &'a Vec<String>, default: &'a String) -> &'a String {
    if strings.len() > 0 {
        &strings[0]
    } else {
        default
    }
}

fn greet(g1: &String, g2: &String) {
    println!("{} {}", g1, g2);
}

fn add_suffix(mut name: String) -> String {
    name.push_str(" Jr.");
    name
}

fn main() {
    let x = true;
    read(x);
    let a = Box::new([0; 1_000_000]);
    let b = a;

    // println!("{}", a[0]); // borrow fail
    println!("{}", b[0]);

    owner();
    references();
    dereference();
    imp_exp_dereference();
    aliasing();
    permissions();
    mut_references();
    mut_references();
    mut_references_downgrade();

    let small: &mut Vec<char> = &mut vec!['t', 'h', 'e'];
    let big: &mut Vec<char> = &mut vec!['T', 'h', 'e'];
    ascii_capitalise(small);
    ascii_capitalise(big);

    let strings = vec![];
    let default = String::from("default");
    let s = first_or(&strings, &default);
    // drop(default); // can't drop here because lifetime tied to s
    println!("{}", s);
    drop(default); 
}
