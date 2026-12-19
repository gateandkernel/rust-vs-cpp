fn display(value: &i32) {
    println!("{}", value);
}

fn main() {
    let number = 100;
    display(&number);
    println!("{}", number);
}
