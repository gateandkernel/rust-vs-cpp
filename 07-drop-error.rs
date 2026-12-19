fn main() {
    let p = Box::new(100);
    drop(p);
    println!("{}", *p);
}
