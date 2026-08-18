/*
 * Cow， Copy On Write，常用于内存优化，减少内存分配的场景
 * 在不修改数据时，使用原数据
 * 在需要修改数据时，拷贝新的数据
 * */

use std::borrow::Cow;

fn add_suffix(name: &str) -> Cow<'_, str> {
    if name.ends_with(".rs") {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(format!("{}.rs", name))
    }
}
#[test]
fn test_cow() {
    let a = add_suffix("main.rs");
    let b = add_suffix("main");

    println!("{a}");
    println!("{b}");
}

/*
 *   Borrowed clone之后还是Borrowed
 *   Owned clone之后还是Owned
 *   通过to_mut从Borrowed转化为Owned, 但还是被Cow管理。
 *   通过into_owned直接获取对象，脱离Cow管理
 * */
#[test]
fn test_cow_clone() {
    let mut a = Cow::Borrowed("hello");

    let b = a.clone();
    a.to_mut().push_str(" world");

    println!("a = {a}");
    println!("b = {b}");
}

fn normalize_name(raw: &str) -> Cow<'_, str> {
    if raw == raw.trim() {
        Cow::Borrowed(raw)
    } else {
        Cow::Owned(raw.trim().to_owned())
    }
}
#[test]
fn test_norm() {
    let a = " Bob ";
    let b = "Bob";
    match normalize_name(a) {
        Cow::Owned(value) => assert_eq!(value, "Bob"),
        Cow::Borrowed(_) => panic!("expected Owned"),
    }

    match normalize_name(b) {
        Cow::Borrowed(value) => assert_eq!(value, b),
        Cow::Owned(_) => panic!("expected Borrowed"),
    }
}
