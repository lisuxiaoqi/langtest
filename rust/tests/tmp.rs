#[test]
fn test() {
    let a = 10;
    {
        let a = 20;
        println!("inner a:{}", a);
    }
    println!("outer a:{}", a);
}
