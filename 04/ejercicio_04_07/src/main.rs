fn main() {
    let c: char = 'z';
    println!("{}", c.is_alphabetic());
    println!("{}", c.is_uppercase());
    println!("{}", c.is_numeric());
    println!("{}", c as u32);

    println!("\n\n");

    let n: char = '7';
    println!("{}", n.is_alphabetic());
    println!("{}", n.is_uppercase());
    println!("{}", n.is_numeric());
    println!("{}", n as u32);

    println!("\n\n");

    let emoji: char = '😻';
    println!("{}", emoji.is_alphabetic());
    println!("{}", emoji.is_uppercase());
    println!("{}", emoji.is_numeric());
    println!("{}", emoji as u32);
}
