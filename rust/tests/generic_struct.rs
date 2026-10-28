/*
*/

#[test]
fn test_generic() {
    //Trait级别的Generic
    trait MyTrait<T> {
        fn output(&self) -> T;
    }

    //Struct级别的Generic
    struct MyStruct<U> {
        value: U,
    }

    //Impl级别的Generic，本质是组合Trait和Struct的Generic
    impl<T, U> MyTrait<T> for MyStruct<U>
    where
        T: From<U>,
        U: Copy,
    {
        fn output(&self) -> T {
            let v = self.value;
            v.into()
        }
    }

    //rust不允许有冲突的实现
    //impl MyTrait<i32> for MyStruct<i8> {}

    let m = MyStruct::<i32> { value: 8 };

    //指定impl Generic的方式一：
    //指定Trait的generic，再自动从变量推导struct的generic
    assert_eq!(8, MyTrait::<i32>::output(&m));

    //指定impl Generic的方式二：Uniform Function Call Syntax(UFCS)
    //指定Trait的generic，也指定struct的generic
    assert_eq!(8, <MyStruct<i32> as MyTrait<i32>>::output(&m));
}
