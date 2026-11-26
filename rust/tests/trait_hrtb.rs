/*
    HRTB = High Rank Trait Bound
    作用于 trait bound 或函数指针类型，不是修饰单个参数的语法
    HRTB在函数指针，where语句，Trait Object和Impl Trait中使用
* */

#[test]
fn test_fn_pointer() {
    //HRTB在函数指针中的用途

    //定义一个函数指针，可以接收任意生命周期的引用
    type FPtr = for<'a> fn(&'a str) -> String;

    fn str_process<'a>(f: FPtr, raw: &'a str) -> String {
        f(raw)
    }

    fn to_upper(s: &str) -> String {
        s.to_uppercase()
    }

    let long_life: &'static str = "hello";
    println!("call with long_life:{}", str_process(to_upper, long_life));

    {
        let local_str = String::from("world");
        let short_life: &str = &local_str;
        println!("call with short_life:{}", str_process(to_upper, short_life));
    }

    fn to_lower(s: &'static str) -> String {
        s.to_lowercase()
    }

    //定义一个函数指针，只能接收static生命周期的引用
    type FPtrStatic = fn(&'static str) -> String;
    fn static_str_process(f: FPtrStatic, raw: &'static str) -> String {
        f(raw)
    }

    let s: &'static str = "hello world";
    println!(
        "call with static life time:{}",
        static_str_process(to_lower, s)
    );

    //这里发生了逆变，contravraiance
    /*
     static_str_process 要求 f: FPtrStatic，即 fn(&'static str)。

     传入的 to_upper 类型是 for<'a> fn(&'a str)。

     'static <: 'a（'static 是任意 'a 的子类型）

     函数参数位置逆变：
     fn(&'a str) <: fn(&'static str)
     （接受任意的）    （接受长的）

     for<'a> fn(&'a str) 能接受任意生命周期，当然也能接受 'static，所以是 fn(&'static str) 的子类型，可以传入。
    */
    static_str_process(to_upper, s);
}

//测试HRTB在where语句中的用法
#[test]
fn test_where() {
    trait MyTrait {
        fn show<'a>(&self, v: &'a str);
    }

    struct S;
    impl MyTrait for S {
        fn show<'a>(&self, v: &'a str) {
            println!("value is :{}", v);
        }
    }

    //创建函数，接收MyTrait范型
    //用HRBT描述MyTrait
    fn call_trait<T>(input: &T)
    where
        T: for<'a> MyTrait,
    {
        MyTrait::show(input, "hello");
    }

    let s = S {};
    call_trait(&s);
}
