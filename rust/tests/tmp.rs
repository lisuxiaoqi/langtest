#[allow(unused)]
#[test]
fn test() {
    struct S<T, U>(T, U);

    impl<T, U> S<T, U> {
        fn foo() {}
    }

    S::<u8, &str>::foo();
    S::<u32, String>::foo();
}
