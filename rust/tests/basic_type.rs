use std::any::type_name_of_val;
#[test]
fn test_literal() {
    let b = b'h';
    println!("{:}", type_name_of_val(&b));

    let b = b"hello";
    println!("{:}", type_name_of_val(&b));
}
